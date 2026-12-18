//! Exercise the workflow across *different* MCP processes: in-memory cursors
//! would pass a single-session test and lose all progress when an agent changes.
use std::fs;
use std::io::Write;
use std::path::Path;
use std::process::{Command, Stdio};

use samong::exploration::{self, Evidence};
use serde_json::{json, Value};

fn write(root: &Path, path: &str, text: &str) {
    let path = root.join(path);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, text).unwrap();
}

fn evidence(read: &Value) -> Value {
    json!({"path": read["path"], "hash": read["hash"],
        "start_line": read["start_line"], "end_line": read["end_line"]})
}

fn call(config: &Path, name: &str, arguments: Value) -> Value {
    let mut child = Command::new(env!("CARGO_BIN_EXE_samong-mcp"))
        .env("SAMONG_CONFIG_DIR", config)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let request = json!({"jsonrpc": "2.0", "id": 1, "method": "tools/call",
        "params": {"name": name, "arguments": arguments}});
    writeln!(child.stdin.take().unwrap(), "{request}").unwrap();
    let output = child.wait_with_output().unwrap();
    assert!(output.status.success());
    let response: Value = serde_json::from_slice(&output.stdout).unwrap();
    response["result"].clone()
}

fn text(result: &Value) -> &str {
    result["content"][0]["text"].as_str().unwrap()
}

fn data(result: Value) -> Value {
    assert_eq!(result["isError"], false, "{result}");
    serde_json::from_str(text(&result)).unwrap()
}

fn row<'a>(survey: &'a Value, path: &str) -> &'a Value {
    survey["files"]
        .as_array()
        .unwrap()
        .iter()
        .find(|r| r["path"] == path)
        .unwrap()
}

#[test]
fn thai_legacy_sources_resume_with_original_byte_evidence() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().join("project");
    let config = dir.path().join("config");
    fs::create_dir(&root).unwrap();
    let legacy = b"// \xa1\xd2\xc3\r\n// \x93\xe4\xb7\xc2\x94\n</HTML>\0";
    fs::write(root.join("menu.JSP"), legacy).unwrap();
    fs::write(root.join("menu.jar"), legacy).unwrap();
    fs::write(root.join("binary.jsp"), b"\xa1\x00\x81").unwrap();
    write(&root, "modern.txt", "ภาษาไทย");
    Command::new(env!("CARGO_BIN_EXE_samong"))
        .env("SAMONG_CONFIG_DIR", &config)
        .args(["vault", "add", "project"])
        .arg(&root)
        .status()
        .map(|status| assert!(status.success()))
        .unwrap();
    let vault = json!({"vault": "project"});
    let inventory = data(call(&config, "survey_project", vault.clone()));
    for path in ["menu.jar", "binary.jsp"] {
        assert_eq!(row(&inventory, path)["status"], "unreadable");
    }
    assert_eq!(row(&inventory, "modern.txt")["encoding"], "UTF-8");
    let read = data(call(
        &config,
        "read_project_file",
        json!({"vault":"project","path":"menu.JSP"}),
    ));
    assert_eq!(read["content"], "// การ\n// “ไทย”\n</HTML>");
    assert_eq!(read["encoding"], "TIS-620/Windows-874");
    assert_eq!(read["hash"], blake3::hash(legacy).to_hex().as_str());
    let saved = call(
        &config,
        "save_project_knowledge",
        json!({
            "vault":"project","path":".samong/memory/knowledge/menu.md","content":"# Menu",
            "sources":[evidence(&read)]
        }),
    );
    assert_eq!(saved["isError"], false, "{saved}");
    let resumed = data(call(&config, "survey_project", vault.clone()));
    assert_eq!(row(&resumed, "menu.JSP")["status"], "summarised");
    write(&root, "menu.JSP", "// การ\r\n// “ไทย”\n</HTML>");
    let changed = data(call(&config, "survey_project", vault));
    assert_eq!(row(&changed, "menu.JSP")["status"], "changed");
}

