//! Checks at the boundary where an agent writes or relies on a note.
use anyhow::{bail, Result};
use regex::Regex;
use std::sync::LazyLock;

pub fn reject_secrets(body: &str) -> Result<()> {
    static KEYS: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(
            r#"(?x)
            (?P<private>-----BEGIN\ (?:[A-Z0-9]+\ )*PRIVATE\ KEY-----)
          | (?P<token>\b(?:gh[pousr]_|github_pat_|sk-|xox[baprs]-)[A-Za-z0-9_-]{16,})
          | (?P<aws>\b(?:AKIA|ASIA)[A-Z0-9]{16}\b)
          | (?P<credential>
                (?i:\b(?:password|passwd|(?:api|access|auth|secret)[_-]?key
                    |(?:access[_-]?|auth[_-]?|bearer[_-]?)?token|client_secret)\b)
                ["']?\s*[:=]\s*["']?[^\s"'$<>{}]{6,}
            )"#,
        )
        .unwrap()
    });
    for (i, line) in body.lines().enumerate() {
        if let Some(found) = KEYS.captures(line) {
            let kind = ["private", "token", "aws", "credential"]
                .into_iter()
                .find(|k| found.name(k).is_some())
                .unwrap();
            bail!(
                "possible secret ({kind}) on line {}. Remove the value before saving",
                i + 1
            );
        }
    }
    Ok(())
}

// Only the two single-line fields used in our decision template. Never
// infer a status from an example quoted further down in the Markdown.
pub fn superseded(body: &str) -> Option<String> {
    let mut lines = body.trim_start_matches('\u{feff}').lines();
    if lines.next()?.trim_end() != "---" {
        return None;
    }
    let mut old = false;
    let mut by = String::new();
    for line in lines {
        if line.trim_end() == "---" {
            return old.then_some(by);
        }
        let Some((key, value)) = line.split_once(':') else {
            continue;
        };
        let value = value
            .split_once(" #")
            .map_or(value, |v| v.0)
            .trim()
            .trim_matches(['\'', '"']);
        match key {
            "status" => old = value == "superseded",
            "superseded_by" => by = value.to_owned(),
            _ => {}
        }
    }
    None
}

#[derive(serde::Serialize, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct MissingPath {
    pub note: String,
    pub path: String,
}

pub fn missing_paths(scope: &crate::scope::Scope) -> Result<Vec<MissingPath>> {
    let mut missing = std::collections::BTreeSet::new();
    for note in crate::vault::list_notes_in(scope)? {
        if note.reference {
            continue;
        }
        let body = std::fs::read_to_string(&note.path)?;
        let mut fence = None;
        for line in body.lines() {
            let line = line.trim_start();
            if let Some(mark) = ["~~~", "```"].into_iter().find(|m| line.starts_with(m)) {
                if fence == Some(mark) {
                    fence = None
                } else if fence.is_none() {
                    fence = Some(mark)
                }
                continue;
            }
            if fence.is_some() {
                continue;
            }
            let mut spans = line.split('`').skip(1);
            while let (Some(inline), Some(_)) = (spans.next(), spans.next()) {
                let path = inline.strip_prefix("./").unwrap_or(inline);
                if !path.contains('/')
                    || std::path::Path::new(path).extension().is_none()
                    || !path
                        .chars()
                        .all(|c| c.is_alphanumeric() || "_-./".contains(c))
                    || path.split('/').any(|s| matches!(s, "" | ".." | "."))
                {
                    continue;
                }
                let mut file = scope.root().to_owned();
                for part in path.split('/') {
                    file.push(part);
                    match std::fs::symlink_metadata(&file) {
                        Ok(m) if m.is_symlink() => break,
                        #[cfg(windows)]
                        Ok(m)
                            if std::os::windows::fs::MetadataExt::file_attributes(&m) & 0x400
                                != 0 =>
                        {
                            break
                        }
                        Ok(_) => {}
                        Err(e)
                            if matches!(
                                e.kind(),
                                std::io::ErrorKind::NotFound | std::io::ErrorKind::NotADirectory
                            ) =>
                        {
                            missing.insert(MissingPath {
                                note: note.key.clone(),
                                path: path.to_owned(),
                            });
                            break;
                        }
                        Err(e) => return Err(e.into()),
                    }
                }
            }
        }
    }
    Ok(missing.into_iter().collect())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn refuses_likely_credentials_without_echoing_values() {
        for (prefix, value) in [
            ("password = ", "not-a-real-secret"),
            ("api_key: ", "mock12345"),
            ("token=", "testing123"),
            ("", "-----BEGIN RSA PRIVATE KEY-----"),
            ("AKIA", "X123456789ABCDEF"),
            ("sk-", "abcdefghijklmnop"),
        ] {
            let msg = reject_secrets(&format!("intro\n{prefix}{value}"))
                .unwrap_err()
                .to_string();
            assert!(msg.contains("line 2") && !msg.contains(value), "{msg}");
        }
        reject_secrets("API_KEY=${SECRET}\npassword: <redacted>\nplain text about tokens").unwrap();
    }

    #[test]
    fn only_report_missing_relative_inline_files_once() {
        let d = tempfile::tempdir().unwrap();
        let root = d.path();
        std::fs::create_dir(root.join("src")).unwrap();
        std::fs::write(root.join("src/ok.rs"), "ok").unwrap();
        std::fs::write(
            root.join("a.md"),
            "`src/ok.rs` `src/old.rs` `src/old.rs` `../out.rs` `https://site/a.rs`\n\
             `src/unclosed.rs\n```\n`src/example.rs`\n```",
        )
        .unwrap();
        let scope = crate::scope::Scope::load(root).unwrap();
        assert_eq!(
            missing_paths(&scope).unwrap(),
            [MissingPath {
                note: "a.md".into(),
                path: "src/old.rs".into()
            }]
        );
    }
}
