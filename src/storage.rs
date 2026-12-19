//! A published config selects the new layout. Stage copies on the same volume
//! so interruption before publication leaves the entire old vault usable.
use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{bail, Context, Result};

use crate::scope::{Scope, CONFIG_FILE};
use crate::vault::BRAIN_DIR;

const CONFIG: &str = ".samong/config.toml";
const PENDING: &str = ".samong/migrating";
const MEMORY: &str = ".samong/memory";

fn present(path: &Path) -> Result<bool> {
    match fs::symlink_metadata(path) {
        Ok(meta) if meta.is_symlink() => bail!("refusing symlink {}", path.display()),
        Ok(_) => Ok(true),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(false),
        Err(e) => Err(e).with_context(|| format!("checking {}", path.display())),
    }
}

pub fn config_name(root: &Path) -> Result<&'static str> {
    if present(&root.join(".samong"))? && present(&root.join(CONFIG))? {
        if root.join(CONFIG_FILE).try_exists()? && !root.join(PENDING).try_exists()? {
            bail!(
                "both samong.toml and .samong/config.toml exist; resolve the conflicting configs"
            );
        }
        return Ok(CONFIG);
    }
    Ok(CONFIG_FILE)
}

pub fn memory(root: &Path) -> Result<Option<PathBuf>> {
    if config_name(root)? != CONFIG {
        return Ok(None);
    }
    let path = root.join(MEMORY);
    present(&path)?;
    Ok(Some(path))
}

pub fn index(root: &Path) -> Result<PathBuf> {
    let path = if config_name(root)? == CONFIG {
        root.join(".samong/index")
    } else {
        root.join(BRAIN_DIR)
    };
    present(&path)?;
    Ok(path)
}

pub(crate) fn write_storage_ignore(storage: &Path) -> Result<()> {
    fs::write(
        storage.join(".gitignore"),
        "/index/\n/cache/\n/backup/\n/migrating\n",
    )?;
    Ok(())
}

fn stage(root: &Path) -> Result<tempfile::TempDir> {
    let temp = tempfile::Builder::new()
        .prefix(".samong-stage-")
        .tempdir_in(root)?;
    fs::create_dir_all(temp.path().join("memory/knowledge"))?;
    write_storage_ignore(temp.path())?;
    fs::write(temp.path().join("config.toml"), "")?;
    Ok(temp)
}

pub fn initialize(root: &Path) -> Result<()> {
    if let Some(path) = memory(root)? {
        // Empty directories do not survive a git checkout. A recursive watcher
        // needs its root even before the first knowledge note is saved.
        if !path.is_dir() {
            fs::create_dir_all(path)?;
        }
        return Ok(());
    }
    if [CONFIG_FILE, BRAIN_DIR, "samong-knowledge"]
        .iter()
        .any(|name| root.join(name).exists())
    {
        return Ok(());
    }
    if present(&root.join(".samong"))? {
        bail!("existing .samong has no config.toml; refusing to overwrite it");
    }
    let temp = stage(root)?;
    if let Err(error) = fs::rename(temp.path(), root.join(".samong")) {
        // Another process may have initialized this vault concurrently.
        if config_name(root)? != CONFIG {
            return Err(error.into());
        }
    }
    Ok(())
}

// Copy all files, including attachments. Comparing a sorted inventory also
// catches files that appeared or disappeared between staging and cutover.
fn inventory(path: &Path) -> Result<Vec<(PathBuf, blake3::Hash)>> {
    let mut files = Vec::new();
    let mut dirs = vec![path.to_owned()];
    while let Some(dir) = dirs.pop() {
        for entry in fs::read_dir(dir)? {
            let entry = entry?;
            let file = entry.path();
            let kind = entry.file_type()?;
            if kind.is_dir() {
                dirs.push(file);
            } else if kind.is_file() {
                files.push((
                    file.strip_prefix(path)?.to_owned(),
                    blake3::hash(&fs::read(file)?),
                ));
            } else {
                bail!("unsupported file or symlink {}", file.display());
            }
        }
    }
    files.sort_by(|a, b| a.0.cmp(&b.0));
    Ok(files)
}

fn legacy_knowledge(scope: &Scope) -> Result<PathBuf> {
    let mut path = scope.root().to_owned();
    for part in scope.notes_root().strip_prefix(scope.root())? {
        if part.eq_ignore_ascii_case(BRAIN_DIR) {
            bail!("scope.notes_dir overlaps Samong storage; move notes out before migrating");
        }
        path.push(part);
        present(&path)?;
    }
    Ok(path.join("samong-knowledge"))
}

