//! Local REST + WebSocket API over the vault registry (Phase 4).
//!
//! Binds to 127.0.0.1 only — local-first, no auth. All redb/tantivy access is
//! serialized behind one mutex because redb allows a single open handle per
//! database file per process; a coarse lock is plenty for a single-user
//! local server.

use std::collections::HashSet;
use std::fs;
use std::net::{Ipv4Addr, SocketAddr};
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use anyhow::{Context, Result};
use axum::extract::ws::{Message, WebSocket, WebSocketUpgrade};
use axum::extract::{Path as UrlPath, Query, State};
use axum::http::{header, StatusCode, Uri};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use notify::{RecursiveMode, Watcher};
use rust_embed::RustEmbed;
use serde::{Deserialize, Serialize};
use tokio::sync::{broadcast, Notify};

/// The built web UI, baked into the binary so `cargo install` and the release
/// archives both ship a working UI with nothing to place alongside the exe.
/// Populated by `web/dist` at compile time (`cd web && npm run build` first);
/// an unbuilt tree yields an empty set and the server falls back to API-only.
#[derive(RustEmbed)]
#[folder = "web/dist"]
struct WebAssets;

/// Is a built web UI baked into this binary?
///
/// Public because the desktop launcher has to know: opening a browser at a server
/// with no UI shows a blank page in a program that has no console to explain
/// itself in, which is the worst failure this project can produce.
pub fn has_embedded_ui() -> bool {
    WebAssets::get("index.html").is_some()
}

