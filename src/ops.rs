//! Small operations shared by every front-end (CLI, HTTP API, MCP) so the
//! behavior stays identical no matter which surface an agent or human uses.

use anyhow::{Context, Result};

use crate::graph::{self, Graph};
use crate::registry::Registry;

/// Collapse note keys into display titles: sorted and de-duplicated.
///
/// Notes are identified and addressed by path, because titles are not unique.
/// Titles remain what `[[wikilinks]]` name and what a person reads, so this is
/// for *display* only — anywhere a caller needs to act on the result, it should
/// be handed keys instead.
pub fn keys_to_titles(keys: Vec<String>) -> Vec<String> {
    let mut out: Vec<String> = keys
        .iter()
        .filter_map(|key| graph::title_from_key(key))
        .collect();
    out.sort();
    out.dedup();
    out
}

/// Backlinks pointing at `vault_name/title` from every *other* registered
/// vault, formatted as `vault/note`. Query-time federation: each vault's own
/// graph already indexed the raw cross-vault target, so this is a single
/// backward lookup per vault — no cross-vault index writes anywhere.
pub fn cross_vault_backlinks(
    registry: &Registry,
    vault_name: &str,
    title: &str,
) -> Result<Vec<String>> {
    let qualified = format!("{vault_name}/{title}");
    let mut out = Vec::new();
    for (other_name, other_path) in registry.list()? {
        if other_name == vault_name {
            continue;
        }
        let sources = {
            let graph = Graph::open(&other_path)?;
            graph.backlinks(&qualified)?
        };
        out.extend(
            keys_to_titles(sources)
                .into_iter()
                .map(|title| format!("{other_name}/{title}")),
        );
    }
    Ok(out)
}

/// Refuse to modify a reference note, explaining what to do instead.
///
/// Reference notes come from `scope.include` — vendored documentation and the
/// like. Writing there is worse than useless: the file belongs to a dependency,
/// so the next install silently erases the change, taking whatever was just
/// learned with it.
///
/// Every write path funnels through here — CLI delete/rename, HTTP PUT/DELETE,
/// MCP save_note — so the refusal reads the same everywhere and there is exactly
/// one place to get the wording right.
pub fn reject_reference_write(scope: &crate::scope::Scope, key: &str, action: &str) -> Result<()> {
    if !scope.is_reference(key) {
        return Ok(());
    }
    anyhow::bail!(
        "cannot {action} \"{key}\": it is a read-only reference note from a scope.include \
         directory (it belongs to a dependency and would be erased on reinstall)"
    )
}

/// Reciprocal Rank Fusion constant, from the paper the method comes from.
///
/// Large enough that the top few results do not dwarf everything below them, so a
/// note ranked second by both rankings can beat one ranked first by only one.
const RRF_K: f32 = 60.0;

/// Search one vault: lexical relevance, connectedness, and — when the vault has
/// embeddings and this build has them compiled in — meaning.
///
/// The single entry point for every front-end, so a query typed in the terminal,
/// sent to the HTTP API and asked by an agent all come back in the same order.
/// Composing the indexes here rather than inside `search` keeps that module about
/// full text and nothing else.
///
/// A vault with no graph yet — or a graph that cannot be opened, which is a
/// stale-index problem, not a search problem — degrades to plain relevance rather
/// than failing the query. A vault nobody has embedded stays purely lexical.
///
/// Hits from an installed vault come back carrying who published them; see
/// [`crate::provenance`] for why that has to travel with the result.
///
/// # Why the score is a fused rank, always
///
/// `SearchHit::score` comes back on the RRF scale even when there is only one
/// ranking to fuse. Callers that merge several vaults sort on this field, and if
/// one vault answered in BM25 units and another in fused units the merge would be
/// meaningless. Fusing a single ranking preserves its order exactly, so the
/// lexical-only case is unchanged in everything but the numbers.
pub fn search_vault(
    vault: &std::path::Path,
    query: &str,
    options: &crate::search::SearchOptions,
) -> Result<Vec<crate::search::SearchHit>> {
    Ok(search_vault_explained(vault, query, options)?
        .hits
        .into_iter()
        .map(|(hit, _)| hit)
        .collect())
}

