use std::collections::{BTreeSet, HashSet};
use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process;

use anyhow::{bail, Context, Result};
use clap::{Parser, Subcommand};

use crate::graph::Graph;
use crate::indexer;
use crate::registry::Registry;
use crate::scope::Scope;
use crate::vault;
use crate::watch;

#[derive(Parser)]
#[command(
    name = "samong",
    version,
    about = "A local-first, Obsidian-compatible knowledge base"
)]
pub struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Move this vault's Samong data into .samong and keep a local backup
    Migrate {
        /// Check paths and show the plan without writing
        #[arg(long)]
        dry_run: bool,
    },
    /// Create a new, empty note and index it
    New { title: String },
    /// Open a note in $EDITOR, then reindex it
    Edit { title: String },
    /// Delete a note and report backlinks that will dangle
    Delete { title: String },
    /// Rename a note and rewrite every [[wikilink]] pointing at it
    Rename { old: String, new: String },
    /// Sync the link graph and full-text index with the .md files on disk
    Reindex {
        /// Rebuild everything from scratch instead of only changed files
        #[arg(long)]
        full: bool,
    },
    /// Embed notes locally so search can rank by meaning as well as by words
    ///
    /// Separate from `reindex` because it is not free: it needs an embedding
    /// model on disk, which the first run downloads, and it takes real time per
    /// note. Run it when you want semantic search; search picks it up on its own.
    /// Only available in builds compiled with the `semantic` feature.
    Embed {
        /// Also embed read-only reference notes from `scope.include`
        ///
        /// Off by default because it is where the time goes: on a vault of 430
        /// notes, 425 of them vendored documentation, embedding everything took
        /// 11m25s and the vendored files were 95% of it. They stay searchable by
        /// words either way.
        #[arg(long)]
        reference: bool,
    },
    /// Copy the shareable part of this vault into a directory, ready to publish
    ///
    /// Copies the notes you wrote and the vault manifest. It exists
    /// because handing someone your vault folder hands them more than you think:
    /// The index holds a second copy of every note's text, and the titles of
    /// notes you deleted linger in the index file until their pages are reused.
    Pack {
        /// Directory to write the publishable copy into (must not already hold files)
        dest: PathBuf,
        /// Include read-only reference notes pulled in by `scope.include`
        ///
        /// Off by default: those files belong to someone else, and many of the
        /// licences they ship under do not permit redistribution.
        #[arg(long)]
        include_reference: bool,
    },
    /// Show forward links and backlinks for a note
    Links {
        title: String,
        /// Also show backlinks from every registered vault
        #[arg(long)]
        all_vaults: bool,
    },
    /// List notes that no other note links to
    Orphans,
    /// List links that point at notes that do not exist
    Broken,
    /// Full-text search across the vault
    Search {
        query: String,
        /// Search a registered vault by name instead of the current directory
        #[arg(long, conflicts_with = "all_vaults")]
        vault: Option<String>,
        /// Search every registered vault
        #[arg(long)]
        all_vaults: bool,
        /// Maximum results to show
        #[arg(long, default_value_t = crate::search::DEFAULT_LIMIT)]
        limit: usize,
        /// Drop semantic candidates below this cosine similarity before fusing.
        /// e5 scores sit high — unrelated text still reaches ~0.75 — so useful
        /// values start around 0.8 (see docs/EVAL.md for measuring one)
        #[arg(long, value_name = "F")]
        semantic_floor: Option<f32>,
        /// Show what each result was ranked on: its place by words, its place
        /// and cosine by meaning, and what the floor dropped
        #[arg(long)]
        explain: bool,
    },
    /// Print every link-graph edge as "from -> to"
    Graph {
        /// Combine the graphs of every registered vault (nodes prefixed "vault/")
        #[arg(long)]
        all_vaults: bool,
    },
    /// List every note's key — the identity used by `answers`, links and MCP
    List,
    /// Watch the vault and keep the index up to date automatically
    Watch,
    /// Manage the central vault registry (~/.config/samong)
    Vault {
        #[command(subcommand)]
        action: VaultAction,
    },
    /// Report on the vault: what is in scope, what was skipped, and any
    /// ambiguous note titles
    Doctor,
    /// Score search against questions somebody actually asked
    ///
    /// Takes a TOML file of questions paired with the notes that answer them,
    /// runs each one through the same search the CLI, API and MCP server use,
    /// and reports hit@k, MRR, and how often a question the vault cannot answer
    /// gets answered anyway. Exists because "this ranking feels better" is not a
    /// measurement, and the roadmap's similarity floor has to be set from one.
    Eval {
        /// TOML file of questions (see `docs/EVAL.md` for the format)
        questions: PathBuf,
        /// The k in hit@k, and how many results each question may return
        #[arg(long, default_value_t = 5)]
        at: usize,
        /// Score a registered vault by name instead of the current directory
        #[arg(long)]
        vault: Option<String>,
        /// Drop semantic candidates below this cosine similarity before fusing
        /// (e5 scores sit high; useful values start around 0.8)
        #[arg(long, value_name = "F")]
        semantic_floor: Option<f32>,
        /// Score the set once per floor and print a row for each, starting with
        /// no floor at all — the measurement a default is supposed to come from.
        /// Try 0.70,0.75,0.80,0.84,0.88,0.92: identical rows usually mean the
        /// range sits below every score, not that the floor does nothing
        // Comma-separated, not a greedy multi-value list: `num_args = 1..` made
        // `--floors 0.2,0.3 questions.toml` swallow the file path as another
        // float and fail with "invalid float literal", which reads like the
        // numbers are wrong when it is the argument that ate the filename.
        #[arg(long, value_name = "F", value_delimiter = ',')]
        floors: Vec<f32>,
        /// Print the cosine of each right answer and of each unanswerable
        /// question's closest candidate — the ranges a floor is chosen from
        #[arg(long)]
        explain: bool,
    },
    /// Update samong to the latest GitHub release
    Update {
        /// Only report whether an update is available; don't install it
        #[arg(long)]
        check: bool,
    },
}

#[derive(Subcommand)]
enum VaultAction {
    /// Register a vault under a name usable in [[name/note]] links
    Add { name: String, path: PathBuf },
    /// Install someone else's vault into this one as read-only reference notes
    ///
    /// Clones a git repository into the current vault, wires it into
    /// `scope.include`, and keeps it out of your own git history. The notes it
    /// brings are read-only: an edit would be erased by the next update, and the
    /// content is not yours to change.
    Install {
        /// Git URL of the vault to install
        url: String,
        /// Directory to clone into, relative to the vault root
        #[arg(long, default_value = "vendor")]
        into: String,
        /// Directory name to use instead of the repository's
        #[arg(long)]
        name: Option<String>,
    },
    /// Pull the latest content for installed vaults
    Update {
        /// Only this one, by directory name. Omit to update every installed vault.
        name: Option<String>,
    },
    /// Check that installed vaults are what their publishers published
    ///
    /// Reports who signed each one, whether the signer is still the one seen at
    /// install time, and whether anything has been changed locally.
    Verify {
        /// Only this one, by directory name. Omit to check every installed vault.
        name: Option<String>,
        /// Fail when a vault cannot be proven, not only when something is wrong.
        /// For scripts; unsigned vaults are the common case, so this is off by
        /// default.
        #[arg(long)]
        require_signature: bool,
    },
    /// List every registered vault
    List,
    /// Remove a vault from the registry (files are left untouched)
    Remove { name: String },
}