pub fn migrate(root: &Path, dry_run: bool) -> Result<()> {
    let scope = Scope::load(root)?;
    let knowledge = legacy_knowledge(&scope)?;
    let config = root.join(CONFIG_FILE);
    let brain = root.join(BRAIN_DIR);
    let destination = root.join(".samong");
    let pending = root.join(PENDING);
    let backup = destination.join("backup");
    let target = destination.join("memory/knowledge");
    if present(&destination)? {
        if scope.memory().is_none() {
            bail!("existing .samong has no config.toml; refusing to merge");
        }
        if !present(&pending)? {
            if present(&knowledge)? || present(&brain)? {
                bail!("both layouts exist; refusing to overwrite existing .samong data");
            }
            println!("Already using .samong");
            return Ok(());
        }
        println!("Resuming migration");
    } else {
        let files = if present(&knowledge)? {
            inventory(&knowledge)?
        } else {
            Vec::new()
        };
        let notes = scope.notes()?;
        for (path, _) in &files {
            if path.extension().is_some_and(|ext| ext == "md") {
                let original = knowledge.join(path);
                if !notes.contains(&original)
                    || scope.is_reference(
                        &crate::vault::relative_key(root, &original)
                            .context("invalid knowledge path")?,
                    )
                {
                    bail!(
                        "excluded or reference note {}; resolve its scope before migrating",
                        original.display()
                    );
                }
                fs::read_to_string(original)?;
            }
        }
        crate::exploration::validate_checkpoints(root)?;
        let has_config = present(&config)?;
        let has_brain = present(&brain)?;
        println!(
            "{} file(s) from {} -> .samong/memory/knowledge",
            files.len(),
            knowledge.display()
        );
        println!(
            "Config -> .samong/config.toml; rebuild .samong/index; originals -> .samong/backup"
        );
        if dry_run {
            return Ok(());
        }
        let temp = stage(root)?;
        let staged = temp.path().join("memory/knowledge");
        for (path, hash) in files {
            let copy = staged.join(&path);
            fs::create_dir_all(copy.parent().unwrap())?;
            // A case-insensitive destination can collapse distinct source keys.
            fs::File::create_new(&copy)
                .with_context(|| format!("conflicting path {}", path.display()))?;
            fs::copy(knowledge.join(&path), &copy)?;
            if blake3::hash(&fs::read(&copy)?) != hash {
                bail!("copy verification failed for {}", path.display());
            }
        }
        if has_config {
            fs::copy(&config, temp.path().join("config.toml"))?;
        }
        if has_brain && present(&brain.join("vectors.redb"))? {
            fs::create_dir(temp.path().join("index"))?;
            fs::copy(
                brain.join("vectors.redb"),
                temp.path().join("index/vectors.redb"),
            )?;
            println!("Run samong embed to refresh vectors for moved note keys");
        }
        fs::create_dir(temp.path().join("backup"))?;
        fs::write(temp.path().join("migrating"), "1\n")?;
        fs::rename(temp.path(), &destination).context("publishing .samong")?;
    }

    if !present(&backup)? || !present(&target)? || fs::read_to_string(&pending)? != "1\n" {
        bail!("incomplete migration state; check .samong/backup");
    }
    // A retry can start after the legacy directory has already been archived.
    // Check the complete inventory before modifying any remaining originals.
    let archived = backup.join("samong-knowledge");
    if present(&archived)? && inventory(&archived)? != inventory(&target)? {
        bail!("archived knowledge differs from the staged copy; both copies retained");
    }
    let archived_config = backup.join(CONFIG_FILE);
    if present(&archived_config)? && fs::read(&archived_config)? != fs::read(root.join(CONFIG))? {
        bail!("archived config differs from the staged copy; both copies retained");
    }
    if present(&knowledge)? && inventory(&knowledge)? != inventory(&target)? {
        bail!("knowledge changed during migration; both copies retained");
    }
    if present(&config)? && fs::read(&config)? != fs::read(root.join(CONFIG))? {
        bail!("config changed during migration; both copies retained");
    }
    for source in [&knowledge, &config, &brain] {
        if present(source)? {
            let saved = backup.join(source.file_name().unwrap());
            if present(&saved)? {
                bail!("backup already exists at {}", saved.display());
            }
            if !dry_run {
                fs::rename(source, &saved).with_context(|| {
                    format!("archiving {}; retry samong migrate", source.display())
                })?;
            }
        }
    }
    if !dry_run {
        let migrated = Scope::load(root)?.notes()?;
        let originals = backup.join("samong-knowledge");
        if present(&originals)? {
            for (relative, hash) in inventory(&originals)? {
                let copy = target.join(&relative);
                if blake3::hash(&fs::read(&copy)?) != hash
                    || (relative.extension().is_some_and(|ext| ext == "md")
                        && !migrated.contains(&copy))
                {
                    bail!(
                        "could not verify migrated file {}; originals in .samong/backup",
                        relative.display()
                    );
                }
            }
        }
        crate::exploration::validate_checkpoints(root)?;
        let report = crate::indexer::reindex(root, true)
            .context("retry samong migrate to finish rebuilding the index")?;
        fs::remove_file(pending)?;
        println!("{report}\nMigration complete. Originals retained in .samong/backup");
    }
    Ok(())
}