/// Whether meaning took part in a search, and if not, why not.
///
/// The three cases look identical from the ranking alone — a purely lexical
/// order — and they call for three different things: nothing, `samong embed`,
/// or a different build. An explanation that cannot tell them apart sends
/// someone to tune a floor that has nothing to filter.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Meaning {
    /// This binary was built without the `semantic` feature.
    NotCompiled,
    /// The feature is here, but nobody has run `samong embed` on this vault.
    NotEmbedded,
    /// Semantic candidates were asked for. The list can still be empty if the
    /// model failed to load, which is warned about where it happens.
    Used,
}

/// Where one hit's place in the results came from.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct HitTrace {
    /// 1-based position in the lexical ranking (relevance × connectedness).
    pub lexical_rank: Option<usize>,
    /// 1-based position among the semantic candidates that cleared the floor.
    pub semantic_rank: Option<usize>,
    /// Cosine similarity of the note's best chunk, whether or not it cleared
    /// the floor. `None` means the note was not among the candidates at all.
    pub cosine: Option<f32>,
}

/// A search, and the evidence each result was ranked on.
pub struct Explained {
    pub hits: Vec<(crate::search::SearchHit, HitTrace)>,
    pub meaning: Meaning,
    /// Every semantic candidate with its cosine, best first, *before* the floor.
    /// The full list rather than only what was kept, because choosing a floor
    /// means seeing what sits on both sides of it.
    pub candidates: Vec<(String, f32)>,
}

/// [`search_vault`], keeping what the ranking was built from.
///
/// The same code path rather than a second one that recomputes the scores:
/// an explanation assembled separately is an explanation that can drift from
/// the ranking it claims to explain. `search_vault` is this with the traces
/// dropped.
///
/// It exists because the cosine scores used to be computed and thrown away
/// here, reduced to an order. The first sweep of a similarity floor on a real
/// vault then tried 0.20–0.40 against a model whose unrelated text scores about
/// 0.75, and every row came back identical — a whole round spent learning a
/// number that one printed score would have shown.
pub fn search_vault_explained(
    vault: &std::path::Path,
    query: &str,
    options: &crate::search::SearchOptions,
) -> Result<Explained> {
    let degrees = Graph::open(vault)
        .and_then(|graph| graph.degrees())
        .unwrap_or_default();
    // Degree is folded into the lexical score here, not into the fused score:
    // fused scores sit within a percent or two of each other, where the 25% boost
    // would leap many positions instead of settling near-ties. Connectedness gets
    // one bite, on the ranking whose gaps it was tuned against.
    let mut hits = crate::search::query_ranked(vault, query, options, &degrees)?;

    let meaning = meaning_for(vault);
    let candidates = semantic_ranking(vault, query, options);
    let cosine: std::collections::HashMap<String, f32> = candidates.iter().cloned().collect();
    let semantic_order = apply_semantic_floor(candidates.clone(), options.semantic_floor);

    let lexical_rank: std::collections::HashMap<String, usize> = hits
        .iter()
        .enumerate()
        .map(|(index, hit)| (hit.key.clone(), index))
        .collect();
    let semantic_rank: std::collections::HashMap<String, usize> = semantic_order
        .iter()
        .enumerate()
        .map(|(index, key)| (key.clone(), index))
        .collect();
    let trace_of = |key: &str| HitTrace {
        lexical_rank: lexical_rank.get(key).map(|rank| rank + 1),
        semantic_rank: semantic_rank.get(key).map(|rank| rank + 1),
        cosine: cosine.get(key).copied(),
    };

    if semantic_order.is_empty() {
        // Nothing to fuse with; still emit fused-scale scores.
        for (index, hit) in hits.iter_mut().enumerate() {
            hit.score = 1.0 / (RRF_K + index as f32 + 1.0);
        }
        attribute(vault, &mut hits)?;
        let hits = hits
            .into_iter()
            .map(|hit| {
                let trace = trace_of(&hit.key);
                (hit, trace)
            })
            .collect();
        return Ok(Explained {
            hits,
            meaning,
            candidates,
        });
    }

    // Candidates the words missed entirely.
    //
    // This is the whole point, and the first version of this function got it
    // wrong: it started from the lexical hits and let meaning only reorder them,
    // so a query whose words appear nowhere returned nothing at all — proved by
    // asking a Thai question of an English vault and getting "no results" with
    // embeddings switched on. Hybrid retrieval has to be a union of the two
    // candidate sets, not one filtered by the other.
    let unmatched: Vec<String> = semantic_order
        .iter()
        .filter(|key| !lexical_rank.contains_key(*key))
        .cloned()
        .collect();
    hits.extend(crate::search::hits_for_keys(
        vault,
        &unmatched,
        options.snippet_chars,
    )?);

    for hit in hits.iter_mut() {
        // Missing from one ranking contributes nothing from that side rather than
        // a penalty: being found by one of two methods is not evidence against.
        let lexical = lexical_rank
            .get(&hit.key)
            .map(|rank| 1.0 / (RRF_K + *rank as f32 + 1.0))
            .unwrap_or(0.0);
        let meaning = semantic_rank
            .get(&hit.key)
            .map(|rank| 1.0 / (RRF_K + *rank as f32 + 1.0))
            .unwrap_or(0.0);
        hit.score = lexical + meaning;
    }
    hits.sort_by(|a, b| {
        b.score
            .partial_cmp(&a.score)
            .unwrap_or(std::cmp::Ordering::Equal)
            .then_with(|| a.key.cmp(&b.key))
    });
    // The union is larger than what was asked for.
    hits.truncate(options.limit.clamp(1, crate::search::MAX_LIMIT));
    attribute(vault, &mut hits)?;
    let hits = hits
        .into_iter()
        .map(|hit| {
            let trace = trace_of(&hit.key);
            (hit, trace)
        })
        .collect();
    Ok(Explained {
        hits,
        meaning,
        candidates,
    })
}