/// The vault is always the current working directory.
fn vault_root() -> Result<PathBuf> {
    Ok(env::current_dir()?)
}

/// Resolve the editor to launch: $EDITOR (split on whitespace so values like
/// "code --wait" work), falling back to a sensible platform default.
fn editor_command() -> (String, Vec<String>) {
    if let Ok(editor) = env::var("EDITOR") {
        let mut parts = editor.split_whitespace().map(str::to_string);
        if let Some(program) = parts.next() {
            return (program, parts.collect());
        }
    }
    if cfg!(windows) {
        ("notepad".to_string(), Vec::new())
    } else {
        ("vi".to_string(), Vec::new())
    }
}

/// Path for human eyes: hide the `\\?\` verbatim prefix canonicalize adds on Windows.
fn display_path(path: &Path) -> String {
    let s = path.display().to_string();
    s.strip_prefix(r"\\?\").map(str::to_string).unwrap_or(s)
}

fn require_note(vault: &Path, title: &str) -> Result<vault::Note> {
    vault::find_note(vault, title)?.with_context(|| format!("note \"{title}\" does not exist"))
}

fn cmd_edit(vault: &Path, title: &str) -> Result<()> {
    let note = require_note(vault, title)?;
    crate::ops::reject_reference_write(&Scope::load(vault)?, &note.key, "edit")?;
    let (program, args) = editor_command();
    let status = process::Command::new(&program)
        .args(&args)
        .arg(&note.path)
        .status()
        .with_context(|| format!("launching editor \"{program}\""))?;
    if !status.success() {
        bail!("editor \"{program}\" exited with {status}");
    }
    let report = indexer::reindex(vault, false)?;
    println!("{report}");
    Ok(())
}

fn cmd_delete(vault: &Path, title: &str) -> Result<()> {
    let note = require_note(vault, title)?;
    crate::ops::reject_reference_write(&Scope::load(vault)?, &note.key, "delete")?;
    indexer::reindex(vault, false)?;

    // Scoped so the db handle is released before the reindex below reopens it.
    let dangling: Vec<String> = {
        let graph = Graph::open(vault)?;
        let sources = graph
            .backlinks(title)?
            .into_iter()
            .filter(|source_key| *source_key != note.key) // a self-link is not dangling
            .collect();
        crate::ops::keys_to_titles(sources)
    };

    fs::remove_file(&note.path).with_context(|| format!("deleting {}", note.path.display()))?;
    indexer::reindex(vault, false)?;

    println!("deleted \"{title}\"");
    if !dangling.is_empty() {
        println!("warning: {} note(s) still link to it:", dangling.len());
        for source in dangling {
            println!("  {source} -> [[{title}]]");
        }
    }
    Ok(())
}

fn cmd_rename(vault: &Path, old: &str, new: &str) -> Result<()> {
    let note = require_note(vault, old)?;
    let scope = Scope::load(vault)?;
    crate::ops::reject_reference_write(&scope, &note.key, "rename")?;
    if vault::find_note(vault, new)?.is_some() {
        bail!("note \"{new}\" already exists");
    }
    indexer::reindex(vault, false)?;

    // Rewrite [[old]] in every note that links here (including self-links).
    // Scoped so the db handle is released before the reindex below reopens it.
    let source_keys: BTreeSet<String> = {
        let graph = Graph::open(vault)?;
        graph.backlinks(old)?.into_iter().collect()
    };
    let mut rewritten_links = 0;
    let mut rewritten_notes = 0;
    let mut skipped_reference = 0;
    for source_key in &source_keys {
        // Keys are vault-relative paths, so the file is addressed directly —
        // no title lookup, and no ambiguity when several notes share a title.
        let source_path = vault.join(source_key);
        if !source_path.is_file() {
            continue; // dangling backlink from an already-deleted note
        }
        if scope.is_reference(source_key) {
            // A dependency's own docs may well mention this title; rewriting
            // them would edit someone else's package and be lost on reinstall.
            skipped_reference += 1;
            continue;
        }
        let content = fs::read_to_string(&source_path)
            .with_context(|| format!("reading {}", source_path.display()))?;
        let (updated, count) = vault::rewrite_wikilinks(&content, old, new);
        if count > 0 {
            fs::write(&source_path, updated)
                .with_context(|| format!("writing {}", source_path.display()))?;
            rewritten_links += count;
            rewritten_notes += 1;
        }
    }

    // Move the file itself (keeping it in the same directory), then resync.
    let new_path = note.path.with_file_name(format!("{new}.md"));
    fs::rename(&note.path, &new_path)
        .with_context(|| format!("renaming {} -> {}", note.path.display(), new_path.display()))?;
    indexer::reindex(vault, false)?;

    println!("renamed \"{old}\" -> \"{new}\"");
    println!("updated {rewritten_links} link(s) in {rewritten_notes} note(s)");
    if skipped_reference > 0 {
        println!("left {skipped_reference} read-only reference note(s) untouched (scope.include)");
    }
    Ok(())
}

fn cmd_orphans(vault: &Path) -> Result<()> {
    indexer::reindex(vault, false)?;
    let graph = Graph::open(vault)?;
    let mut found = false;
    for note in vault::list_notes(vault)? {
        if graph.backlinks(&note.title)?.is_empty() {
            println!("{}", note.title);
            found = true;
        }
    }
    if !found {
        println!("no orphans");
    }
    Ok(())
}

/// Does a raw link target resolve to a note in another registered vault?
fn resolves_cross_vault(registry: &Registry, target: &str) -> Result<bool> {
    let Some((vault_name, title)) = vault::split_cross_vault(target) else {
        return Ok(false);
    };
    let Some(other_vault) = registry.get(vault_name)? else {
        return Ok(false);
    };
    Ok(vault::find_note(&other_vault, title)?.is_some())
}

fn cmd_broken(vault: &Path) -> Result<()> {
    indexer::reindex(vault, false)?;
    let titles: HashSet<String> = vault::list_notes(vault)?
        .into_iter()
        .map(|n| n.title)
        .collect();
    let registry = Registry::open()?;
    let mut found = false;
    let edges = {
        let graph = Graph::open(vault)?;
        graph.all_edges()?
    };
    for (from_key, to) in edges {
        if titles.contains(&to) || resolves_cross_vault(&registry, &to)? {
            continue;
        }
        let from = crate::graph::title_from_key(&from_key).unwrap_or(from_key);
        println!("{from} -> [[{to}]]");
        found = true;
    }
    if !found {
        println!("no broken links");
    }
    // Some of those targets may well exist inside a reference source that is
    // simply not installed here, so don't let the report imply the vault is rotten.
    let missing = Scope::load(vault)?.missing_include_roots();
    if found && !missing.is_empty() {
        println!(
            "note: scope.include director{} not present here ({}) — some targets above \
             may resolve once they are installed",
            if missing.len() == 1 { "y" } else { "ies" },
            missing.join(", ")
        );
    }
    Ok(())
}

fn cmd_links(vault: &Path, title: &str, all_vaults: bool) -> Result<()> {
    let (forward, back) = {
        let graph = Graph::open(vault)?;
        (
            // A title can name more than one file; show the links of all of them.
            graph.forward_links_for_title(title)?,
            crate::ops::keys_to_titles(graph.backlinks(title)?),
        )
    };

    let sharing = vault::find_notes(vault, title)?;
    if sharing.len() > 1 {
        println!(
            "note: {} files share the title \"{title}\" ({}) — their links are merged below",
            sharing.len(),
            sharing
                .iter()
                .map(|n| n.key.as_str())
                .collect::<Vec<_>>()
                .join(", ")
        );
    }

    println!("forward links ({}):", forward.len());
    for target in &forward {
        println!("  -> {target}");
    }
    println!("backlinks ({}):", back.len());
    for source in &back {
        println!("  <- {source}");
    }

    if !all_vaults {
        return Ok(());
    }
    let registry = Registry::open()?;
    let Some(my_name) = registry.name_of(vault)? else {
        println!("(current vault is not registered; cross-vault backlinks unavailable)");
        return Ok(());
    };
    let cross = crate::ops::cross_vault_backlinks(&registry, &my_name, title)?;
    println!("cross-vault backlinks ({}):", cross.len());
    for source in cross {
        println!("  <- {source}");
    }
    Ok(())
}

/// Keep parent directories to distinguish duplicate source titles while
/// preserving the extensionless spelling of top-level notes.
fn edge_source_title(key: String) -> String {
    key.strip_suffix(".md").unwrap_or(&key).to_owned()
}

fn cmd_graph(vault: &Path, all_vaults: bool) -> Result<()> {
    if !all_vaults {
        let graph = Graph::open(vault)?;
        for (from, to) in graph.all_edges()? {
            println!("{} -> {to}", edge_source_title(from));
        }
        return Ok(());
    }
    let registry = Registry::open()?;
    let vaults = registry.list()?;
    let names: HashSet<&str> = vaults.iter().map(|(n, _)| n.as_str()).collect();
    for (name, path) in &vaults {
        let edges = {
            let graph = Graph::open(path)?;
            graph.all_edges()?
        };
        for (from, to) in edges {
            // Cross-vault targets are already "vault/title"; qualify the rest.
            let to = match vault::split_cross_vault(&to) {
                Some((prefix, _)) if names.contains(prefix) => to.clone(),
                _ => format!("{name}/{to}"),
            };
            println!("{name}/{} -> {to}", edge_source_title(from));
        }
    }
    Ok(())
}

/// Results are labelled with the note's path, not its bare title: search is
/// exactly where two files called `README` have to be told apart, and the path
/// contains the title anyway.
/// Clone someone else's vault in and wire it up as reference notes.
fn cmd_vault_install(url: &str, into: &str, name: Option<&str>) -> Result<()> {
    let vault = vault_root()?;
    let installed = crate::install::install(&vault, url, into, name)?;
    println!("cloned {url} into {}", installed.relative);

    // Say what the reader is now holding, and under what terms, at the moment they
    // acquire it — not buried in a file they may never open.
    match Scope::load(&installed.absolute) {
        Ok(their_scope) => {
            let manifest = &their_scope.config().vault;
            if let Some(description) = &manifest.description {
                println!("  {description}");
            }
            if let Some(version) = &manifest.version {
                println!("  version {version}");
            }
            match &manifest.license {
                Some(license) => println!("  licence: {license}"),
                None => println!(
                    "  licence: not stated — ask the author what you may do with these notes"
                ),
            }
        }
        Err(error) => println!("  (unreadable vault manifest: {error:#})"),
    }

    // Who published this, at the moment the reader decides to trust it — and
    // pinned, so that a later update signed by somebody else has to be noticed
    // instead of merged.
    match crate::verify::signature_of(&installed.absolute, "HEAD") {
        Ok(signature) => {
            if signature.trust.is_sound() {
                println!(
                    "  {} by {}",
                    signature.trust.describe(),
                    signature.describe_signer()
                );
                if crate::verify::pin_signer(&installed.absolute, &signature)? {
                    println!("  pinned that key — a later update signed by anyone else will stop");
                }
            } else {
                println!(
                    "  {} — you cannot tell this apart from a copy someone else published. \
                     Check the URL came from the author.",
                    signature.trust.describe()
                );
            }
        }
        Err(error) => println!("  (could not read the signature: {error})"),
    }

    if crate::install::add_to_scope_include(&vault, &installed.relative)? {
        println!("added {} to scope.include", installed.relative);
    }
    if crate::install::add_to_gitignore(&vault, &installed.relative)? {
        println!(
            "added /{}/ to .gitignore — these notes are not yours to commit",
            installed.relative
        );
    }

    let scope = Scope::load(&vault)?;
    let report = indexer::reindex_in(&scope, false)?;
    println!("{report}");
    println!(
        "installed as read-only reference notes: search and [[links]] reach them, \
         edits do not."
    );
    Ok(())
}

/// The installed vaults a command should act on, or `None` when there are none
/// at all — a state worth its own message rather than an empty list.
fn chosen_installations(
    vault: &Path,
    name: Option<&str>,
) -> Result<Option<Vec<crate::install::Installation>>> {
    let all = crate::install::installed(&Scope::load(vault)?);
    if all.is_empty() {
        return Ok(None);
    }
    let chosen: Vec<_> = match name {
        Some(wanted) => all.into_iter().filter(|i| i.name == wanted).collect(),
        None => all,
    };
    if chosen.is_empty() {
        bail!("no installed vault called \"{}\" here", name.unwrap_or(""));
    }
    Ok(Some(chosen))
}

/// Pull the latest content for installed vaults.
fn cmd_vault_update(name: Option<&str>) -> Result<()> {
    let vault = vault_root()?;
    let Some(chosen) = chosen_installations(&vault, name)? else {
        println!("no installed vaults here — `samong vault install <git-url>` adds one");
        return Ok(());
    };

    let mut moved = false;
    for installation in &chosen {
        match crate::install::update(installation) {
            Ok(result) if result.changed() => {
                moved = true;
                println!("{}: {} -> {}", result.name, result.before, result.after);
            }
            Ok(result) => println!("{}: already current ({})", result.name, result.after),
            // One vault whose access has lapsed must not stop the others: a
            // subscription ending is expected, not exceptional.
            Err(error) => println!("{}: could not update — {error}", installation.name),
        }
    }
    if moved {
        let report = indexer::reindex_in(&Scope::load(&vault)?, false)?;
        println!("{report}");
    }
    Ok(())
}

/// Report whether installed vaults are still what their publishers published.
///
/// Exits non-zero only when something is *wrong* — a bad signature, a changed
/// signer, a locally modified copy. "Not signed" and "no key to check it with"
/// are reported plainly and pass, because almost every vault in the world is
/// unsigned today and a check that always fails is a check nobody runs.
/// `--require-signature` is there for the reader who has decided otherwise.
fn cmd_vault_verify(name: Option<&str>, require_signature: bool) -> Result<()> {
    let vault = vault_root()?;
    let Some(chosen) = chosen_installations(&vault, name)? else {
        println!("no installed vaults here — nothing to verify");
        return Ok(());
    };

    let mut wrong = 0usize;
    let mut unproven = 0usize;
    for installation in &chosen {
        let report = crate::verify::Report::for_installation(installation)?;
        let signature = &report.signature;
        println!("{}", report.name);
        match signature.trust.is_sound() {
            true => println!(
                "  {} by {}",
                signature.trust.describe(),
                signature.describe_signer()
            ),
            false => println!("  {}", signature.trust.describe()),
        }
        if report.signer_changed() {
            println!(
                "  MISMATCH: installed as signed by {}",
                report.pinned.as_deref().unwrap_or("?")
            );
        } else if let Some(pinned) = &report.pinned {
            println!("  matches the key pinned at install ({pinned})");
        }
        if !report.changes.is_empty() {
            // Named, not counted: "3 files differ" leaves the reader to go
            // hunting, and one of those files may be a note they never noticed
            // appearing in their own search results.
            println!(
                "  {} local change(s) — this copy no longer matches what was published:",
                report.changes.len()
            );
            for change in report.changes.iter().take(10) {
                println!("    {change}");
            }
            if report.changes.len() > 10 {
                println!("    … and {} more", report.changes.len() - 10);
            }
            // The real path, not the vault's name: this is a command someone is
            // about to paste. And `restore` alone would leave the `??` lines
            // untouched — a planted file is not a modified file, and saying
            // "restore it" would have left the actual problem on disk.
            let where_it_is = display_path(
                installation
                    .path
                    .strip_prefix(&vault)
                    .unwrap_or(&installation.path),
            );
            println!("  look:    git -C {where_it_is} status");
            println!("  discard: git -C {where_it_is} restore .");
            println!("           git -C {where_it_is} clean -fd   (deletes untracked files)");
        }
        if report.is_wrong() {
            wrong += 1;
        } else if !report.is_proven() {
            unproven += 1;
            println!("  unproven — ask the publisher to sign their commits");
        }
    }

    if wrong > 0 {
        bail!("{wrong} of {} installed vault(s) failed", chosen.len());
    }
    if require_signature && unproven > 0 {
        bail!("{unproven} installed vault(s) could not be proven (--require-signature)");
    }
    Ok(())
}

/// Copy the publishable part of a vault into a fresh directory.
///
/// A whitelist, never a copy-then-delete: the failure being prevented is shipping
/// something you did not know was there, and a blacklist only ever excludes the
/// leaks somebody already thought of. Only in-scope `.md` files and `samong.toml`
/// are written out.
///
/// Specifically **not** copied:
/// - `.brain/` — the index stores a full copy of every note's body, and the titles
///   of deleted notes survive in `graph.redb` until their pages are reused. A
///   seller who tidied up before publishing would ship the tidying too.
/// - reference notes from `scope.include`, unless asked — they are somebody else's
///   documentation and their licences frequently forbid redistribution.
///
/// Known limitation, stated rather than hidden: attachments a note links to
/// (images, PDFs) are not `.md` and are not copied. A vault that depends on them
/// needs them carried over by hand until this understands them.
fn cmd_pack(vault: &Path, dest: &Path, include_reference: bool) -> Result<()> {
    let scope = Scope::load(vault)?;

    // Publishing without saying what people may do with the notes is the mistake
    // that is hardest to walk back, so it stops here rather than in a review.
    if scope.config().vault.license.is_none() {
        bail!(
            "this vault has no [vault] license in {}, and packing is for publishing.\n\
             Say what people may do with these notes — for example:\n\
             \n    [vault]\n    license = \"CC-BY-4.0\"\n\
             \nUse \"All rights reserved\" if that is what you mean.",
            crate::storage::config_name(vault)?
        );
    }

    if dest.exists()
        && fs::read_dir(dest)
            .map(|mut d| d.next().is_some())
            .unwrap_or(false)
    {
        bail!(
            "{} already has files in it — pack writes a fresh copy and will not \
             merge into an existing directory",
            display_path(dest)
        );
    }
    let canonical_dest = dest.canonicalize().ok();
    if canonical_dest.as_deref() == Some(scope.root()) {
        bail!("destination is the vault itself");
    }

    let notes = vault::list_notes_in(&scope)?;
    let mut copied = 0usize;
    let mut skipped_reference = 0usize;
    for note in &notes {
        if note.reference && !include_reference {
            skipped_reference += 1;
            continue;
        }
        let target = dest.join(&note.key);
        if let Some(parent) = target.parent() {
            fs::create_dir_all(parent).with_context(|| format!("creating {}", parent.display()))?;
        }
        fs::copy(&note.path, &target).with_context(|| format!("copying {}", note.key))?;
        copied += 1;
    }

    let manifest = crate::storage::config_name(scope.root())?;
    let config = scope.root().join(manifest);
    if config.exists() {
        let target = dest.join(manifest);
        fs::create_dir_all(target.parent().unwrap())?;
        fs::copy(&config, target).context("copying the vault manifest")?;
        if scope.memory().is_some() {
            // A published copy may be indexed before its first git commit.
            // Generate the standard rules without copying local customizations.
            crate::storage::write_storage_ignore(&dest.join(".samong"))?;
        }
    }

    println!(
        "packed {copied} note(s) into {} — no index or backups",
        display_path(dest)
    );
    if skipped_reference > 0 {
        println!(
            "left out {skipped_reference} reference note(s) from scope.include: they belong to \
             whoever published them. `--include-reference` overrides this, but check their \
             licence first."
        );
    }
    if include_reference && notes.iter().any(|n| n.reference) {
        println!(
            "warning: reference notes are included. You are redistributing someone else's \
             documentation — make sure its licence allows that."
        );
    }
    print_publishing_advice(dest);
    Ok(())
}

/// How to publish a packed vault so readers can prove it came from you.
///
/// Sign *commits*, not release tags. `samong vault update` follows a branch, so
/// a reader takes new commits between tags; a tag signature says nothing about
/// the commit they just pulled. Turning on `commit.gpgsign` for this repository
/// makes every update attributable and needs no further thought afterwards.
fn print_publishing_advice(dest: &Path) {
    println!(
        "\nto publish it so readers can check it is yours:\n\
         \n    cd {}\n    \
         git init && git config commit.gpgsign true\n    \
         git add -A && git commit -m \"first release\"\n    \
         git remote add origin <url> && git push -u origin main\n\
         \nreaders then get your key pinned on `samong vault install`, and \
         `samong vault verify` checks every update against it. Sign commits rather \
         than tags: updates follow the branch, not your tags.",
        display_path(dest)
    );
}

/// What the vault says about itself.
///
/// These fields sat in `samong.toml` unread since Phase 10 — declared for a
/// future where vaults are handed between people, then never surfaced. A vault
/// that travels needs to say what it holds, which version of the content this is,
/// who may use it, and where a newer copy comes from; a vault that never leaves
/// your machine loses nothing by leaving them blank.
fn print_manifest(scope: &Scope) {
    let vault = &scope.config().vault;
    if let Some(description) = &vault.description {
        println!("about: {description}");
    }
    if let Some(version) = &vault.version {
        println!("content version: {version}");
    }
    match &vault.license {
        Some(license) => println!("content licence: {license}"),
        // Only worth nagging about for a vault that is clearly meant to travel:
        // one that already declares where it came from.
        None if vault.source.is_some() => println!(
            "content licence: not set — say what people may do with these notes \
             before sharing the vault"
        ),
        None => {}
    }
    if let Some(source) = &vault.source {
        println!("source: {source}");
    }
}

/// Build or refresh the vault's embeddings.
///
/// In a build without the `semantic` feature this is still a real command that
/// explains itself, rather than an unknown subcommand: someone reading the docs
/// or an old script should be told *why* it is unavailable and how to get it, not
/// left guessing whether they typed it wrong.
#[cfg(feature = "semantic")]
fn cmd_embed(vault: &std::path::Path, reference: bool) -> Result<()> {
    let scope = Scope::load(vault)?;
    // Vectors are keyed on the hashes the text index recorded, so the text index
    // has to be current first.
    indexer::reindex_in(&scope, false)?;
    println!("embedding with {} …", crate::semantic::MODEL_NAME);
    let report = crate::semantic::embed_vault(&scope, reference, true)?;
    println!(
        "embedded {} note(s), {} already current, {} removed ({} in scope)",
        report.embedded, report.unchanged, report.removed, report.total
    );
    // Say what was declined and how to get it, rather than leaving someone to
    // wonder why semantic search never surfaces the documentation they installed.
    if report.skipped_reference > 0 {
        println!(
            "skipped {} read-only reference note(s) — they stay searchable by words; \
             `samong embed --reference` embeds them too (slow)",
            report.skipped_reference
        );
    }
    if report.embedded == 0 && report.unchanged == 0 {
        println!("nothing to embed — run `samong reindex` first if this vault has notes");
    }
    Ok(())
}

#[cfg(not(feature = "semantic"))]
fn cmd_embed(_vault: &std::path::Path, _reference: bool) -> Result<()> {
    anyhow::bail!(
        "this build has no semantic search: it is an opt-in feature because it pulls in \
         ONNX Runtime and downloads an embedding model on first use.\n\
         Build it with: cargo install --path . --features semantic"
    )
}

/// Attribution goes on its own line rather than at the end of the result.
///
/// A snippet runs to about 150 characters and wraps; anything appended to it
/// lands wherever the terminal happens to break, which for the one piece of
/// information a reader must not miss is not good enough.
fn print_hits(hits: Vec<crate::search::SearchHit>, prefix: Option<&str>) -> bool {
    let found = !hits.is_empty();
    for hit in hits {
        print_hit(&hit, prefix);
    }
    found
}

fn print_hit(hit: &crate::search::SearchHit, prefix: Option<&str>) {
    match prefix {
        Some(name) => println!("{name}/{}: {}", hit.key, hit.snippet),
        None => println!("{}: {}", hit.key, hit.snippet),
    }
    let warning = hit.warning();
    if !warning.is_empty() {
        println!("  ↳ {}", warning.trim_end());
    }
    if let Some(source) = &hit.source {
        println!("  ↳ from {}", source.label());
    }
}

/// The hits, each followed by what it was ranked on, then one line about the
/// semantic side as a whole.
///
/// The per-hit line answers "why is this here"; the closing line answers the
/// question the per-hit lines cannot — whether meaning took part at all, and
/// where the floor cut. Without it, a lexical-only ranking and a fused one look
/// the same, and so does a floor that dropped nothing and a floor that dropped
/// everything.
fn print_explained(
    explained: &crate::ops::Explained,
    prefix: Option<&str>,
    options: &crate::search::SearchOptions,
) -> bool {
    use crate::ops::Meaning;
    let pool = explained.candidates.len();
    for (hit, trace) in &explained.hits {
        print_hit(hit, prefix);
        let words = match trace.lexical_rank {
            Some(rank) => format!("words #{rank}"),
            None => "words —".to_string(),
        };
        let meaning = match (explained.meaning, trace.semantic_rank, trace.cosine) {
            (Meaning::Used, Some(rank), Some(cosine)) => {
                format!(" · meaning #{rank}, cosine {cosine:.3}")
            }
            (Meaning::Used, None, Some(cosine)) => {
                format!(" · meaning —, cosine {cosine:.3} below the floor")
            }
            (Meaning::Used, _, None) if pool > 0 => {
                format!(" · meaning — (not among the {pool} closest)")
            }
            _ => String::new(),
        };
        println!("  {words}{meaning}");
    }
    match explained.meaning {
        Meaning::NotCompiled => println!(
            "meaning: not in this build — ranked by words and links only \
             (build with `--features semantic`)"
        ),
        Meaning::NotEmbedded => println!(
            "meaning: this vault has no embeddings — ranked by words and links only \
             (`samong embed` adds them)"
        ),
        Meaning::Used if pool == 0 => {
            println!("meaning: no candidates came back — ranked by words and links only")
        }
        Meaning::Used => {
            let closest = explained.candidates[0].1;
            let furthest = explained.candidates[pool - 1].1;
            let cut = match options.semantic_floor {
                None => "no floor".to_string(),
                Some(floor) => {
                    let kept = explained
                        .candidates
                        .iter()
                        .filter(|(_, score)| *score >= floor)
                        .count();
                    format!("floor {floor:.2} kept {kept}, dropped {}", pool - kept)
                }
            };
            println!(
                "meaning: {pool} candidate(s), cosine {closest:.3} closest to {furthest:.3}; {cut}"
            );
        }
    }
    !explained.hits.is_empty()
}

/// The cosine ranges a similarity floor is chosen from, question by question.
///
/// A sweep shows what each floor *did*. This shows where the numbers sit that
/// made it so: every right answer's cosine and every unanswerable question's
/// closest candidate, with the gap between the two ranges if there is one. It
/// exists because the first floor ever swept on a real vault was swept in a
/// range below every score the model produces, and nothing printed a score.
fn print_cosine_spread(report: &crate::eval::Report) {
    use crate::ops::Meaning;
    println!();
    match report.meaning {
        Meaning::NotCompiled => {
            println!(
                "--explain: this build has no semantic search, so there are no cosines to show."
            );
            return;
        }
        Meaning::NotEmbedded => {
            println!(
                "--explain: this vault has no embeddings, so there are no cosines to show — \
                 `samong embed` first."
            );
            return;
        }
        Meaning::Used => {}
    }
    let pool = report.at * 3;
    println!("cosine before any floor — answer: the right note · closest: the best candidate");
    println!("{:>8} {:>8}   question", "answer", "closest");
    for outcome in &report.outcomes {
        let answer = match outcome.answer_cosine {
            Some(score) => format!("{score:.3}"),
            None => "—".to_string(),
        };
        let closest = match outcome.best_cosine {
            Some(score) => format!("{score:.3}"),
            None => "—".to_string(),
        };
        let note = match (outcome.answerable(), outcome.answer_cosine) {
            (false, _) => "  (no answer in the vault)".to_string(),
            (true, None) => format!("  (right note not among the {pool} closest)"),
            (true, Some(_)) => String::new(),
        };
        println!("{answer:>8} {closest:>8}   \"{}\"{note}", outcome.ask);
    }

    let spread = crate::eval::CosineSpread::of(report);
    let range = |values: &[f32]| -> Option<(f32, f32)> {
        let low = values.iter().copied().reduce(f32::min)?;
        let high = values.iter().copied().reduce(f32::max)?;
        Some((low, high))
    };
    println!();
    let answerable = report.answerable();
    match range(&spread.answers) {
        Some((low, high)) => println!(
            "right answers           {low:.3} – {high:.3}   ({} of {answerable} found by meaning)",
            spread.answers.len()
        ),
        None if answerable > 0 => {
            println!("right answers           none were among the semantic candidates")
        }
        None => {}
    }
    match range(&spread.unanswerable) {
        Some((low, high)) => println!(
            "no answer, closest      {low:.3} – {high:.3}   ({} question(s))",
            spread.unanswerable.len()
        ),
        None => println!(
            "no answer, closest      —   (the set has no unanswerable questions to measure)"
        ),
    }
    match spread.gap() {
        Some((noise, answer)) => println!(
            "\non this set, a floor above {noise:.3} and no higher than {answer:.3} keeps every \
             right answer meaning found and drops the closest candidate of every question the \
             vault cannot answer. Words can still answer those questions; the floor only \
             touches the semantic side."
        ),
        None => {
            if let (Some((answer_low, _)), Some((_, noise_high))) =
                (range(&spread.answers), range(&spread.unanswerable))
            {
                println!(
                    "\nthe ranges overlap between {answer_low:.3} and {noise_high:.3}: no floor on \
                     this set keeps every right answer and drops every unanswerable question's \
                     closest match, so any value in that band is a trade — the sweep's rows \
                     show which way it goes."
                );
            }
        }
    }
}

fn cmd_search(
    vault: &Path,
    query: &str,
    vault_name: Option<&str>,
    all_vaults: bool,
    limit: usize,
    semantic_floor: Option<f32>,
    explain: bool,
) -> Result<()> {
    let options =
        crate::search::SearchOptions::with_limit(limit).with_semantic_floor(semantic_floor);
    let search = |path: &Path, prefix: Option<&str>| -> Result<bool> {
        if explain {
            let explained = crate::ops::search_vault_explained(path, query, &options)?;
            Ok(print_explained(&explained, prefix, &options))
        } else {
            Ok(print_hits(
                crate::ops::search_vault(path, query, &options)?,
                prefix,
            ))
        }
    };
    let mut found = false;
    if all_vaults {
        let registry = Registry::open()?;
        for (name, path) in registry.list()? {
            indexer::reindex(&path, false)?;
            found |= search(&path, Some(&name))?;
        }
    } else if let Some(name) = vault_name {
        let registry = Registry::open()?;
        let path = registry
            .get(name)?
            .with_context(|| format!("vault \"{name}\" is not registered"))?;
        indexer::reindex(&path, false)?;
        found = search(&path, None)?;
    } else {
        indexer::reindex(vault, false)?;
        found = search(vault, None)?;
    }
    if !found {
        println!("no results");
    }
    Ok(())
}

/// Print what the scope rules let in and kept out.
///
/// Registering a vault is the moment a wrong scope gets baked in, so the
/// numbers are shown then and there rather than waiting for someone to wonder
/// why search returns a dependency's README. This never asks a question:
/// pointing `vault add` at a repo root is a perfectly good thing to do, and the
/// default rules already handle it.
fn print_scope_summary(scope: &Scope) -> Result<()> {
    let audit = scope.audit()?;
    let about = if audit.truncated { "at least " } else { "" };

    let own = audit.included - audit.reference;
    if audit.reference > 0 {
        println!(
            "{own} project note(s) + {} reference note(s) from scope.include \
             (read-only, machine-local)",
            audit.reference
        );
    } else {
        println!("{} note(s) in scope", audit.included);
    }

    if audit.skipped > 0 {
        let breakdown = audit
            .skipped_by_dir
            .iter()
            .take(3)
            .map(|(dir, count)| format!("{dir} {count}"))
            .collect::<Vec<_>>()
            .join(", ");
        println!(
            "skipped {about}{} .md file(s) not tracked as notes ({breakdown})",
            audit.skipped
        );
        // Naming the cause matters: someone who assumes "gitignored" reaches for
        // .samongignore, which cannot reopen a pruned dependency directory.
        if audit.skipped_dependency > 0 {
            println!(
                "  of those, {} are inside dependency directories — add the ones you want \
                 to learn from to scope.include in {}",
                audit.skipped_dependency,
                crate::storage::config_name(scope.root())?
            );
        }
    }
    if audit.included == 0 {
        println!(
            "warning: no notes found — check scope.notes_dir in {}, or whether .gitignore excludes them",
            crate::storage::config_name(scope.root())?
        );
    }
    Ok(())
}

/// Score search against a question set and print the numbers plus the misses.
///
/// The misses are printed, not just counted, because a score with nothing behind
/// it cannot be acted on: "hit@5 is 71%" says to try something, and "these
/// eleven questions missed, and here is what came back instead" says what.
/// One row per floor, so the columns can be read down rather than across runs.
///
/// Prints the three numbers that move against each other: how often the answer
/// is first, how often it is anywhere in the k asked for, and how often a
/// question the vault cannot answer got an answer anyway. A floor that lifts the
/// first two while lifting the third has made search more confidently wrong,
/// which is worse than leaving it alone — the row for no floor is at the top to
/// be compared against, not as a formality.
fn print_sweep(rows: &[(Option<f32>, crate::eval::Report)]) -> Result<()> {
    let Some((_, first)) = rows.first() else {
        return Ok(());
    };
    let answerable = first.answerable();
    let unanswerable = first.unanswerable();
    println!(
        "{} questions — {answerable} the vault should answer, {unanswerable} it should not",
        first.outcomes.len()
    );
    println!(
        "{:<10} {:>8} {:>10} {:>8} {:>16}",
        "floor",
        "hit@1",
        format!("hit@{}", first.at),
        "MRR",
        "answered anyway"
    );
    for (floor, report) in rows {
        let label = match floor {
            Some(f) => format!("{f:.2}"),
            None => "none".to_string(),
        };
        println!(
            "{label:<10} {:>8} {:>10} {:>8.3} {:>16}",
            format!("{}/{}", report.hits_at(1), answerable.max(1)),
            format!("{}/{}", report.hits_at(report.at), answerable.max(1)),
            report.mrr(),
            format!("{}/{}", report.noise(), unanswerable.max(1)),
        );
    }
    // Identical rows are the expected result here, and saying so is the point:
    // without the feature there is no semantic candidate list, so the floor has
    // nothing to filter and the table is the lexical ranking five times. A reader
    // who is not told that reads it as "the floor does nothing".
    if !cfg!(feature = "semantic") {
        println!(
            "\nthis build has no semantic search compiled in, so every row is the same \
             lexical ranking and the floor had nothing to filter. Build with \
             `--features semantic` and run `samong embed` first for these rows to differ."
        );
    }
    if unanswerable == 0 {
        println!(
            "\nno unanswerable questions in this set — the column that catches a floor \
             making search confidently wrong is empty, so these rows cannot tell you that. \
             docs/EVAL.md says why a set needs them."
        );
    }
    Ok(())
}

fn cmd_eval(
    vault: &Path,
    questions: &Path,
    at: usize,
    vault_name: Option<&str>,
    semantic_floor: Option<f32>,
    floors: &[f32],
    explain: bool,
) -> Result<()> {
    let root = match vault_name {
        Some(name) => Registry::open()?
            .get(name)?
            .with_context(|| format!("vault \"{name}\" is not registered"))?,
        None => vault.to_path_buf(),
    };
    // Score what is on disk now: a stale index would report a search failure for
    // a note that was only ever missing from the index.
    indexer::reindex(&root, false)?;

    let set = crate::eval::QuestionSet::load(questions)?;
    if !floors.is_empty() {
        let rows = crate::eval::sweep(&root, &set, at, floors)?;
        print_sweep(&rows)?;
        // Cosines are taken before the floor, so the `none` row's are the same
        // as every other row's; printing them once is printing them all.
        if explain {
            if let Some((_, report)) = rows.first() {
                print_cosine_spread(report);
            }
        }
        return Ok(());
    }
    let report = crate::eval::run(&root, &set, at, semantic_floor)?;

    let answerable = report.answerable();
    println!(
        "{} questions — {answerable} the vault should answer, {} it should not",
        report.outcomes.len(),
        report.unanswerable()
    );
    if answerable > 0 {
        // hit@1 alongside hit@k, because "the answer is somewhere in five" and
        // "the answer is the first thing you see" are different promises. Deduped
        // so `--at 1` prints one line rather than the same line twice.
        let mut cutoffs = vec![1, report.at];
        cutoffs.dedup();
        for k in cutoffs {
            let hits = report.hits_at(k);
            println!(
                "hit@{k:<3}      {hits}/{answerable}  ({:.0}%)",
                percentage(hits, answerable)
            );
        }
        println!("MRR          {:.3}", report.mrr());
    }
    if report.unanswerable() > 0 {
        let noise = report.noise();
        println!(
            "answered anyway  {noise}/{}  ({:.0}%) — questions with no answer in the vault \
             that still returned something",
            report.unanswerable(),
            percentage(noise, report.unanswerable())
        );
    }

    let misses: Vec<&crate::eval::Outcome> = report
        .outcomes
        .iter()
        .filter(|outcome| match outcome.answerable() {
            true => outcome.rank_of_first_answer().is_none(),
            false => !outcome.returned.is_empty(),
        })
        .collect();
    if !misses.is_empty() {
        println!("\n{} to look at:", misses.len());
    }
    for outcome in misses {
        // Quoted with `{}`, not `{:?}`. Rust's Debug for a string escapes every
        // grapheme-extended char, and Thai vowels and tone marks are exactly
        // that — a question came out as "ปร\u{e31}บเป\u{e47}น", which is the one
        // line a reader has to recognise to act on the miss.
        println!("  \"{}\"", outcome.ask);
        if outcome.answerable() {
            println!("    wanted: {}", outcome.expected.join(", "));
        } else {
            println!("    wanted: nothing — the vault has no answer");
        }
        match outcome.returned.first() {
            Some(_) => println!("    got:    {}", outcome.returned.join(", ")),
            None => println!("    got:    nothing"),
        }
    }
    if explain {
        print_cosine_spread(&report);
    }
    Ok(())
}

/// Percent, with an empty denominator reading as zero rather than NaN.
fn percentage(part: usize, whole: usize) -> f32 {
    match whole {
        0 => 0.0,
        whole => part as f32 * 100.0 / whole as f32,
    }
}

fn cmd_doctor(vault: &Path) -> Result<()> {
    let scope = Scope::load(vault)?;
    println!("vault: {}", display_path(scope.root()));
    if let Some(name) = &scope.config().vault.name {
        println!(
            "name (from {}): {name}",
            crate::storage::config_name(vault)?
        );
    }
    print_manifest(&scope);
    for item in crate::guidance::missing_paths(&scope)? {
        println!("missing source path: {} -> {}", item.note, item.path);
    }
    if scope.notes_root() != scope.root() {
        println!("notes dir: {}", display_path(scope.notes_root()));
    }
    println!(
        "gitignore: {}",
        if scope.config().scope.follow_gitignore {
            "respected"
        } else {
            "disabled in config"
        }
    );
    for root in scope.include_roots() {
        // A declared-but-absent root is the normal state on a machine that has
        // not installed dependencies, and on any server that only has the git
        // history — so say so rather than failing.
        println!(
            "include: {} — {}",
            root.declared,
            if root.present {
                "present"
            } else {
                "NOT on this machine (reference notes unavailable)"
            }
        );
    }
    print_scope_summary(&scope)?;

    let report = indexer::reindex_in(&scope, false)?;
    println!("{report}");

    // A title shared by several files is legal, but every [[link]] and
    // title-addressed API call to it is ambiguous, so name them explicitly.
    let duplicates = {
        let graph = Graph::open(vault)?;
        graph.duplicate_titles()?
    };
    // Vendored documentation collides with itself constantly and there is
    // nothing to do about it — Next's docs alone mirror ~100 page names across
    // its two routers. Those are noise. A collision that touches one of *your*
    // notes is the one that can send a [[link]] somewhere you did not mean.
    let (own, reference_only): (Vec<_>, Vec<_>) = duplicates
        .into_iter()
        .partition(|(_, keys)| keys.iter().any(|key| !scope.is_reference(key)));

    if own.is_empty() {
        println!("no ambiguous titles among project notes");
    } else {
        println!("{} ambiguous title(s) involving project notes:", own.len());
        for (title, keys) in &own {
            println!("  {title} -> {}", summarize_keys(keys));
        }
        println!("  (each file is indexed separately; [[links]] to these titles are ambiguous)");
    }
    if !reference_only.is_empty() {
        println!(
            "{} more title(s) collide only among reference notes — normal for vendored docs, \
             nothing to fix",
            reference_only.len()
        );
    }
    report_embeddings(&scope)?;
    Ok(())
}

/// Say how much of the vault is embedded.
///
/// Without this, "semantic search did not help" and "nothing was ever embedded"
/// look identical from the outside — the same class of mystery as a vault that
/// indexed four notes when you expected ninety.
#[cfg(feature = "semantic")]
fn report_embeddings(scope: &Scope) -> Result<()> {
    let vault = scope.root();
    if !crate::vectors::exists(vault) {
        println!("embeddings: none — run `samong embed` for meaning-based search");
        return Ok(());
    }
    let store = crate::vectors::Store::open(vault)?;
    let stored = store.stored_hashes()?;
    let model = store
        .meta()?
        .map(|(name, dim)| format!("{name} ({dim}d)"))
        .unwrap_or_else(|| "unknown model".to_string());
    println!("embeddings: {} note(s) with {model}", stored.len());

    // Counted against *project* notes only. Reference notes are excluded from
    // `samong embed` by default, so counting them as missing would report a
    // permanent shortfall on every healthy vault — the kind of warning people
    // learn to ignore, which then hides the real one.
    let notes = vault::list_notes_in(scope)?;
    let missing_own = notes
        .iter()
        .filter(|note| !note.reference && !stored.contains_key(&note.key))
        .count();
    if missing_own > 0 {
        println!("  {missing_own} project note(s) have no vector — run `samong embed` to catch up");
    }
    let missing_reference = notes
        .iter()
        .filter(|note| note.reference && !stored.contains_key(&note.key))
        .count();
    if missing_reference > 0 {
        println!(
            "  {missing_reference} reference note(s) are not embedded (by default); \
             they are still searchable by words"
        );
    }
    Ok(())
}

#[cfg(not(feature = "semantic"))]
fn report_embeddings(_scope: &Scope) -> Result<()> {
    Ok(())
}

/// Keys for one ambiguous title, kept to a readable length: a single vendored
/// title can name dozens of files, and printing all of them buries the report.
fn summarize_keys(keys: &[String]) -> String {
    const SHOWN: usize = 4;
    if keys.len() <= SHOWN {
        return keys.join(", ");
    }
    format!(
        "{}, ... (+{} more)",
        keys[..SHOWN].join(", "),
        keys.len() - SHOWN
    )
}

fn cmd_vault(action: VaultAction) -> Result<()> {
    let registry = Registry::open()?;
    match action {
        VaultAction::Add { name, path } => {
            let canonical = registry.add(&name, &path)?;
            let scope = Scope::load(&canonical)?;
            // Index it right away so cross-vault lookups work immediately.
            let report = indexer::reindex_in(&scope, false)?;
            println!("registered \"{name}\" at {}", display_path(&canonical));
            print_scope_summary(&scope)?;
            println!("{report}");
        }
        VaultAction::Install { url, into, name } => {
            cmd_vault_install(&url, &into, name.as_deref())?
        }
        VaultAction::Update { name } => cmd_vault_update(name.as_deref())?,
        VaultAction::Verify {
            name,
            require_signature,
        } => cmd_vault_verify(name.as_deref(), require_signature)?,
        VaultAction::List => {
            let vaults = registry.list()?;
            if vaults.is_empty() {
                println!("no vaults registered");
            }
            for (name, path) in vaults {
                println!("{name}\t{}", display_path(&path));
            }
        }
        VaultAction::Remove { name } => {
            if registry.remove(&name)? {
                println!("removed \"{name}\" from the registry");
            } else {
                bail!("vault \"{name}\" is not registered");
            }
        }
    }
    Ok(())
}

pub fn run() -> Result<()> {
    let cli = Cli::parse();
    let vault = vault_root()?;

    match cli.command {
        Command::Migrate { dry_run } => crate::storage::migrate(&vault, dry_run)?,
        Command::New { title } => {
            vault::create_note(&vault, &title)?;
            indexer::reindex(&vault, false)?;
            println!("created \"{title}\"");
        }
        Command::Edit { title } => cmd_edit(&vault, &title)?,
        Command::Delete { title } => cmd_delete(&vault, &title)?,
        Command::Rename { old, new } => cmd_rename(&vault, &old, &new)?,
        Command::Reindex { full } => {
            let report = indexer::reindex(&vault, full)?;
            println!("{report}");
            println!("reindex complete");
        }
        Command::Embed { reference } => cmd_embed(&vault, reference)?,
        Command::Pack {
            dest,
            include_reference,
        } => cmd_pack(&vault, &dest, include_reference)?,
        Command::Links { title, all_vaults } => cmd_links(&vault, &title, all_vaults)?,
        Command::Orphans => cmd_orphans(&vault)?,
        Command::Broken => cmd_broken(&vault)?,
        Command::Search {
            query,
            vault: vault_name,
            all_vaults,
            limit,
            semantic_floor,
            explain,
        } => cmd_search(
            &vault,
            &query,
            vault_name.as_deref(),
            all_vaults,
            limit,
            semantic_floor,
            explain,
        )?,
        Command::Graph { all_vaults } => cmd_graph(&vault, all_vaults)?,
        // The key, not the title. A title is a display name and is not unique:
        // a vault with `README.md` and `docs/README.md` printed `README` twice,
        // and nothing in the output said which line was which file. Worse, the
        // one place that consumes this list — the `answers` of an eval question
        // set — matches on keys, so every title copied out of here was rejected
        // as naming no note, by an error that named this command as the place to
        // get them. Keys are what `samong search` prints and what the MCP server
        // returns, so this is now the same identifier everywhere.
        Command::List => {
            let mut notes = vault::list_notes(&vault)?;
            notes.sort_by(|a, b| a.key.cmp(&b.key));
            for note in notes {
                println!("{}", note.key);
            }
        }
        Command::Watch => watch::run(&vault)?,
        Command::Doctor => cmd_doctor(&vault)?,
        Command::Eval {
            questions,
            at,
            vault: vault_name,
            semantic_floor,
            floors,
            explain,
        } => cmd_eval(
            &vault,
            &questions,
            at,
            vault_name.as_deref(),
            semantic_floor,
            &floors,
            explain,
        )?,
        Command::Vault { action } => cmd_vault(action)?,
        Command::Update { check } => crate::update::run(check)?,
    }

    Ok(())
}
