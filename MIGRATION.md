# Samong 0.8.0 migration and rollback

Upgrading the programs and moving a vault are separate operations. Existing
vaults with `.brain/`, `samong.toml` or `samong-knowledge/` can keep using that
layout. The first reindex with 0.8.0 rebuilds older search indexes even if
you choose to keep the layout. A new vault uses `.samong/`.

## 1. Make a recoverable copy

1. Save outstanding edits. Stop the desktop app, server, watchers, MCP
   clients and any other writers on every machine sharing the folder.
   Pause folder synchronization. Record the vault root, registered name,
   client commands, program paths and custom configuration directory.
2. Copy the **entire vault** to a new directory outside the vault, preferably
   on another device. Include hidden and ignored files, attachments, local
   edits, Git history, the old index and configuration. Preserve links without
   following them into the live vault. Keep the old binaries available.
   If present, back up the machine's separate registry and configuration
   directory (`SAMONG_CONFIG_DIR` or `~/.config/samong`) while clients are stopped.
3. Check the relative file list, sizes and SHA-256 of every file against the
   backup. Check empty folders and link targets separately. Restore into an
   **empty** directory and verify again before running programs there.
   Make sure no junction, symlink or linked Git worktree points back into
   the original. Keep the verified backup untouched. Allow space for the
   restored copy, a second copy of the knowledge files and rebuilt indexes.

Git history and `samong pack` alone omit local data. A copy on the same
drive cannot protect against loss of that drive.

## 2. Rehearse on the restored copy

Use the 0.8.0 CLI from a separate installation. Check the executable path
with `Get-Command samong -All` on Windows or `type -a samong` in Bash.
Check `samong --version` and `samong-server --version`. Use full paths if
multiple installations exist. The 0.7.0 updater skips the desktop launcher.
Replace the complete distribution, including the macOS app bundle or the
Windows launcher as applicable. Update MCP client paths as well.

For this rehearsal only, use a fresh shell with an isolated registry. In
PowerShell set `$env:SAMONG_CONFIG_DIR = Join-Path $env:TEMP ([guid]::NewGuid().ToString())`.
In Bash run `export SAMONG_CONFIG_DIR="$(mktemp -d)"` and verify that
the variable names a new directory outside the vault. Do not point a
rehearsal client at a live registry or register the live vault there.

Change into the **root of the restored copy**. Commands act on the current
directory. Save output and checksums outside the vault.

```sh
samong migrate --dry-run
```

Check the source directory and count against the files you expect. A
preview reads the source without writing. It cannot predict write failures
or prove a restore works. Stop on unexpected counts, excluded or read-only
knowledge, conflicting layouts, redirected paths or unreadable files.
Resolve the cause on a disposable copy and repeat the preview.

Record a baseline on the copy. These checks can rebuild the index.

```sh
samong list
samong doctor
samong broken
samong graph
```

Record searches for known terms and links to representative notes in your
own vault. For MCP tests register **only the copy** with
`samong vault add rehearsal .` in the isolated registry.

## 3. Move and verify

Run the following on the rehearsal copy first.

```sh
samong migrate
samong reindex --full
samong list
samong doctor
samong broken
samong graph
```

| Before | After |
| --- | --- |
| `samong.toml`, if present | `.samong/config.toml` with the same bytes, or an empty config when absent |
| `<notes_dir>/samong-knowledge/` | `.samong/memory/knowledge/` including attachments |
| `.brain/` | Rebuilt index under `.samong/index/` |
| Other ordinary notes | Original locations |
| Old knowledge, config and index when present | Local originals under `.samong/backup/` |

The default `notes_dir` is the vault root. Match files by relative path
after accounting for the moved prefix. Compare SHA-256 for notes, attachments
and any original config. Rebuilt index files can differ. Check that every
expected note is searchable, links and backlinks agree, and no new broken
links or missing sources appear. Check existing title ambiguities separately.
Try reading and editing a disposable note through the clients you use on
the rehearsal copy. Verify that reference notes still reject edits.

Update explicit Markdown links, scripts and agent paths to moved files.
For MCP, check `survey_project` and its `knowledge_directory`. If you use
semantic search, run `samong embed` with a semantic build to refresh moved
keys. The standard binaries do not include that feature.

Only after accepting the rehearsal, close its clients and shell. For an
actual cutover, stop writers again, take a fresh verified backup, check
the live root and normal registry, and repeat the preview and verification
there. Keep both backups. Review `.samong/config.toml`, `.samong/memory/`
and `.samong/.gitignore` before committing. Keep indexes, caches, backups
and migration markers private. Coordinate the switch with other checkouts.

## 4. Recover after interruption or roll back

- **Interrupted move.** Stop writers. Preserve both layouts, including
  `.samong/migrating` and `.samong/backup/`. Read the error and resolve
  transient locks. Retry `samong migrate --dry-run` and then `samong migrate`
  in the same root only after checking the copies. If files differ, keep
  both versions and reconcile them separately. Do not remove the marker
  or overwrite either copy to force completion.
- **Rollback.** Stop all clients. Preserve the current folder separately,
  including edits made after migration. Restore the full external backup
  into another empty directory. Verify its file list, hashes and link
  targets before opening it. Use the previous matching program set and
  an isolated registry to check the old layout, notes, links and searches.
  Reapply later edits deliberately. Once verified, switch client paths
  and vault registrations to the recovered folder, then restart one
  writer at a time. Keep the failed copy until all edits are accounted for.

There is no automatic downgrade command. Removing `.samong/` would also
remove the active knowledge and the local copies saved by migration.