#[tokio::test(flavor = "multi_thread")]
async fn knowledge_survives_sessions_and_reindex_and_is_searchable_from_mcp_and_web() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().join("project");
    let config = dir.path().join("config");
    write(
        &root,
        "app.py",
        "def save_order():\n    validate()\n    insert_order()\n",
    );
    write(&root, "view.ts", "export const menu = 'orders';\n");
    write(
        &root,
        "db.sql",
        "INSERT INTO purchase_order VALUES (:id);\n",
    );
    // This is the only test in this binary that uses a registry. Other tests
    // call root-based functions and cannot race a process-wide environment.
    std::env::set_var("SAMONG_CONFIG_DIR", &config);
    let registry = samong::registry::Registry::open().unwrap();
    let root = registry.add("project", &root).unwrap();
    drop(registry);

    let survey = data(call(&config, "survey_project", json!({"vault":"project"})));
    assert_eq!(survey["counts"]["pending"], 3);
    assert_eq!(survey["languages"]["Python"], 1);
    assert_eq!(survey["languages"]["TypeScript"], 1);
    assert_eq!(survey["languages"]["SQL"], 1);
    let first = data(call(
        &config,
        "read_project_file",
        json!({"vault":"project",
        "path":"app.py", "limit":1}),
    ));
    assert_eq!(first["next_line"], 2);
    // Merely reading is not a checkpoint.
    let read_only = data(call(&config, "survey_project", json!({"vault":"project"})));
    assert_eq!(row(&read_only, "app.py")["next_line"], 1);
    let note = ".samong/memory/knowledge/orders-save.md";
    let saved = call(
        &config,
        "save_project_knowledge",
        json!({"vault":"project",
        "path":note, "content":"# บันทึกใบสั่งซื้อ orders\n\nการบันทึกเรียก save_order; ตรวจสอบ validation ก่อน INSERT purchase_order.\nยังไม่ได้ยืนยัน transaction ขณะรัน",
        "sources":[evidence(&first)]}),
    );
    assert_eq!(saved["isError"], false, "{saved}");
    let resumed = data(call(&config, "survey_project", json!({"vault":"project"})));
    assert_eq!(row(&resumed, "app.py")["status"], "partial");
    assert_eq!(row(&resumed, "app.py")["next_line"], 2);
    assert_eq!(
        resumed["counts"]["files"], 3,
        "generated notes must not become new source tasks"
    );

    // Stale and blind overwrites must preserve the checkpoint byte for byte.
    let before = fs::read(root.join(note)).unwrap();
    for base in [Value::Null, json!("wrong")] {
        let mut args = json!({"vault":"project", "path":note,
            "content":"replacement", "sources":[evidence(&first)]});
        if !base.is_null() {
            args["base_hash"] = base;
        }
        let result = call(&config, "save_project_knowledge", args);
        assert_eq!(result["isError"], true);
        assert_eq!(fs::read(root.join(note)).unwrap(), before);
    }
    let rest = data(call(
        &config,
        "read_project_file",
        json!({"vault":"project",
        "path":"app.py", "start_line":2}),
    ));
    let read_note = call(
        &config,
        "read_note",
        json!({"vault":"project", "path":note}),
    );
    let hash = text(&read_note)
        .split("base_hash=")
        .nth(1)
        .unwrap()
        .split_whitespace()
        .next()
        .unwrap();
    let result = call(
        &config,
        "save_project_knowledge",
        json!({"vault":"project",
        "path":note, "base_hash":hash,
        "content":"# บันทึกใบสั่งซื้อ orders\n\nตรวจสอบ validation แล้วเรียก INSERT purchase_order. ยังไม่ได้ยืนยัน transaction ขณะรัน",
        "sources":[evidence(&first), evidence(&rest)]}),
    );
    assert_eq!(result["isError"], false, "{result}");
    fs::remove_dir_all(root.join(".samong/index")).unwrap();
    let resumed = data(call(&config, "survey_project", json!({"vault":"project"})));
    assert_eq!(row(&resumed, "app.py")["status"], "summarised");
    assert!(row(&resumed, "app.py")["next_line"].is_null());
    let hits = call(
        &config,
        "search_notes",
        json!({"vault":"project", "query":"ใบสั่งซื้อ"}),
    );
    assert_eq!(hits["isError"], false, "{hits}");
    assert!(text(&hits).contains(note), "{hits}");

    // Serve the same index through the route used by the search bar.
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();
    use std::future::IntoFuture;
    let server = tokio::spawn(
        axum::serve(
            listener,
            samong::server::router(samong::server::AppState::new()),
        )
        .into_future(),
    );
    let hits: Value = reqwest::Client::new()
        .get(format!(
            "http://{address}/api/search?vault=project&q=purchase_order"
        ))
        .send()
        .await
        .unwrap()
        .error_for_status()
        .unwrap()
        .json()
        .await
        .unwrap();
    assert!(
        hits.as_array().unwrap().iter().any(|h| h["path"] == note),
        "{hits}"
    );
    assert_eq!(hits[0]["stale_sources"], json!([]));
    server.abort();
    let _ = server.await;

    write(&root, "app.py", "def save_order():\n    changed()\n");
    let stale = call(
        &config,
        "search_notes",
        json!({"vault":"project","query":"purchase_order"}),
    );
    assert!(
        text(&stale).contains("stale or unverifiable source: app.py"),
        "{stale}"
    );
    let changed = data(call(&config, "survey_project", json!({"vault":"project"})));
    assert_eq!(row(&changed, "app.py")["status"], "changed");
    assert_eq!(row(&changed, "app.py")["next_line"], 1);
    assert_eq!(row(&changed, "app.py")["stale_notes"][0], note);
    let bad = call(
        &config,
        "save_project_knowledge",
        json!({"vault":"project",
        "path":".samong/memory/knowledge/stale.md", "content":"Old claim", "sources":[evidence(&first)]}),
    );
    assert_eq!(bad["isError"], true);
    assert!(!root.join(".samong/memory/knowledge/stale.md").exists());
    fs::remove_file(root.join("app.py")).unwrap();
    let deleted = data(call(&config, "survey_project", json!({"vault":"project"})));
    assert_eq!(deleted["missing_or_excluded_sources"][0]["path"], "app.py");
}

