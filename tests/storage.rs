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
    assert!(samong::ops::resolve_key(root, ".SAMONG-stage-old/a.md").is_err());
    assert!(samong::ops::resolve_key(root, ".BRAIN/a.md").is_err());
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

#[test]
fn retry_after_archiving_checks_config_before_moving_the_old_index() {
    let dir = tempfile::tempdir().unwrap();
    let root = &dir.path().join("vault");
    fs::create_dir_all(root.join(".samong/backup")).unwrap();
    fs::create_dir_all(root.join(".samong/memory/knowledge")).unwrap();
    fs::create_dir_all(root.join(".brain")).unwrap();
    fs::write(root.join(".samong/migrating"), "1\n").unwrap();
    fs::write(root.join(".samong/backup/samong.toml"), "# original").unwrap();
    let config = root.join(".samong/config.toml");
    fs::write(&config, "# changed").unwrap();
    run(root, &["migrate"], false);
    assert!(root.join(".brain").exists());
    fs::write(&config, "# original").unwrap();
    run(root, &["migrate", "--dry-run"], true);
    assert!(root.join(".brain").exists());
    assert!(!root.join(".samong/index").exists());
    run(root, &["migrate"], true);
    assert!(root.join(".samong/backup/.brain").exists());
    assert!(!root.join(".samong/migrating").exists());
}

#[test]
fn ignore_negations_cannot_publish_backups_or_staging_copies() {
    let dir = tempfile::tempdir().unwrap();
    let root = &dir.path().join("vault");
    for folder in [
        ".samong/backup",
        ".samong-stage-test/memory",
        ".samong/memory",
    ] {
        fs::create_dir_all(root.join(folder)).unwrap();
        fs::write(root.join(folder).join("Note.md"), folder).unwrap();
    }
    fs::write(root.join(".samong/config.toml"), "[vault]\nlicense='MIT'").unwrap();
    fs::write(root.join(".samongignore"), "!*/\n!**/*.md\n").unwrap();
    let packed = dir.path().join("packed");
    run(root, &["pack", packed.to_str().unwrap()], true);
    assert!(packed.join(".samong/memory/Note.md").is_file());
    assert!(!packed.join(".samong/backup").exists());
    assert!(!packed.join(".samong-stage-test").exists());
}

#[test]
fn migration_does_not_archive_reference_directories() {
    let dir = tempfile::tempdir().unwrap();
    let root = &dir.path().join("vault");
    fs::create_dir_all(root.join(".brain/docs")).unwrap();
    fs::write(root.join(".brain/docs/Manual.md"), "reference").unwrap();
    fs::write(root.join("samong.toml"), "[scope]\ninclude=['.brain/docs']").unwrap();
    run(root, &["migrate", "--dry-run"], false);
    run(root, &["migrate"], false);
    assert!(root.join(".brain/docs/Manual.md").is_file());
    assert!(!root.join(".samong").exists());
}

#[test]
fn migrated_references_cannot_be_edited_or_packed_by_default() {
    let dir = tempfile::tempdir().unwrap();
    let root = &dir.path().join("vault");
    fs::create_dir_all(root.join("vendor/tools")).unwrap();
    fs::create_dir_all(root.join("samong-knowledge")).unwrap();
    fs::write(
        root.join("samong.toml"),
        "[vault]\nlicense='MIT'\n[scope]\ninclude=['vendor//./tools/']",
    )
    .unwrap();
    fs::write(root.join("vendor/tools/Manual.md"), "reference").unwrap();
    fs::write(root.join("samong-knowledge/Own.md"), "local").unwrap();
    run(root, &["migrate"], true);
    assert!(Scope::load(root)
        .unwrap()
        .is_reference("vendor/tools/Manual.md"));
    let output = Command::new(env!("CARGO_BIN_EXE_samong"))
        .current_dir(root)
        .env("SAMONG_CONFIG_DIR", dir.path().join("registry"))
        .env("EDITOR", "samong-missing-editor")
        .args(["edit", "Manual"])
        .output()
        .unwrap();
    assert!(!output.status.success());
    assert!(
        String::from_utf8_lossy(&output.stderr).contains("read-only reference"),
        "{output:?}"
    );
    let packed = dir.path().join("packed");
    run(root, &["pack", packed.to_str().unwrap()], true);
    assert!(packed.join(".samong/memory/knowledge/Own.md").is_file());
    assert!(packed.join(".samong/config.toml").is_file());
    for excluded in ["vendor", ".samong/backup", ".samong/index"] {
        assert!(!packed.join(excluded).exists());
    }
}

#[cfg(feature = "semantic")]
#[test]
fn migration_keeps_existing_vector_store_without_loading_a_model() {
    use samong::vectors::Store;
    let dir = tempfile::tempdir().unwrap();
    let root = &dir.path().join("vault");
    fs::create_dir_all(root.join(".brain")).unwrap();
    fs::write(root.join("Ordinary.md"), "unchanged").unwrap();
    {
        let store = Store::open(root).unwrap();
        store.claim("fixture", 2).unwrap();
        store
            .apply(
                &[("Ordinary.md".into(), "hash".into(), vec![vec![0.5, 0.25]])],
                &[],
            )
            .unwrap();
    }
    let original = fs::read(root.join(".brain/vectors.redb")).unwrap();
    run(root, &["migrate"], true);
    for path in [
        ".samong/backup/.brain/vectors.redb",
        ".samong/index/vectors.redb",
    ] {
        assert_eq!(fs::read(root.join(path)).unwrap(), original);
    }
    let entries = Store::open(root).unwrap().all().unwrap();
    assert_eq!(entries.len(), 1);
    assert_eq!(entries[0].key, "Ordinary.md");
    assert_eq!(entries[0].chunks, vec![vec![0.5, 0.25]]);
}