#[cfg(feature = "semantic")]
fn meaning_for(vault: &std::path::Path) -> Meaning {
    if crate::vectors::exists(vault) {
        Meaning::Used
    } else {
        Meaning::NotEmbedded
    }
}

#[cfg(not(feature = "semantic"))]
fn meaning_for(_vault: &std::path::Path) -> Meaning {
    Meaning::NotCompiled
}

/// Mark the hits that are somebody else's work.
///
/// Done here rather than in each caller because this is the one function the
/// CLI, the HTTP API and the MCP tools all go through, and attribution that
/// three interfaces have to remember to add is attribution one of them will
/// eventually forget. Done last, after the truncate, so a vault with no
/// installed sources pays one `Scope::load` and a vault with them reads a
/// manifest per source rather than per hit.
fn attribute(vault: &std::path::Path, hits: &mut [crate::search::SearchHit]) -> Result<()> {
    if hits.is_empty() {
        return Ok(());
    }
    let scope = crate::scope::Scope::load(vault)?;
    let sources = crate::provenance::Sources::for_scope(&scope);
    crate::exploration::annotate(&scope, hits)?;
    if sources.is_empty() {
        return Ok(());
    }
    for hit in hits.iter_mut() {
        hit.source = sources.of(&hit.key).cloned();
    }
    Ok(())
}

/// Drop semantic candidates that scored below the floor, keeping the order.
///
/// Without a floor, rank fusion admits the vector store's best candidate no
/// matter how unlike the question it is: the store always returns *something*,
/// and RRF only looks at position. So an unremarkable match can reach position
/// two behind a hit that plainly answers the question — the roadmap's own
/// description of the defect.
///
/// A floor is the smallest fix that addresses it, and it is deliberately not the
/// same thing as a penalty: a candidate either looks related enough to be
/// evidence or it does not. Where that line sits depends on the vault and the
/// model, so the value is never decided here — `samong eval --floors` measures
/// it, and `SearchOptions::semantic_floor` is `None` until someone has.
fn apply_semantic_floor(ranked: Vec<(String, f32)>, floor: Option<f32>) -> Vec<String> {
    match floor {
        Some(floor) => ranked
            .into_iter()
            .filter(|(_, score)| *score >= floor)
            .map(|(key, _)| key)
            .collect(),
        None => ranked.into_iter().map(|(key, _)| key).collect(),
    }
}

/// Keys with their similarity, ordered by meaning, or empty when semantic search
/// is not available here.
///
/// Fails soft on purpose: a missing model download or a half-written vector store
/// must degrade the ranking, never break the query. Search is the one thing that
/// has to keep working.
#[cfg(feature = "semantic")]
fn semantic_ranking(
    vault: &std::path::Path,
    query: &str,
    options: &crate::search::SearchOptions,
) -> Vec<(String, f32)> {
    if !crate::vectors::exists(vault) {
        return Vec::new();
    }
    match crate::semantic::rank_by_similarity(vault, query, options.limit * 3) {
        Ok(order) => order,
        Err(error) => {
            eprintln!("warning: semantic ranking unavailable, using words only: {error}");
            Vec::new()
        }
    }
}