#[test]
fn discovery_is_paginated_language_independent_and_respects_ignored_and_binary_files() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    write(root, "a.unknown-language", "custom language\n");
    write(root, "b.php", "<?php echo 1;\n");
    // `bin` is also a conventional source directory (including our own
    // src/bin). Do not mistake it for generated output across all languages.
    write(root, "src/bin/entry.rs", "fn main() {}\n");
    write(root, "c.bin", "binary\0bytes");
    write(root, ".env", "PASSWORD=not-a-real-secret");
    write(root, "Node_Modules/hidden.js", "dependency");
    write(root, "target/generated.rs", "generated");
    write(root, "ignored/x.py", "ignored");
    write(root, ".gitignore", "ignored/\n");
    write(root, "private.sql", "ignored too");
    write(root, ".samongignore", "private.sql\n");
    let all = exploration::survey(root, "", 200).unwrap();
    assert_eq!(row(&all, "a.unknown-language")["status"], "pending");
    assert_eq!(row(&all, "c.bin")["status"], "unreadable");
    assert_eq!(row(&all, "src/bin/entry.rs")["status"], "pending");
    let mut paths = Vec::new();
    let mut after = String::new();
    loop {
        let page = exploration::survey(root, &after, 1).unwrap();
        for file in page["files"].as_array().unwrap() {
            paths.push(file["path"].as_str().unwrap().to_string());
        }
        match page["next_after"].as_str() {
            Some(next) => after = next.into(),
            None => break,
        }
    }
    assert_eq!(
        paths.len(),
        all["counts"]["files"].as_u64().unwrap() as usize
    );
    assert!(!paths.iter().any(|p| p.contains("hidden")
        || p.contains("ignored")
        || p == ".env"
        || p == "private.sql"));
    for path in [
        "../outside.py",
        "C:/file.py",
        "/absolute.py",
        "a.unknown-language:stream",
        "ignored/x.py",
        "private.sql",
        ".env",
        "Node_Modules/hidden.js",
    ] {
        assert!(exploration::read(root, path, 1, 10).is_err(), "{path}");
    }
    assert!(exploration::read(root, "b.php", 0, 10).is_err());
    assert!(exploration::read(root, "b.php", 2, 10).is_err());
    assert!(exploration::survey(root, "", 0).is_err());
    assert!(exploration::read(root, "b.php", 1, 201).is_err());
}

#[test]
fn coverage_uses_union_of_current_ranges_and_reports_first_hole() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    write(root, "task.cs", "one\ntwo\nthree\nfour\nfive\n");
    for (name, start, end) in [("begin", 1, 1), ("overlap", 1, 2), ("end", 4, 5)] {
        let read = exploration::read(root, "task.cs", start, end - start + 1).unwrap();
        let note = format!("samong-knowledge/{name}.md");
        let content = exploration::prepare_note(
            root,
            &note,
            "# Summary",
            vec![serde_json::from_value(evidence(&read)).unwrap()],
        )
        .unwrap();
        write(root, &note, &content);
    }
    let note = root.join("samong-knowledge/begin.md");
    let content = fs::read_to_string(&note).unwrap();
    fs::write(note, content.replace('\n', "\r\n")).unwrap();
    let survey = exploration::survey(root, "", 50).unwrap();
    assert_eq!(row(&survey, "task.cs")["next_line"], 3);
}