/// Shown at every path when the binary was built without a web UI.
///
/// A 404 with the words "web UI not built" is a dead end for the person least
/// able to act on it. This says what happened, that their notes are safe, and
/// gives the two ways forward. It is plain HTML with no assets, because the
/// situation is precisely that no assets exist.
const NO_UI_PAGE: &str = r#"<!doctype html>
<html lang="en"><head><meta charset="utf-8">
<meta name="viewport" content="width=device-width,initial-scale=1">
<title>Samong — this build has no web UI</title>
<style>
 body{font:16px/1.65 system-ui,sans-serif;max-width:34rem;margin:12vh auto;padding:0 1.4rem;
      background:#12151a;color:#c9d1dc}
 h1{font-size:1.3rem;margin:0 0 1rem;color:#e8eef6}
 code{font-family:ui-monospace,monospace;font-size:.88em;background:#1b2027;
      padding:.15em .4em;border-radius:4px;color:#e8eef6}
 a{color:#7fb3ff} p{margin:.9rem 0} .m{color:#8b96a5;font-size:.9rem}
</style></head><body>
<h1>This build of Samong has no web UI</h1>
<p>The API is running and your notes are untouched — this is a packaging problem,
   not a data problem.</p>
<p>The command line works normally: <code>samong search</code>,
   <code>samong list</code>, <code>samong doctor</code>.</p>
<p>To get the interface, download a release build from
   <a href="https://samong.dev">samong.dev</a>, which ships the UI inside the
   binary.</p>
<p class="m">Building from a source checkout? Run <code>npm run build</code> in
   <code>web/</code>, then rebuild — the UI is embedded at compile time.</p>
</body></html>
"#;

async fn serve_no_ui() -> Response {
    (
        StatusCode::OK,
        [(header::CONTENT_TYPE, "text/html; charset=utf-8")],
        NO_UI_PAGE,
    )
        .into_response()
}

use crate::graph::Graph;
use crate::indexer;
use crate::ops;
use crate::registry::Registry;
use crate::scope::Scope;
use crate::search;
use crate::vault;

const WATCH_DEBOUNCE: Duration = Duration::from_millis(300);

pub struct AppState {
    /// Serializes every redb/tantivy/file operation (see module docs).
    io_lock: Mutex<()>,
    watches: Mutex<Option<WatchSet>>,
    /// Change notifications fanned out to /ws clients.
    events: broadcast::Sender<String>,
    /// Raised by `POST /api/shutdown`.
    ///
    /// A server started from a desktop launcher has no terminal to press Ctrl+C
    /// in, so without this there is no way to stop it short of the task manager.
    /// "Open" implies "close"; a program that can only be opened is not finished.
    shutdown: Notify,
}

impl AppState {
    pub fn new() -> Arc<Self> {
        let (events, _) = broadcast::channel(64);
        Arc::new(Self {
            io_lock: Mutex::new(()),
            watches: Mutex::new(None),
            events,
            shutdown: Notify::new(),
        })
    }

    /// Resolves once someone has asked the server to stop.
    pub async fn stopped(&self) {
        self.shutdown.notified().await;
    }
}

#[derive(Serialize)]
struct ChangeEvent<'a> {
    vault: &'a str,
    indexed: usize,
    removed: usize,
}

fn broadcast_change(state: &AppState, vault: &str, indexed: usize, removed: usize) {
    let event = ChangeEvent {
        vault,
        indexed,
        removed,
    };
    // No receivers is fine — nobody is watching right now.
    let _ = state
        .events
        .send(serde_json::to_string(&event).expect("event serializes"));
}

// ---------- error plumbing ----------

enum ApiError {
    NotFound(String),
    Conflict(String),
    BadRequest(String),
    Internal(anyhow::Error),
}

impl From<anyhow::Error> for ApiError {
    fn from(err: anyhow::Error) -> Self {
        Self::Internal(err)
    }
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let (status, message) = match self {
            Self::Conflict(m) => (StatusCode::PRECONDITION_FAILED, m),
            Self::NotFound(m) => (StatusCode::NOT_FOUND, m),
            Self::BadRequest(m) => (StatusCode::BAD_REQUEST, m),
            Self::Internal(e) => (StatusCode::INTERNAL_SERVER_ERROR, format!("{e:#}")),
        };
        (status, Json(serde_json::json!({ "error": message }))).into_response()
    }
}

type ApiResult<T> = std::result::Result<Json<T>, ApiError>;

/// Run a blocking vault operation under the global I/O lock.
async fn run_op<T, F>(state: Arc<AppState>, op: F) -> std::result::Result<T, ApiError>
where
    T: Send + 'static,
    F: FnOnce() -> std::result::Result<T, ApiError> + Send + 'static,
{
    tokio::task::spawn_blocking(move || {
        let _guard = state.io_lock.lock().expect("io lock poisoned");
        op()
    })
    .await
    .map_err(|e| ApiError::Internal(anyhow::anyhow!("task panicked: {e}")))?
}

/// Takes an already-open registry: redb allows only one handle per file per
/// process, so each handler opens the registry exactly once.
fn resolve_vault(registry: &Registry, name: &str) -> std::result::Result<PathBuf, ApiError> {
    registry
        .get(name)?
        .ok_or_else(|| ApiError::NotFound(format!("vault \"{name}\" is not registered")))
}

/// Path for human eyes: hide the `\\?\` verbatim prefix that canonicalize adds
/// on Windows. The CLI does the same — a path shown in the UI should look like
/// the one the user typed.
fn display_path(path: &std::path::Path) -> String {
    let shown = path.display().to_string();
    shown
        .strip_prefix(r"\\?\")
        .map(str::to_string)
        .unwrap_or(shown)
}

/// Resolve a note key from a URL wildcard segment.
fn resolve_key(vault: &std::path::Path, key: &str) -> std::result::Result<PathBuf, ApiError> {
    crate::ops::resolve_key(vault, key).map_err(ApiError::BadRequest)
}

/// One note as the API describes it. `key` is the address for every other call;
/// `title` is for display only, and is not unique.
#[derive(Serialize)]
struct NoteInfo {
    key: String,
    title: String,
    /// Came from `scope.include`: read-only, and absent on machines that do not
    /// have the source directory.
    reference: bool,
}

// ---------- REST handlers ----------

#[derive(Serialize)]
struct VaultInfo {
    name: String,
    path: String,
}

async fn list_vaults(State(state): State<Arc<AppState>>) -> ApiResult<Vec<VaultInfo>> {
    let vaults = run_op(state, || {
        let registry = Registry::open()?;
        Ok(registry.list()?)
    })
    .await?;
    Ok(Json(
        vaults
            .into_iter()
            .map(|(name, path)| VaultInfo {
                name,
                path: display_path(&path),
            })
            .collect(),
    ))
}

#[derive(Deserialize)]
struct NewVault {
    name: String,
    path: String,
}

/// Register a vault without leaving the browser.
///
/// Without this, a first-time user who downloads a binary and runs the server
/// lands on an empty page whose only remedy is a CLI command they have not read
/// about yet.
async fn add_vault(
    State(state): State<Arc<AppState>>,
    Json(body): Json<NewVault>,
) -> ApiResult<VaultInfo> {
    let shared = Arc::clone(&state);
    let info = run_op(state, move || {
        let registry = Registry::open()?;
        let canonical = registry
            .add(&body.name, std::path::Path::new(&body.path))
            .map_err(|err| ApiError::BadRequest(format!("{err:#}")))?;
        // Subscribe before the initial scan so external edits cannot fall in
        // the gap between indexing and the POST response.
        let mut watches = shared.watches.lock().expect("watch lock poisoned");
        let added = if let Some(set) = watches.as_mut() {
            match set.add(&body.name, &canonical) {
                Ok(added) => added,
                Err(error) => {
                    registry.remove(&body.name)?;
                    return Err(error.into());
                }
            }
        } else {
            false
        };
        if let Err(error) = indexer::reindex(&canonical, false) {
            registry.remove(&body.name)?;
            if let Some(set) = watches.as_mut() {
                set.vaults.retain(|(name, _)| name != &body.name);
                if added {
                    set.watcher
                        .unwatch(&canonical)
                        .context("rolling back watch")?;
                }
            }
            return Err(error.into());
        }
        Ok(VaultInfo {
            name: body.name,
            path: display_path(&canonical),
        })
    })
    .await?;
    Ok(Json(info))
}

async fn list_notes(
    State(state): State<Arc<AppState>>,
    UrlPath(vault_name): UrlPath<String>,
) -> ApiResult<Vec<NoteInfo>> {
    let notes = run_op(state, move || {
        let root = resolve_vault(&Registry::open()?, &vault_name)?;
        Ok(vault::list_notes(&root)?
            .into_iter()
            .map(|n| NoteInfo {
                key: n.key,
                title: n.title,
                reference: n.reference,
            })
            .collect::<Vec<_>>())
    })
    .await?;
    Ok(Json(notes))
}

#[derive(Serialize)]
struct NoteContent {
    base_hash: String,
    key: String,
    title: String,
    content: String,
    reference: bool,
    /// Who published it, for a note that is not the reader's own. The reading
    /// pane is where a paragraph gets copied out of somebody else's vault, so
    /// it is where the licence has to be visible.
    source: Option<crate::provenance::Source>,
}

async fn get_note(
    State(state): State<Arc<AppState>>,
    UrlPath((vault_name, key)): UrlPath<(String, String)>,
) -> ApiResult<NoteContent> {
    let note = run_op(state, move || {
        let root = resolve_vault(&Registry::open()?, &vault_name)?;
        let path = resolve_key(&root, &key)?;
        if !path.is_file() {
            return Err(ApiError::NotFound(format!("note \"{key}\" does not exist")));
        }
        let content =
            fs::read_to_string(&path).with_context(|| format!("reading {}", path.display()))?;
        let scope = Scope::load(&root)?;
        Ok(NoteContent {
            base_hash: indexer::content_hash(&content),
            title: vault::title_from_path(&path).unwrap_or_default(),
            reference: scope.is_reference(&key),
            source: crate::provenance::Sources::for_scope(&scope)
                .of(&key)
                .cloned(),
            key,
            content,
        })
    })
    .await?;
    Ok(Json(note))
}

async fn put_note(
    State(state): State<Arc<AppState>>,
    UrlPath((vault_name, key)): UrlPath<(String, String)>,
    headers: axum::http::HeaderMap,
    body: String,
) -> ApiResult<serde_json::Value> {
    let state2 = Arc::clone(&state);
    let result = run_op(state, move || {
        // Keep the registry's exclusive handle through the version check and
        // publication. Another Samong process using this registry must reopen
        // and recheck the bytes before it can replace this note.
        let registry = Registry::open()?;
        let root = resolve_vault(&registry, &vault_name)?;
        let path = resolve_key(&root, &key)?;
        let scope = Scope::load(&root)?;
        if scope.is_reference(&key) {
            return Err(ApiError::BadRequest(format!(
                "cannot save \"{key}\": it is a read-only reference note from a \
                 scope.include directory (it belongs to a dependency and would be \
                 erased on reinstall)"
            )));
        }
        // The web editor sends a strong validator. Older API clients may still
        // issue an unconditional PUT. Retrying an identical save after a failed
        // reindex is safe even if the file already has the requested bytes.
        let hash = indexer::content_hash(&body);
        if let Some(expected) = headers.get(header::IF_MATCH) {
            let current = fs::read_to_string(&path).map_err(|_| {
                ApiError::Conflict(format!(
                    "cannot verify {key} on disk. Your draft is still open"
                ))
            })?;
            let actual = format!("\"{}\"", indexer::content_hash(&current));
            if current != body && expected.as_bytes() != actual.as_bytes() {
                return Err(ApiError::Conflict(format!(
                    "{key} changed on disk. Copy your draft before reloading"
                )));
            }
        }
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).with_context(|| format!("creating {}", parent.display()))?;
        }
        if headers.get(header::IF_NONE_MATCH).is_some_and(|v| v == "*") {
            if path.try_exists().context("checking existing note")? {
                return Err(ApiError::Conflict(format!("{key} already exists")));
            }
            ops::create_note_atomically(&path, &body)?;
        } else {
            ops::write_note_atomically(&path, &body)?;
        }
        drop(registry);
        let report = indexer::reindex(&root, false).context("note saved, but reindex failed")?;
        // A note written outside the vault's scope (gitignored, say) is saved but
        // will never be searchable — say so rather than let it vanish quietly.
        let indexed = vault::list_notes(&root)?.iter().any(|n| n.key == key);
        Ok((vault_name, report.indexed, report.removed, indexed, hash))
    })
    .await?;
    broadcast_change(&state2, &result.0, result.1, result.2);
    Ok(Json(
        serde_json::json!({ "saved": true, "indexed": result.3, "base_hash": result.4 }),
    ))
}

async fn delete_note(
    State(state): State<Arc<AppState>>,
    UrlPath((vault_name, key)): UrlPath<(String, String)>,
) -> ApiResult<serde_json::Value> {
    let state2 = Arc::clone(&state);
    let (vault_name, dangling) = run_op(state, move || {
        let root = resolve_vault(&Registry::open()?, &vault_name)?;
        let path = resolve_key(&root, &key)?;
        if !path.is_file() {
            return Err(ApiError::NotFound(format!("note \"{key}\" does not exist")));
        }
        if Scope::load(&root)?.is_reference(&key) {
            return Err(ApiError::BadRequest(format!(
                "cannot delete \"{key}\": it is a read-only reference note from a \
                 scope.include directory"
            )));
        }
        indexer::reindex(&root, false)?;
        let title = vault::title_from_path(&path).unwrap_or_default();
        let dangling: Vec<String> = {
            let graph = Graph::open(&root)?;
            let sources = graph
                .backlinks(&title)?
                .into_iter()
                .filter(|source_key| *source_key != key) // a self-link is not dangling
                .collect();
            crate::ops::keys_to_titles(sources)
        };
        fs::remove_file(&path).with_context(|| format!("deleting {}", path.display()))?;
        indexer::reindex(&root, false)?;
        Ok((vault_name, dangling))
    })
    .await?;
    broadcast_change(&state2, &vault_name, 0, 1);
    Ok(Json(
        serde_json::json!({ "deleted": true, "dangling_backlinks": dangling }),
    ))
}

/// A `[[target]]` as written, plus where it actually resolves. An empty `keys`
/// means the link dangles; more than one means the title is ambiguous.
#[derive(Serialize)]
struct ForwardLink {
    target: String,
    keys: Vec<String>,
}

#[derive(Serialize)]
struct NoteRef {
    key: String,
    title: String,
}

#[derive(Serialize)]
struct LinksResponse {
    forward: Vec<ForwardLink>,
    backlinks: Vec<NoteRef>,
    cross_vault_backlinks: Vec<String>,
}

async fn get_links(
    State(state): State<Arc<AppState>>,
    UrlPath((vault_name, key)): UrlPath<(String, String)>,
) -> ApiResult<LinksResponse> {
    let links = run_op(state, move || {
        let root = resolve_vault(&Registry::open()?, &vault_name)?;
        crate::ops::validate_key(&key).map_err(ApiError::BadRequest)?;
        indexer::reindex(&root, false)?;

        let title = crate::graph::title_from_key(&key).unwrap_or_default();
        let (forward, backlinks) = {
            let graph = Graph::open(&root)?;
            // Addressed by key, so this is *this* note's links — no union across
            // namesakes, which is what a title-addressed lookup had to do.
            let mut forward = Vec::new();
            for target in graph.forward_links(&key)? {
                let keys = graph.keys_for_title(&target)?;
                forward.push(ForwardLink { target, keys });
            }
            let backlinks = graph
                .backlinks(&title)?
                .into_iter()
                .filter(|source| *source != key)
                .map(|source| NoteRef {
                    title: crate::graph::title_from_key(&source).unwrap_or_default(),
                    key: source,
                })
                .collect();
            (forward, backlinks)
        };

        // Same query-time federation as `samong links --all-vaults`.
        let registry = Registry::open()?;
        let cross = crate::ops::cross_vault_backlinks(&registry, &vault_name, &title)?;
        Ok(LinksResponse {
            forward,
            backlinks,
            cross_vault_backlinks: cross,
        })
    })
    .await?;
    Ok(Json(links))
}

#[derive(Serialize)]
struct IncludeRootStatus {
    path: String,
    present: bool,
}

/// Everything `samong doctor` prints, for a browser.
///
/// Without this the web UI can show a vault with four notes and no way to learn
/// that ninety more were skipped, or that a `scope.include` directory is missing
/// on this machine — the user would conclude search is broken.
#[derive(Serialize)]
struct DoctorResponse {
    missing_paths: Vec<crate::guidance::MissingPath>,
    vault: String,
    /// What the vault says about itself, for a vault that came from someone else.
    /// Every field is optional and usually empty on a personal vault.
    manifest: Manifest,
    notes_dir: String,
    follow_gitignore: bool,
    include_roots: Vec<IncludeRootStatus>,
    project_notes: usize,
    reference_notes: usize,
    skipped: usize,
    skipped_dependency: usize,
    skipped_by_dir: Vec<(String, usize)>,
    truncated: bool,
    /// Titles shared by several notes where at least one is a project note.
    ambiguous_titles: Vec<AmbiguousTitle>,
    /// Collisions confined to reference notes: normal for vendored docs.
    reference_only_collisions: usize,
    /// Semantic search coverage, or `null` in a build without the feature.
    ///
    /// Nullable rather than zeroed so the UI can tell "this build cannot do
    /// semantic search" apart from "it can, and nothing is embedded yet" — two
    /// situations with completely different answers.
    embeddings: Option<EmbeddingStatus>,
}

#[derive(Serialize)]
struct EmbeddingStatus {
    /// `None` when a store exists but was never claimed by a model.
    model: Option<String>,
    notes: usize,
    /// Project notes with no vector: what `samong embed` would fix.
    missing_project: usize,
    /// Reference notes with no vector — the default, not a problem.
    missing_reference: usize,
}

/// Coverage for the doctor response.
#[cfg(feature = "semantic")]
fn embedding_status(scope: &Scope) -> Result<Option<EmbeddingStatus>, anyhow::Error> {
    let vault = scope.root();
    if !crate::vectors::exists(vault) {
        return Ok(Some(EmbeddingStatus {
            model: None,
            notes: 0,
            missing_project: vault::list_notes_in(scope)?
                .iter()
                .filter(|n| !n.reference)
                .count(),
            missing_reference: 0,
        }));
    }
    let store = crate::vectors::Store::open(vault)?;
    let stored = store.stored_hashes()?;
    let notes = vault::list_notes_in(scope)?;
    Ok(Some(EmbeddingStatus {
        model: store.meta()?.map(|(name, dim)| format!("{name} ({dim}d)")),
        notes: stored.len(),
        missing_project: notes
            .iter()
            .filter(|n| !n.reference && !stored.contains_key(&n.key))
            .count(),
        missing_reference: notes
            .iter()
            .filter(|n| n.reference && !stored.contains_key(&n.key))
            .count(),
    }))
}

#[cfg(not(feature = "semantic"))]
fn embedding_status(_scope: &Scope) -> Result<Option<EmbeddingStatus>, anyhow::Error> {
    Ok(None)
}

#[derive(Serialize)]
struct Manifest {
    description: Option<String>,
    version: Option<String>,
    license: Option<String>,
    source: Option<String>,
}

#[derive(Serialize)]
struct AmbiguousTitle {
    title: String,
    keys: Vec<String>,
}

async fn get_doctor(
    State(state): State<Arc<AppState>>,
    UrlPath(vault_name): UrlPath<String>,
) -> ApiResult<DoctorResponse> {
    let report = run_op(state, move || {
        let root = resolve_vault(&Registry::open()?, &vault_name)?;
        let scope = Scope::load(&root)?;
        let audit = scope.audit()?;
        indexer::reindex_in(&scope, false)?;

        let duplicates = {
            let graph = Graph::open(&root)?;
            graph.duplicate_titles()?
        };
        let (own, reference_only): (Vec<_>, Vec<_>) = duplicates
            .into_iter()
            .partition(|(_, keys)| keys.iter().any(|key| !scope.is_reference(key)));

        Ok(DoctorResponse {
            missing_paths: crate::guidance::missing_paths(&scope)?,
            vault: display_path(&root),
            manifest: Manifest {
                description: scope.config().vault.description.clone(),
                version: scope.config().vault.version.clone(),
                license: scope.config().vault.license.clone(),
                source: scope.config().vault.source.clone(),
            },
            notes_dir: scope.config().scope.notes_dir.clone(),
            follow_gitignore: scope.config().scope.follow_gitignore,
            include_roots: scope
                .include_roots()
                .iter()
                .map(|r| IncludeRootStatus {
                    path: r.declared.clone(),
                    present: r.present,
                })
                .collect(),
            project_notes: audit.included - audit.reference,
            reference_notes: audit.reference,
            skipped: audit.skipped,
            skipped_dependency: audit.skipped_dependency,
            skipped_by_dir: audit.skipped_by_dir,
            truncated: audit.truncated,
            ambiguous_titles: own
                .into_iter()
                .map(|(title, keys)| AmbiguousTitle { title, keys })
                .collect(),
            reference_only_collisions: reference_only.len(),
            embeddings: embedding_status(&scope)?,
        })
    })
    .await?;
    Ok(Json(report))
}

#[derive(Deserialize)]
struct SearchParams {
    q: String,
    vault: Option<String>,
    /// Maximum hits per vault. Clamped to `search::MAX_LIMIT`.
    limit: Option<usize>,
}

#[derive(Serialize)]
struct SearchResult {
    superseded_by: Option<String>,
    stale_sources: Vec<String>,
    vault: String,
    title: String,
    /// Vault-relative path of the hit. Titles repeat across directories, so
    /// this is what tells two same-named results apart.
    path: String,
    snippet: String,
    /// Who published this note, when it was not the reader. `null` for their
    /// own notes — a nullable field rather than a `reference: bool`, because
    /// "somebody else's" and "whose, under what licence" are what a reader
    /// about to quote it needs, and only one of those is a flag.
    source: Option<crate::provenance::Source>,
}

async fn search_notes(
    State(state): State<Arc<AppState>>,
    Query(params): Query<SearchParams>,
) -> ApiResult<Vec<SearchResult>> {
    let results = run_op(state, move || {
        let registry = Registry::open()?;
        let targets: Vec<(String, PathBuf)> = match &params.vault {
            Some(name) => vec![(name.clone(), resolve_vault(&registry, name)?)],
            None => registry.list()?,
        };
        let options = match params.limit {
            Some(limit) => search::SearchOptions::with_limit(limit),
            None => search::SearchOptions::default(),
        };
        let mut out = Vec::new();
        for (name, root) in targets {
            indexer::reindex(&root, false)?;
            for hit in ops::search_vault(&root, &params.q, &options)? {
                out.push(SearchResult {
                    superseded_by: hit.superseded_by,
                    stale_sources: hit.stale_sources,
                    vault: name.clone(),
                    title: hit.title,
                    path: hit.key,
                    snippet: hit.snippet,
                    source: hit.source,
                });
            }
        }
        Ok(out)
    })
    .await?;
    Ok(Json(results))
}

#[derive(Deserialize)]
struct GraphParams {
    vault: Option<String>,
}

#[derive(Serialize)]
struct GraphEdge {
    from: String,
    to: String,
}

#[derive(Serialize)]
struct GraphResponse {
    nodes: Vec<GraphNode>,
    edges: Vec<GraphEdge>,
}

/// A node is a *file*, addressed by `id` (the key, qualified with the vault name
/// in all-vaults mode) and labelled with its title.
///
/// Nodes used to be titles, which silently merged every file sharing one — a
/// vendored docs tree can hold forty pages called `index`, and they all became a
/// single blob in the middle of the graph.
#[derive(Serialize)]
struct GraphNode {
    id: String,
    label: String,
    /// A wikilink target that resolves to no note: drawn as a stub, not a file.
    missing: bool,
    reference: bool,
}

async fn get_graph(
    State(state): State<Arc<AppState>>,
    Query(params): Query<GraphParams>,
) -> ApiResult<GraphResponse> {
    let response = run_op(state, move || {
        let registry = Registry::open()?;
        let (targets, qualify) = match &params.vault {
            Some(name) => (vec![(name.clone(), resolve_vault(&registry, name)?)], false),
            None => (registry.list()?, true),
        };
        let names: HashSet<String> = registry.list()?.into_iter().map(|(n, _)| n).collect();

        let mut nodes: std::collections::HashMap<String, GraphNode> = Default::default();
        let mut edges = Vec::new();
        let mut titles = std::collections::HashMap::<(String, String), Vec<String>>::new();
        let mut cross = Vec::new();
        for (name, root) in &targets {
            let qualified = |id: &str| {
                if qualify {
                    format!("{name}/{id}")
                } else {
                    id.to_string()
                }
            };
            let scope = Scope::load(root)?;
            indexer::reindex_in(&scope, false)?;

            for note in vault::list_notes_in(&scope)? {
                let id = qualified(&note.key);
                titles
                    .entry((name.clone(), note.title.clone()))
                    .or_default()
                    .push(id.clone());
                nodes.insert(
                    id.clone(),
                    GraphNode {
                        id,
                        label: note.title,
                        missing: false,
                        reference: note.reference,
                    },
                );
            }

            let graph = Graph::open(root)?;
            for (from_key, target) in graph.all_edges()? {
                let from = qualified(&from_key);
                // Resolve the raw wikilink target to the file(s) it names, so an
                // edge lands on a real node instead of a title.
                let resolved = graph.keys_for_title(&target)?;
                if resolved.is_empty() {
                    // Either a cross-vault reference or a genuinely broken link.
                    let to = match vault::split_cross_vault(&target) {
                        Some((prefix, title)) if qualify && names.contains(prefix) => {
                            cross.push((from, prefix.to_owned(), title.to_owned()));
                            continue;
                        }
                        Some((prefix, _)) if names.contains(prefix) => target.clone(),
                        _ => qualified(&target),
                    };
                    nodes.entry(to.clone()).or_insert_with(|| GraphNode {
                        id: to.clone(),
                        label: crate::graph::title_from_key(&target).unwrap_or(target.clone()),
                        missing: true,
                        reference: false,
                    });
                    edges.push(GraphEdge { from, to });
                    continue;
                }
                for key in resolved {
                    edges.push(GraphEdge {
                        from: from.clone(),
                        to: qualified(&key),
                    });
                }
            }
        }
        // A vault can refer to one visited later. Resolve after collecting
        // every file so registration order cannot create a phantom stub.
        for (from, name, title) in cross {
            let to = format!("{name}/{title}");
            if nodes.get(&to).is_some_and(|node| !node.missing) {
                edges.push(GraphEdge { from, to });
            } else if let Some(keys) = titles.get(&(name, title.clone())) {
                for key in keys {
                    edges.push(GraphEdge {
                        from: from.clone(),
                        to: key.clone(),
                    });
                }
            } else {
                nodes.entry(to.clone()).or_insert_with(|| GraphNode {
                    id: to.clone(),
                    label: title,
                    missing: true,
                    reference: false,
                });
                edges.push(GraphEdge { from, to });
            }
        }
        let mut nodes: Vec<GraphNode> = nodes.into_values().collect();
        nodes.sort_by(|a, b| a.id.cmp(&b.id));
        edges.sort_by(|a, b| (&a.from, &a.to).cmp(&(&b.from, &b.to)));
        edges.dedup_by(|a, b| a.from == b.from && a.to == b.to);
        Ok(GraphResponse { nodes, edges })
    })
    .await?;
    Ok(Json(response))
}

// ---------- WebSocket ----------

async fn ws_upgrade(State(state): State<Arc<AppState>>, upgrade: WebSocketUpgrade) -> Response {
    upgrade.on_upgrade(move |socket| ws_client(socket, state))
}

async fn ws_client(mut socket: WebSocket, state: Arc<AppState>) {
    let mut rx = state.events.subscribe();
    loop {
        match rx.recv().await {
            Ok(event) => {
                if socket.send(Message::Text(event.into())).await.is_err() {
                    return; // client disconnected
                }
            }
            Err(broadcast::error::RecvError::Lagged(_)) => continue,
            Err(broadcast::error::RecvError::Closed) => return,
        }
    }
}

// ---------- filesystem watcher (feeds /ws) ----------

struct WatchSet {
    watcher: notify::RecommendedWatcher,
    vaults: Vec<(String, PathBuf)>,
}

impl WatchSet {
    fn add(&mut self, name: &str, root: &std::path::Path) -> Result<bool> {
        let new_root = !self.vaults.iter().any(|(_, path)| path == root);
        if new_root {
            self.watcher
                .watch(root, RecursiveMode::Recursive)
                .with_context(|| format!("watching {}", root.display()))?;
        }
        self.vaults.push((name.to_owned(), root.to_owned()));
        Ok(new_root)
    }
}

pub fn spawn_watcher(state: Arc<AppState>, vaults: Vec<(String, PathBuf)>) -> Result<()> {
    let (tx, rx) = std::sync::mpsc::channel::<notify::Result<notify::Event>>();
    let mut set = WatchSet {
        watcher: notify::recommended_watcher(tx).context("creating filesystem watcher")?,
        vaults: Vec::new(),
    };
    for (name, root) in vaults {
        set.add(&name, &root)?;
    }
    *state.watches.lock().expect("watch lock poisoned") = Some(set);
    let weak = Arc::downgrade(&state);
    std::thread::spawn(move || {
        while let Ok(event) = rx.recv() {
            let Some(state) = weak.upgrade() else { return };
            let mut touched = HashSet::new();
            let mut collect = |event: notify::Result<notify::Event>| {
                let e = match event {
                    Ok(event) => event,
                    Err(error) => {
                        eprintln!("watch error: {error}");
                        return;
                    }
                };
                if e.kind.is_access() {
                    return;
                }
                let guard = state.watches.lock().expect("watch lock poisoned");
                let Some(set) = guard.as_ref() else { return };
                for (name, root) in &set.vaults {
                    for path in &e.paths {
                        let Ok(rel) = path.strip_prefix(root) else {
                            continue;
                        };
                        if rel == std::path::Path::new("samong.toml")
                            || rel == std::path::Path::new(".samong/config.toml")
                            || rel == std::path::Path::new(".samongignore")
                            || rel == std::path::Path::new(".gitignore")
                            || (rel.extension().is_some_and(|ext| ext == "md")
                                && !rel.starts_with(vault::BRAIN_DIR)
                                && (!rel.starts_with(".samong")
                                    || rel.starts_with(".samong/memory")))
                        {
                            touched.insert((name.clone(), root.clone()));
                        }
                    }
                }
            };
            collect(event);
            // Absorb the burst of events editors emit per save.
            let deadline = Instant::now() + WATCH_DEBOUNCE;
            while let Some(remaining) = deadline.checked_duration_since(Instant::now()) {
                match rx.recv_timeout(remaining) {
                    Ok(event) => collect(event),
                    Err(_) => break,
                }
            }
            for (name, root) in touched {
                let report = {
                    let _guard = state.io_lock.lock().expect("io lock poisoned");
                    indexer::reindex(&root, false)
                };
                match report {
                    Ok(r) if r.indexed > 0 || r.removed > 0 => {
                        broadcast_change(&state, &name, r.indexed, r.removed);
                    }
                    Ok(_) => {} // change already indexed via the API
                    Err(err) => eprintln!("watch reindex failed for {name}: {err:#}"),
                }
            }
        }
    });
    Ok(())
}

// ---------- assembly ----------

/// API router plus the built web UI served from `ui_dir` on disk, with an
/// index.html fallback so the SPA handles its own navigation. Used to override
/// the baked-in UI during development (`--ui web/dist`).
pub fn router_with_ui(state: Arc<AppState>, ui_dir: &std::path::Path) -> Router {
    use tower_http::services::{ServeDir, ServeFile};
    let spa = ServeDir::new(ui_dir).fallback(ServeFile::new(ui_dir.join("index.html")));
    router(state).fallback_service(spa)
}

/// Serve one embedded asset, falling back to index.html for unknown paths so
/// the SPA owns client-side routing.
async fn serve_embedded(uri: Uri) -> Response {
    let path = uri.path().trim_start_matches('/');
    let path = if path.is_empty() { "index.html" } else { path };
    let asset = WebAssets::get(path).or_else(|| WebAssets::get("index.html"));
    match asset {
        Some(file) => (
            [(header::CONTENT_TYPE, file.metadata.mimetype())],
            file.data,
        )
            .into_response(),
        None => serve_no_ui().await,
    }
}

/// Stop the server.
///
/// `notify_one` rather than `notify_waiters`: it stores the permit if the serve
/// loop is not yet awaiting, so a shutdown asked for in the first instants after
/// startup cannot be dropped on the floor.
async fn shutdown(State(state): State<Arc<AppState>>) -> Json<serde_json::Value> {
    state.shutdown.notify_one();
    Json(serde_json::json!({ "stopping": true }))
}

/// API router plus the web UI baked into the binary.
pub fn router_with_embedded_ui(state: Arc<AppState>) -> Router {
    router(state).fallback(serve_embedded)
}

pub fn router(state: Arc<AppState>) -> Router {
    Router::new()
        .route("/api/vaults", get(list_vaults).post(add_vault))
        .route("/api/vaults/{vault}/notes", get(list_notes))
        .route("/api/vaults/{vault}/doctor", get(get_doctor))
        // Notes are addressed by their vault-relative path, so the last segment
        // is a wildcard. Axum requires a wildcard to end the pattern, which is
        // why links live under their own prefix rather than `.../{path}/links`.
        .route(
            "/api/notes/{vault}/{*path}",
            get(get_note).put(put_note).delete(delete_note),
        )
        .route("/api/links/{vault}/{*path}", get(get_links))
        .route("/api/search", get(search_notes))
        .route("/api/graph", get(get_graph))
        .route("/api/shutdown", post(shutdown))
        .route("/ws", get(ws_upgrade))
        .with_state(state)
}

/// Start the server on 127.0.0.1:port (local-first: never binds elsewhere).
///
/// The web UI is served from, in order of preference: an explicit `ui_dir`
/// on disk (dev override), then the UI baked into the binary, then API-only.
/// When `open_browser` is set, the default browser is pointed at the server
/// once it is listening.
pub async fn run(port: u16, ui_dir: Option<PathBuf>, open_browser: bool) -> Result<()> {
    let vaults = {
        // Scoped: handlers each open the registry themselves, and redb
        // allows only one live handle per file per process.
        let registry = Registry::open()?;
        registry.list()?
    };
    if vaults.is_empty() {
        eprintln!("warning: no vaults registered — use `samong vault add <name> <path>` first");
    }
    for (name, root) in &vaults {
        let report = indexer::reindex(root, false)?;
        println!("vault \"{name}\": {report}");
    }

    // Best-effort update check off the hot path: never blocks startup or fails
    // if offline / no release yet.
    std::thread::spawn(crate::update::notify_if_outdated);

    let state = AppState::new();
    spawn_watcher(Arc::clone(&state), vaults)?;
    // Kept before the router consumes `state`.
    let stopping = Arc::clone(&state);

    let app = match ui_dir.filter(|dir| dir.join("index.html").exists()) {
        Some(dir) => {
            println!("serving web UI from {}", dir.display());
            router_with_ui(state, &dir)
        }
        None if has_embedded_ui() => {
            println!("serving built-in web UI");
            router_with_embedded_ui(state)
        }
        None => {
            // Not "run npm run build" — that instruction is meaningless to
            // someone who installed a binary and has no `web/` directory. The
            // page served at every path says the rest.
            println!(
                "this build has no web UI — serving the API only.                  The CLI works; a release build from https://samong.dev has the UI."
            );
            router(state).fallback(serve_no_ui)
        }
    };

    let addr = SocketAddr::from((Ipv4Addr::LOCALHOST, port));
    let listener = tokio::net::TcpListener::bind(addr)
        .await
        .with_context(|| format!("binding {addr}"))?;
    let url = format!("http://{addr}");
    println!("samong-server listening on {url} (Ctrl+C to stop)");
    if open_browser {
        // Launch off-thread so a slow browser start never delays serving.
        let url = url.clone();
        std::thread::spawn(move || {
            let _ = open::that(url);
        });
    }
    // Graceful, so the browser gets its answer to `POST /api/shutdown` before
    // the socket closes — otherwise the page reports a network error for a
    // request that in fact did exactly what was asked.
    axum::serve(listener, app)
        .with_graceful_shutdown(async move { stopping.stopped().await })
        .await
        .context("serving")?;
    println!("stopped");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The web UI is embedded from `web/dist`, which is gitignored — so
    /// `cargo package` leaves it out unless `include` in Cargo.toml overrides
    /// that, and `cargo install samong` then yields a server with no interface.
    ///
    /// Every pattern must be anchored with a leading slash: cargo reads them as
    /// gitignore globs, where a bare `README.md` matches at any depth. The
    /// unanchored first version pulled 149 files out of `web/node_modules`.
    ///
    /// The real proof — running `cargo package --list` — is the `package` job in
    /// CI, which has both Node and Rust. This is the cheap guard that fails the
    /// moment someone edits the list by hand.
    #[test]
    fn the_published_package_is_declared_to_contain_the_built_web_ui() {
        let manifest = include_str!("../Cargo.toml");
        let include = manifest
            .split_once("include = [")
            .expect("Cargo.toml declares an include list")
            .1
            .split_once(']')
            .expect("the include list is closed")
            .0;

        assert!(
            include.contains("\"/web/dist/**/*\""),
            "the built web UI must be in the published package:
{include}"
        );
        for path in ["/src/**/*", "/Cargo.toml", "/README.md", "/LICENSE"] {
            assert!(
                include.contains(&format!("\"{path}\"")),
                "{path} is missing"
            );
        }
        for line in include.lines().filter(|l| l.trim().starts_with('"')) {
            assert!(
                line.trim().starts_with("\"/"),
                "include patterns must be anchored or they match at any depth: {line}"
            );
        }
    }

    /// The page a UI-less build serves. Verified here rather than trusted,
    /// because the only way to reach it in a normal build is to delete the UI
    /// and rebuild — so nobody would ever see it before a user did.
    #[tokio::test]
    async fn a_build_without_a_ui_explains_itself_instead_of_returning_404() {
        let response = serve_no_ui().await;
        assert_eq!(response.status(), StatusCode::OK, "not a 404 dead end");
        let body = axum::body::to_bytes(response.into_body(), 64 * 1024)
            .await
            .expect("body");
        let text = String::from_utf8_lossy(&body);
        assert!(text.contains("<!doctype html>"), "it is a real page");
        assert!(
            text.contains("no web UI"),
            "it says what is wrong: {}",
            &text[..text.len().min(200)]
        );
        assert!(
            text.contains("your notes are untouched") || text.contains("notes are untouched"),
            "it says the data is safe"
        );
        assert!(
            text.contains("samong.dev"),
            "it says where to get a build with the UI"
        );
        // The instruction that used to be printed is meaningless to someone who
        // installed a binary, so it must not be the headline advice.
        assert!(
            !text.starts_with("web UI not built"),
            "no bare error string"
        );
    }

    /// A build that says it has a UI must actually have the file it serves.
    #[test]
    fn claiming_an_embedded_ui_means_index_html_is_really_there() {
        if has_embedded_ui() {
            assert!(
                WebAssets::get("index.html").is_some_and(|f| !f.data.is_empty()),
                "index.html is embedded but empty"
            );
        }
    }

    /// Tolerant of both environments: with a real `web/dist` build the embedded
    /// UI serves index.html; on a clean checkout (only `.gitkeep`) every path
    /// gets the page that explains there is no UI in this build. Either way the
    /// SPA fallback path is exercised and nothing 404s.
    ///
    /// The no-UI branch used to expect a 404 and this test passed on every
    /// developer machine, because a working tree that has ever run
    /// `npm run build` always takes the other branch. Only CI's clean checkout
    /// reaches it — which is exactly where it broke when the 404 became a page.
    #[tokio::test]
    async fn embedded_ui_serves_index_or_explains_that_there_is_none() {
        let root = serve_embedded(Uri::from_static("/")).await;
        let spa_route = serve_embedded(Uri::from_static("/some/client/route")).await;
        // Never a 404: with a UI it is the app, without one it is an explanation.
        assert_eq!(root.status(), StatusCode::OK);
        assert_eq!(spa_route.status(), StatusCode::OK);

        let body = axum::body::to_bytes(root.into_body(), 4 * 1024 * 1024)
            .await
            .expect("body");
        let text = String::from_utf8_lossy(&body);
        if has_embedded_ui() {
            assert!(!text.contains("has no web UI"), "this build has one");
        } else {
            assert!(
                text.contains("no web UI"),
                "a UI-less build must say so rather than fail silently"
            );
        }
    }
}