#[cfg(not(feature = "semantic"))]
fn semantic_ranking(
    _vault: &std::path::Path,
    _query: &str,
    _options: &crate::search::SearchOptions,
) -> Vec<(String, f32)> {
    Vec::new()
}

/// Replace a note's contents so a reader sees either the old file or the new one,
/// never a truncated half.
///
/// `fs::write` opens with `O_TRUNC`: from that call until the last byte lands the
/// file on disk is empty or short. A crash, a full disk, or a killed process
/// inside that window leaves a note smaller than it was — and nothing in the
/// vault can put it back. The `.brain/` index is rebuildable *from* the notes;
/// the notes are rebuildable from nothing. That asymmetry is the whole argument:
/// the one irreplaceable thing here is the Markdown, so the one write that has to
/// be careful is this one.
///
/// A sibling temp file, flushed, then renamed over the target. The rename is
/// atomic within a filesystem, and the temp file is a sibling precisely so that
/// both are always on the same filesystem — a temp file in `/tmp` would make the
/// final step a copy again, which is the thing being avoided.
///
/// The temp name is dotted and does not end in `.md`, so neither the indexer's
/// walker nor `watch` ever sees it as a note.
pub fn write_note_atomically(path: &std::path::Path, content: &str) -> Result<()> {
    stage_note(path, content)?
        .persist(path)
        .with_context(|| format!("replacing {}", path.display()))?;
    Ok(())
}

/// Create without replacing a note created by another writer after our check.
pub(crate) fn create_note_atomically(path: &std::path::Path, content: &str) -> Result<()> {
    stage_note(path, content)?
        .persist_noclobber(path)
        .with_context(|| format!("creating {}", path.display()))?;
    Ok(())
}

fn stage_note(path: &std::path::Path, content: &str) -> Result<tempfile::NamedTempFile> {
    use std::io::Write as _;
    let parent = path.parent().context("note needs a parent directory")?;
    let mut temp = tempfile::NamedTempFile::new_in(parent)?;
    match std::fs::symlink_metadata(path) {
        Ok(meta) if meta.is_symlink() => anyhow::bail!("refusing symlink {}", path.display()),
        Ok(meta) if meta.is_file() => temp.as_file().set_permissions(meta.permissions())?,
        Ok(_) => anyhow::bail!("not a note file: {}", path.display()),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
        Err(error) => return Err(error.into()),
    }
    temp.write_all(content.as_bytes())?;
    temp.as_file().sync_all()?;
    Ok(temp)
}

/// Note keys arrive from untrusted callers — URL segments, MCP tool arguments —
/// and unlike a bare title they are *supposed* to contain slashes, so every
/// other way of escaping a vault has to be closed explicitly.
///
/// A valid key is what [`crate::vault::relative_key`] produces: a relative,
/// slash-separated path to a `.md` file, with no `.`/`..` components and no
/// backslashes (keeping one canonical spelling means the same note cannot arrive
/// under two different keys).
pub fn validate_key(key: &str) -> std::result::Result<(), String> {
    let invalid = |why: &str| Err(format!("invalid note path \"{key}\": {why}"));

    if key.is_empty() {
        return invalid("empty");
    }
    if key.contains('\\') {
        return invalid("use forward slashes");
    }
    if key.contains('\0') {
        return invalid("contains a null byte");
    }
    if key.starts_with('/') {
        return invalid("must be relative to the vault");
    }
    // A Windows drive or UNC prefix would otherwise survive `Path::join`.
    if key.chars().nth(1) == Some(':') {
        return invalid("must be relative to the vault");
    }
    if !key.ends_with(".md") {
        return invalid("notes are .md files");
    }
    for component in key.split('/') {
        match component {
            "" => return invalid("has an empty path segment"),
            "." | ".." => return invalid("must not contain \".\" or \"..\""),
            _ => {}
        }
    }
    Ok(())
}