#[test]
fn notes_dir_is_respected_and_unsearchable_destinations_fail_before_writing() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    write(root, "samong.toml", "[scope]\nnotes_dir = 'docs'\n");
    write(root, "src/app.rb", "puts 'hello'\n");
    let read = exploration::read(root, "src/app.rb", 1, 10).unwrap();
    let sources: Vec<Evidence> = vec![serde_json::from_value(evidence(&read)).unwrap()];
    let note = "docs/samong-knowledge/ruby.md";
    assert!(exploration::prepare_note(
        root,
        "samong-knowledge/wrong.md",
        "# Wrong",
        sources.clone()
    )
    .is_err());
    assert!(exploration::prepare_note(root, note, "# Ruby", sources.clone()).is_ok());
    assert_eq!(
        exploration::survey(root, "", 50).unwrap()["knowledge_directory"],
        "docs/samong-knowledge"
    );
    write(root, "docs/.gitignore", "samong-knowledge/\n");
    assert!(exploration::prepare_note(root, note, "# Ruby", sources.clone()).is_err());
    assert!(!root.join(note).exists());
    write(
        root,
        "docs/.gitignore",
        "samong-knowledge/\n!samong-knowledge/ruby.md\n",
    );
    assert!(
        exploration::prepare_note(root, note, "# Ruby", sources.clone()).is_err(),
        "a file whitelist cannot rescue a pruned parent directory"
    );
    fs::remove_file(root.join("docs/.gitignore")).unwrap();
    write(
        root,
        "samong.toml",
        "[scope]\nnotes_dir = 'docs'\nexclude = ['samong-knowledge/**']\n",
    );
    assert!(exploration::prepare_note(root, note, "# Ruby", sources).is_err());
}

#[test]
fn invalid_evidence_and_oversized_text_cannot_claim_progress() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    write(root, "empty.go", "");
    let read = exploration::read(root, "empty.go", 1, 20).unwrap();
    assert_eq!(read["end_line"], 1);
    let mut source: Evidence = serde_json::from_value(evidence(&read)).unwrap();
    source.end_line = 2;
    assert!(
        exploration::prepare_note(root, "samong-knowledge/bad.md", "# Bad", vec![source]).is_err()
    );
    write(root, "long.js", &"a".repeat(33 * 1024));
    assert!(exploration::read(root, "long.js", 1, 20).is_err());
    write(root, "large.js", &"a".repeat(1024 * 1024 + 1));
    assert_eq!(
        row(&exploration::survey(root, "", 50).unwrap(), "large.js")["status"],
        "unreadable"
    );
    write(
        root,
        "samong-knowledge/broken.md",
        "# Broken\n\n## Source evidence\n\n```json\nnot json\n```\n",
    );
    assert!(
        exploration::survey(root, "", 50).is_err(),
        "corrupted checkpoints must not silently reset progress"
    );
}

#[cfg(unix)]
#[test]
fn source_and_destination_symlinks_cannot_escape_or_alias_the_vault() {
    use std::os::unix::fs::symlink;
    let dir = tempfile::tempdir().unwrap();
    let other = tempfile::tempdir().unwrap();
    write(dir.path(), "real.py", "hello\n");
    write(other.path(), "outside.py", "outside\n");
    symlink(other.path(), dir.path().join("escape")).unwrap();
    symlink(dir.path().join("real.py"), dir.path().join("alias.py")).unwrap();
    for path in ["escape/outside.py", "alias.py"] {
        assert!(exploration::read(dir.path(), path, 1, 20).is_err());
    }
    symlink(other.path(), dir.path().join("samong-knowledge")).unwrap();
    let read = exploration::read(dir.path(), "real.py", 1, 20).unwrap();
    assert!(exploration::prepare_note(
        dir.path(),
        "samong-knowledge/escape.md",
        "# Escape",
        vec![serde_json::from_value(evidence(&read)).unwrap()]
    )
    .is_err());
}
