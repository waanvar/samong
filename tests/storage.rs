use std::fs;
use std::path::Path;
use std::process::Command;

use samong::{exploration, scope::Scope};
use serde_json::json;

fn run(root: &Path, args: &[&str], success: bool) -> String {
    let output = Command::new(env!("CARGO_BIN_EXE_samong"))
        .current_dir(root)
        .env("SAMONG_CONFIG_DIR", root.parent().unwrap().join("registry"))
        .args(args)
        .output()
        .unwrap();
    assert_eq!(output.status.success(), success, "{output:?}");
    String::from_utf8(output.stdout).unwrap()
}

#[test]
fn migrate_preserves_bytes_links_and_checkpoints_across_index_rebuilds() {
    let dir = tempfile::tempdir().unwrap();
    let root = &dir.path().join("vault");
    let old = root.join("docs/samong-knowledge/Orders");
    fs::create_dir_all(&old).unwrap();
    let config = "# preserve comments\n[scope]\nnotes_dir = 'docs'\n";
    fs::write(root.join("samong.toml"), config).unwrap();
    fs::write(root.join("docs/Start.md"), "[[Save]]").unwrap();
    fs::write(root.join("outside.md"), "outside").unwrap();
    fs::write(root.join("app.py"), "one\ntwo\n").unwrap();
    let read = exploration::read(root, "app.py", 1, 1).unwrap();
    let evidence = serde_json::from_value(json!({
        "path":"app.py", "hash":read["hash"], "start_line":1, "end_line":1
    }))
    .unwrap();
    let body = exploration::prepare_note(
        root,
        "docs/samong-knowledge/Orders/Save.md",
        "uniqueorder [[Start]]",
        vec![evidence],
    )
    .unwrap()
    .replace('\n', "\r\n");
    fs::write(old.join("Save.md"), &body).unwrap();
    fs::write(old.join("asset.bin"), [0, 255]).unwrap();
    run(root, &["reindex"], true);
    assert!(root.join(".brain/graph.redb").is_file());
    run(root, &["migrate", "--dry-run"], true);
    assert!(!root.join(".samong").exists());
    assert!(old.is_dir());
    run(root, &["migrate"], true);
    assert!(!old.exists());
    assert!(!root.join(".brain").exists());
    assert_eq!(
        fs::read_to_string(root.join(".samong/config.toml")).unwrap(),
        config
    );
    for base in [
        ".samong/memory/knowledge",
        ".samong/backup/samong-knowledge",
    ] {
        let orders = root.join(base).join("Orders");
        assert_eq!(fs::read_to_string(orders.join("Save.md")).unwrap(), body);
        assert_eq!(fs::read(orders.join("asset.bin")).unwrap(), [0, 255]);
    }
    assert!(run(root, &["migrate"], true).contains("Already"));
    fs::remove_dir_all(root.join(".samong/index")).unwrap();
    run(root, &["reindex", "--full"], true);
    assert!(run(root, &["search", "uniqueorder"], true).contains("Save"));
    assert!(run(root, &["links", "Start"], true).contains("Save"));
    let scope = Scope::load(root).unwrap();
    assert_eq!(scope.notes().unwrap().len(), 2);
    assert!(scope
        .watch_targets()
        .unwrap()
        .contains(&root.join(".samong/memory")));
    let survey = exploration::survey(root, "", 100).unwrap();
    assert_eq!(survey["knowledge_directory"], ".samong/memory/knowledge");
    let files = survey["files"].as_array().unwrap();
    assert!(files
        .iter()
        .all(|file| !file["path"].as_str().unwrap().starts_with(".samong/")));
    assert_eq!(
        files.iter().find(|f| f["path"] == "app.py").unwrap()["next_line"],
        2
    );
}

#[test]
fn reserved_storage_is_case_insensitive_and_cannot_be_indexed_as_notes() {
    let dir = tempfile::tempdir().unwrap();
    let root = &dir.path().join("vault");
    fs::create_dir_all(root.join(".samong/backup")).unwrap();
    fs::write(
        root.join(".samong/config.toml"),
        "[scope]\ninclude = ['.Samong/backup']\n",
    )
    .unwrap();
    assert!(Scope::load(root).is_err());
    assert!(samong::ops::resolve_key(root, ".SAMONG/backup/a.md").is_err());
}

#[test]
fn conflicts_and_interrupted_migrations_keep_both_versions() {
    let dir = tempfile::tempdir().unwrap();
    let root = &dir.path().join("vault");
    fs::create_dir_all(root.join("samong-knowledge")).unwrap();
    fs::create_dir_all(root.join(".samong/memory/knowledge")).unwrap();
    fs::create_dir_all(root.join(".samong/backup")).unwrap();
    fs::write(root.join(".samong/config.toml"), "").unwrap();
    let old = root.join("samong-knowledge/a.md");
    let new = root.join(".samong/memory/knowledge/a.md");
    fs::write(&old, "old").unwrap();
    fs::write(&new, "new").unwrap();
    run(root, &["migrate"], false);
    fs::write(root.join(".samong/migrating"), "1\n").unwrap();
    run(root, &["migrate"], false);
    assert_eq!(fs::read_to_string(&old).unwrap(), "old");
    assert_eq!(fs::read_to_string(&new).unwrap(), "new");
    fs::write(&new, "old").unwrap();
    run(root, &["migrate"], true);
    assert!(!root.join(".samong/migrating").exists());
    assert!(root.join(".samong/backup/samong-knowledge/a.md").is_file());
}