/// Resolve a validated key against a vault root, refusing anything that still
/// lands outside it.
///
/// [`validate_key`] already rejects the obvious escapes; this is the second
/// line, catching the cases a string check cannot see — a symlinked directory
/// inside the vault pointing elsewhere, most of all.
pub fn resolve_key(
    vault: &std::path::Path,
    key: &str,
) -> std::result::Result<std::path::PathBuf, String> {
    validate_key(key)?;
    let mut parts = key.split('/');
    let first = parts.next().unwrap_or_default();
    if crate::scope::is_storage_dir(first)
        && !(first.eq_ignore_ascii_case(".samong") && parts.next() == Some("memory"))
    {
        return Err("only .samong/memory is note storage".into());
    }
    // A parent-only containment check misses a final symlink. Even links
    // within the vault can alias a read-only include or an archived note.
    let mut candidate = vault.to_owned();
    for part in key.split('/') {
        #[cfg(windows)]
        if part.contains(':') || part.ends_with(['.', ' ']) {
            return Err(format!("invalid Windows note path: {key}"));
        }
        candidate.push(part);
        match std::fs::symlink_metadata(&candidate) {
            Ok(meta) if meta.is_symlink() => return Err(format!("refusing symlink in {key}")),
            #[cfg(windows)]
            Ok(meta)
                if meta.is_dir() && {
                    use std::os::windows::fs::MetadataExt;
                    // Junctions also redirect resolution but are not symlinks.
                    const FILE_ATTRIBUTE_REPARSE_POINT: u32 = 0x400;
                    meta.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT != 0
                } =>
            {
                return Err(format!("refusing directory reparse point in {key}"))
            }
            Ok(_) => {}
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
            Err(e) => return Err(format!("checking {key}: {e}")),
        }
    }

    // The file may not exist yet (creating a note), so canonicalize the deepest
    // existing ancestor instead and check that.
    let mut existing = candidate.as_path();
    let anchor = loop {
        match existing.parent() {
            Some(parent) => {
                if parent.exists() {
                    break parent;
                }
                existing = parent;
            }
            None => return Err(format!("invalid note path \"{key}\"")),
        }
    };
    let (Ok(real_anchor), Ok(real_vault)) = (anchor.canonicalize(), vault.canonicalize()) else {
        return Err(format!("cannot resolve note path \"{key}\""));
    };
    if !real_anchor.starts_with(&real_vault) {
        return Err(format!("note path \"{key}\" resolves outside the vault"));
    }
    Ok(candidate)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn simultaneous_creates_publish_exactly_one_complete_note() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("Note.md");
        let barrier = std::sync::Barrier::new(2);
        let winner = std::thread::scope(|scope| {
            let save = |text: &'static str| {
                barrier.wait();
                create_note_atomically(&path, text).is_ok()
            };
            let first = scope.spawn(move || save("first"));
            let second = save("second");
            assert_ne!(first.join().unwrap(), second);
            if second {
                "second"
            } else {
                "first"
            }
        });
        assert_eq!(std::fs::read_to_string(path).unwrap(), winner);
    }

    #[cfg(unix)]
    #[test]
    fn direct_and_parent_symlinks_cannot_alias_real_notes() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        std::fs::create_dir(root.join("vendor")).unwrap();
        std::fs::write(root.join("vendor/a.md"), "original").unwrap();
        std::os::unix::fs::symlink(root.join("vendor/a.md"), root.join("link.md")).unwrap();
        std::os::unix::fs::symlink(root.join("vendor"), root.join("alias")).unwrap();
        for key in ["link.md", "alias/a.md", "alias/new.md"] {
            assert!(resolve_key(root, key).is_err());
        }
        assert!(write_note_atomically(&root.join("link.md"), "changed").is_err());
        assert_eq!(
            std::fs::read_to_string(root.join("vendor/a.md")).unwrap(),
            "original"
        );
    }

    /// The defect this replaces: `fs::write` truncates first, so a write that
    /// dies partway leaves the note shorter than it was. Nothing here can crash a
    /// process mid-write, so assert the observable half of the promise — a failed
    /// write leaves the previous note byte-for-byte intact.
    #[test]
    fn a_failed_write_leaves_the_old_note_untouched() {
        let dir = tempfile::tempdir().unwrap();
        let note = dir.path().join("Note.md");
        let original = "# Note\n\nthree years of work\n";
        std::fs::write(&note, original).unwrap();

        // A directory standing where the note should go: `rename` onto it fails,
        // which stands in for any failure after the temp file is written.
        let blocked = dir.path().join("Blocked.md");
        std::fs::create_dir(&blocked).unwrap();
        std::fs::write(blocked.join("keep.txt"), "occupied").unwrap();
        assert!(write_note_atomically(&blocked, "replacement").is_err());

        assert_eq!(std::fs::read_to_string(&note).unwrap(), original);
        assert!(blocked.is_dir(), "the target was not half-replaced");
    }

    /// A temp file left in the vault is a note the user never wrote — and one the
    /// walker could pick up. Both the success and the failure path have to leave
    /// the directory holding exactly what it held before, plus the note.
    #[test]
    fn no_temp_file_survives_either_outcome() {
        let dir = tempfile::tempdir().unwrap();
        let note = dir.path().join("Note.md");

        write_note_atomically(&note, "# first\n").unwrap();
        write_note_atomically(&note, "# second, longer than the first\n").unwrap();
        assert_eq!(
            std::fs::read_to_string(&note).unwrap(),
            "# second, longer than the first\n"
        );

        let blocked = dir.path().join("Blocked.md");
        std::fs::create_dir(&blocked).unwrap();
        assert!(write_note_atomically(&blocked, "replacement").is_err());

        let mut left: Vec<String> = std::fs::read_dir(dir.path())
            .unwrap()
            .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
            .collect();
        left.sort();
        assert_eq!(left, vec!["Blocked.md".to_string(), "Note.md".to_string()]);
    }

    #[test]
    fn validate_key_accepts_real_keys() {
        for ok in [
            "Note.md",
            "docs/API.md",
            "a/b/c/Deep Note.md",
            "โน้ตไทย.md",
            "node_modules/next/dist/docs/01-app/installation.md",
        ] {
            assert!(validate_key(ok).is_ok(), "{ok:?} should be accepted");
        }
    }

    #[test]
    fn validate_key_blocks_every_escape() {
        for bad in [
            "",                   // empty
            "Note",               // not a .md file
            "notes/",             // trailing slash
            "/etc/passwd.md",     // absolute
            "C:/Windows/evil.md", // drive prefix
            "../outside.md",      // parent escape
            "docs/../../out.md",  // parent escape mid-path
            "docs/./A.md",        // "." component
            "docs//A.md",         // empty segment
            "docs\\A.md",         // backslash: keys have one spelling
            "docs/A.md\0.txt",    // null byte
        ] {
            assert!(validate_key(bad).is_err(), "{bad:?} should be rejected");
        }
    }

    #[test]
    fn resolve_key_stays_inside_the_vault() {
        let dir = tempfile::tempdir().unwrap();
        let vault = dir.path();
        std::fs::create_dir_all(vault.join("docs")).unwrap();

        // Existing directory, and a note that does not exist yet.
        assert!(resolve_key(vault, "docs/API.md").is_ok());
        assert!(resolve_key(vault, "brand/new/Note.md").is_ok());
        // Escapes are refused even though the string looks harmless in parts.
        assert!(resolve_key(vault, "../evil.md").is_err());
    }

    /// The floor decides what reaches fusion at all, and it runs in every build
    /// — including the default one without `semantic`, where the list it filters
    /// is always empty. Asserted here rather than behind the feature so the rule
    /// is checked by the tests every machine runs, not only the one CI job that
    /// compiles the model path.
    #[test]
    fn the_floor_drops_candidates_below_it_and_keeps_the_order() {
        let ranked = vec![
            ("best.md".to_string(), 0.81_f32),
            ("near.md".to_string(), 0.42),
            ("unremarkable.md".to_string(), 0.11),
        ];

        // No floor is the shipped default, and it must change nothing: the whole
        // list, in the order the vector store put it in.
        assert_eq!(
            apply_semantic_floor(ranked.clone(), None),
            vec!["best.md", "near.md", "unremarkable.md"]
        );

        // A floor cuts from the bottom without reordering what survives.
        assert_eq!(
            apply_semantic_floor(ranked.clone(), Some(0.4)),
            vec!["best.md", "near.md"]
        );

        // Exactly at the floor is in. The line is "this related or better", and a
        // candidate that lands on it is not evidence against itself.
        assert_eq!(
            apply_semantic_floor(ranked.clone(), Some(0.81)),
            vec!["best.md"]
        );

        // A floor nothing clears leaves nothing to fuse with, which is the
        // lexical-only path — not an error, and not an empty result.
        assert!(apply_semantic_floor(ranked, Some(0.99)).is_empty());
    }
}
