use std::fs;
use std::path::Path;

use anyhow::{Context, Result};
use tantivy::collector::TopDocs;
use tantivy::query::{BooleanQuery, BoostQuery, Occur, PhraseQuery, Query, QueryParser, TermQuery};
use tantivy::schema::{
    Field, IndexRecordOption, Schema, TantivyDocument, TextFieldIndexing, TextOptions, Value,
    STORED, STRING,
};
use tantivy::snippet::SnippetGenerator;
use tantivy::tokenizer::{LowerCaser, RemoveLongFilter, TextAnalyzer};
use tantivy::{doc, Index, IndexReader, IndexWriter, ReloadPolicy, Term};

use crate::thai::ThaiTokenizer;

const INDEX_HEAP_BYTES: usize = 50_000_000;
/// Mixed Thai/non-Thai tokenizer; must be registered on every opened index.
const THAI_TOKENIZER_NAME: &str = "thai_mixed";

/// Hits returned when the caller does not ask for a specific number.
pub const DEFAULT_LIMIT: usize = 20;
/// Ceiling on what any caller may request, so a single query cannot return the
/// whole vault.
pub const MAX_LIMIT: usize = 100;
/// Characters of surrounding context shown per hit.
pub const DEFAULT_SNIPPET_CHARS: usize = 150;

/// How much a well-connected note may be boosted, at most: +25%.
///
/// Deliberately small. A note many others link to is probably the one you want,
/// but that is a hint, not an argument — a note that barely matches the words
/// must never outrank one that matches them well just because it is popular.
/// At this weight connectedness only reorders results that were already close,
/// which is exactly the job.
const DEGREE_WEIGHT: f32 = 0.25;
/// Degree at which the boost is already at its maximum. Shared with the graph
/// view, which stops growing node radius at the same count, so a node that looks
/// like a hub ranks like one.
const DEGREE_SATURATION: f32 = 12.0;
/// Candidates fetched per requested hit before re-ranking.
///
/// Re-ranking only the hits you were going to return can reorder them but can
/// never promote a well-connected note that BM25 put just outside the cut, which
/// is the case worth catching.
const RERANK_POOL_FACTOR: usize = 3;
/// Ceiling on the candidate pool — the same `MAX_LIMIT` that caps callers, so
/// there is exactly one number for "most documents this code will ever fetch"
/// and no internal back door around it. Each candidate costs a stored-document
/// fetch and a snippet, so it is a real budget.
///
/// The consequence is that a caller asking for the maximum gets no overfetch and
/// so no promotion from outside the cut, only re-ordering within it. Asking for
/// a hundred hits is already asking to see everything.
const RERANK_POOL_MAX: usize = MAX_LIMIT;

/// How much a search should return.
///
/// Worth controlling because the caller is often an AI agent, where every hit
/// is context it pays for on every subsequent turn: 20 hits of Thai text is a
/// few thousand tokens, and Thai costs noticeably more tokens per character
/// than English. A human scanning a terminal wants a long list; an agent
/// looking for one note does not.
#[derive(Debug, Clone)]
pub struct SearchOptions {
    pub limit: usize,
    pub snippet_chars: usize,
    /// Drop semantic candidates whose best chunk scores below this cosine
    /// similarity, before the rankings are fused.
    ///
    /// `None` — the default — admits every candidate the vector store returns,
    /// which is what every release up to now has done. A number here is a claim
    /// about where "related" stops being related in a particular vault with a
    /// particular model, and the README says plainly that such a number has to be
    /// measured rather than guessed. `samong eval --floors` is what measures it;
    /// until a value has been through that on a real vault, there is no default
    /// worth shipping and the field stays empty.
    ///
    /// Whatever lands here will be a high number, not the 0.2–0.4 the word
    /// "similarity" suggests: `intfloat/multilingual-e5-small` packs cosine into
    /// a narrow band where unrelated text still scores about 0.75. A floor below
    /// that band filters nothing while looking like it is switched on.
    ///
    /// The first sweep on a real vault is written up in `docs/EVAL.md`. It
    /// measured the cost of leaving this empty — four correct notes knocked off
    /// the top spot, and every unanswerable question answered anyway — without
    /// settling what to fill it with, because on that vault words alone already
    /// scored the maximum and no floor could do better than approach it.
    pub semantic_floor: Option<f32>,
}

impl Default for SearchOptions {
    fn default() -> Self {
        Self {
            limit: DEFAULT_LIMIT,
            snippet_chars: DEFAULT_SNIPPET_CHARS,
            semantic_floor: None,
        }
    }
}

impl SearchOptions {
    /// Return at most `limit` hits, clamped into `1..=MAX_LIMIT`.
    pub fn with_limit(limit: usize) -> Self {
        Self {
            limit: limit.clamp(1, MAX_LIMIT),
            ..Self::default()
        }
    }

    /// The same options with a semantic floor applied.
    pub fn with_semantic_floor(mut self, floor: Option<f32>) -> Self {
        self.semantic_floor = floor;
        self
    }

    fn limit(&self) -> usize {
        self.limit.clamp(1, MAX_LIMIT)
    }

    fn snippet_chars(&self) -> usize {
        self.snippet_chars.max(20)
    }
}

/// Register the tokenizer this vault's index was built with.
///
/// `words` are the vault's own additions from `[search] words`. They have to be
/// the same ones the index was written with: documents were segmented at index
/// time and queries are segmented now, and if the two disagree the search
/// quietly returns the wrong notes. [`crate::indexer`] is what keeps them in
/// step, by rebuilding the index when the word list changes.
fn register_tokenizers(index: &Index, words: &[String]) {
    index.tokenizers().register(
        THAI_TOKENIZER_NAME,
        TextAnalyzer::builder(ThaiTokenizer::with_words(words))
            .filter(RemoveLongFilter::limit(100))
            .filter(LowerCaser)
            .build(),
    );
}

/// The standard parser treats the tokens inside one unspaced Thai word of
/// input as a phrase. In a question that "word" can be an entire sentence.
/// Match its topic terms independently and reward adjacent topic words.
fn thai_question_query(index: &Index, fields: [Field; 2], text: &str) -> Option<Box<dyn Query>> {
    let question = text.trim().trim_end_matches(['?', '？']).trim_end();
    let explicit_syntax = text.contains(['"', ':', '(', ')', '[', ']', '{', '}', '*', '^', '~'])
        || text
            .split_whitespace()
            .any(|word| matches!(word, "AND" | "OR" | "NOT") || word.starts_with(['+', '-']));
    let thai_words = question
        .chars()
        .any(|c| ('\u{0E01}'..='\u{0E5B}').contains(&c));
    let interrogative = ["ไหน", "อะไร", "อย่างไร", "ยังไง", "เท่าไร", "เท่าไหร่", "หรือไม่"]
        .iter()
        .any(|word| question.ends_with(word) || question.ends_with(&format!("{word}บ้าง")));
    if explicit_syntax || !thai_words || !(interrogative || question != text.trim()) {
        return None;
    }
    let mut analyzer = index.tokenizers().get(THAI_TOKENIZER_NAME)?;
    let mut stream = analyzer.token_stream(question);
    let mut words = Vec::new();
    while stream.advance() {
        let token = stream.token();
        if !matches!(
            token.text.as_str(),
            "ข้อมูล"
                | "การ"
                | "มี"
                | "มา"
                | "จาก"
                | "ทำ"
                | "ได้"
                | "ใช้"
                | "คือ"
                | "ไหน"
                | "อะไร"
                | "อย่างไร"
                | "ยังไง"
                | "เท่าไร"
                | "เท่าไหร่"
                | "หรือ"
                | "ไม่"
                | "บ้าง"
                | "โปรเซส"
                | "ขั้นตอน"
                | "ครับ"
                | "คะ"
                | "ค่ะ"
        ) {
            words.push((token.position, token.text.clone()));
        }
        if words.len() == 24 {
            break;
        }
    }
    if words.is_empty() {
        return None;
    }
    let mut clauses: Vec<(Occur, Box<dyn Query>)> = Vec::new();
    for (i, (_, word)) in words.iter().enumerate() {
        if words[..i].iter().any(|(_, previous)| previous == word) {
            continue;
        }
        // SQL terms often describe the question, while the Thai terms name the
        // subject. Still retain the SQL term as a hint and as a searchable term.
        let weight = if matches!(word.as_str(), "select" | "table" | "ตาราง") && words.len() > 1
        {
            0.2
        } else {
            1.0
        };
        for field in fields {
            let term = Term::from_field_text(field, word);
            clauses.push((
                Occur::Should,
                Box::new(BoostQuery::new(
                    Box::new(TermQuery::new(term, IndexRecordOption::WithFreqs)),
                    weight,
                )),
            ));
        }
    }
    for pair in words.windows(2) {
        let [(left, a), (right, b)] = pair else {
            continue;
        };
        if right - left == 1 && a != b {
            for field in fields {
                clauses.push((
                    Occur::Should,
                    Box::new(BoostQuery::new(
                        Box::new(PhraseQuery::new(vec![
                            Term::from_field_text(field, a),
                            Term::from_field_text(field, b),
                        ])),
                        1.5,
                    )),
                ));
            }
        }
    }
    Some(Box::new(BooleanQuery::new(clauses)))
}

/// A note as handed to the index: identity, display name, and content.
pub struct IndexedNote {
    /// Vault-relative path — the document's identity in the index.
    pub key: String,
    pub title: String,
    pub body: String,
}

pub struct SearchHit {
    /// Vault-relative path of the matching note.
    pub key: String,
    pub title: String,
    pub snippet: String,
    /// Ranking score. Kept so callers merging hits from several vaults can rank
    /// them together instead of just concatenating per-vault lists.
    ///
    /// From [`query_with`] this is BM25 relevance. From [`query_ranked`] it also
    /// carries the connectedness boost, which is why the cross-vault merge in
    /// `mcp` sorts on it and gets a consistent order.
    pub score: f32,
    /// Set when the note belongs to an installed vault rather than to the
    /// reader. Filled in by [`crate::ops::search_vault`] and not here: this
    /// module knows about an index, and whose notes are in it is a question
    /// about scope.
    pub source: Option<crate::provenance::Source>,
    /// Empty replacement means superseded without a named successor.
    pub superseded_by: Option<String>,
    pub stale_sources: Vec<String>,
}

impl SearchHit {
    pub fn warning(&self) -> String {
        let mut label = String::new();
        if let Some(by) = &self.superseded_by {
            label.push_str(&format!(
                "[superseded{}] ",
                if by.is_empty() {
                    String::new()
                } else {
                    format!(" by {by}")
                }
            ));
        }
        if !self.stale_sources.is_empty() {
            label.push_str(&format!(
                "[stale or unverifiable source: {}] ",
                self.stale_sources.join(", ")
            ));
        }
        label
    }
}

fn build_schema() -> Schema {
    let mut builder = Schema::builder();
    // Raw-indexed identity: `delete_term` on it replaces exactly one document.
    // Titles cannot serve here — a repo can hold many `README.md` files, and
    // keying on the title made them overwrite each other on incremental runs
    // while piling up as duplicates on a full rebuild.
    builder.add_text_field("path", STRING | STORED);
    // Titles are worth searching, and tokenized the same way bodies are so a
    // Thai title matches mid-word too.
    let title_options = TextOptions::default()
        .set_indexing_options(
            TextFieldIndexing::default()
                .set_tokenizer(THAI_TOKENIZER_NAME)
                .set_index_option(IndexRecordOption::WithFreqsAndPositions),
        )
        .set_stored();
    builder.add_text_field("title", title_options);
    let body_options = TextOptions::default()
        .set_indexing_options(
            TextFieldIndexing::default()
                .set_tokenizer(THAI_TOKENIZER_NAME)
                .set_index_option(IndexRecordOption::WithFreqsAndPositions),
        )
        .set_stored();
    builder.add_text_field("body", body_options);
    builder.build()
}

fn index_dir(vault: &Path) -> Result<std::path::PathBuf> {
    Ok(crate::storage::index(vault)?.join("tantivy"))
}

/// Open the vault's persistent index, creating an empty one on first use.
fn open_or_create(vault: &Path) -> Result<Index> {
    let dir = index_dir(vault)?;
    let index = if dir.exists() {
        Index::open_in_dir(&dir).context("opening tantivy index")?
    } else {
        fs::create_dir_all(&dir)
            .with_context(|| format!("creating index dir {}", dir.display()))?;
        Index::create_in_dir(&dir, build_schema()).context("creating tantivy index")?
    };
    register_tokenizers(&index, crate::scope::Scope::load(vault)?.search_words());
    Ok(index)
}

/// Apply an incremental batch: upsert changed notes and drop removed ones
/// (by key), in a single commit. The path field is raw-indexed, so
/// `delete_term` on it removes exactly one note's previous document.
pub fn apply(vault: &Path, upserts: &[IndexedNote], removals: &[String]) -> Result<()> {
    #[cfg(windows)]
    return retry_segment_write(|| apply_once(vault, upserts, removals));
    #[cfg(not(windows))]
    apply_once(vault, upserts, removals)
}

// Windows sometimes refuses creation of a fresh .fieldnorm file during commit.
// Drop the failed writer and reopen the index before replaying the same keyed
// deletes/upserts. Never retry a note write or hide a persistent failure.
#[cfg(any(windows, test))]
fn retry_segment_write(mut attempt: impl FnMut() -> Result<()>) -> Result<()> {
    use tantivy::directory::error::OpenWriteError;
    for delay in [25, 75] {
        let Err(error) = attempt() else { return Ok(()) };
        if !matches!(error.downcast_ref::<tantivy::TantivyError>(),
            Some(tantivy::TantivyError::OpenWriteError(OpenWriteError::IoError { io_error, .. }))
            if io_error.raw_os_error() == Some(5))
        {
            return Err(error);
        }
        eprintln!("retrying index segment write: {error:#}");
        std::thread::sleep(std::time::Duration::from_millis(delay));
    }
    attempt()
}

fn apply_once(vault: &Path, upserts: &[IndexedNote], removals: &[String]) -> Result<()> {
    let index = open_or_create(vault)?;

    let schema = index.schema();
    let path_field = schema.get_field("path")?;
    let title_field = schema.get_field("title")?;
    let body_field = schema.get_field("body")?;

    let mut writer: IndexWriter = index
        .writer(INDEX_HEAP_BYTES)
        .context("creating index writer")?;

    for key in removals {
        writer.delete_term(Term::from_field_text(path_field, key));
    }
    for note in upserts {
        writer.delete_term(Term::from_field_text(path_field, &note.key));
        writer.add_document(doc!(
            path_field => note.key.as_str(),
            title_field => note.title.as_str(),
            body_field => note.body.as_str(),
        ))?;
    }
    writer.commit().context("committing index")?;
    // Windows can deny a subsequent rebuild while background merge workers
    // still hold segment files. Finish them before releasing the vault lock.
    writer
        .wait_merging_threads()
        .context("finishing index merges")?;
    Ok(())
}

/// A reader that never watches the index for changes.
///
/// tantivy's default reload policy starts a thread per directory that polls
/// `meta.json` and, on its very first pass, reloads the searcher — which takes
/// `.tantivy-meta.lock`, a file created inside the index directory. The thread
/// outlives the query that started it. A `rebuild` that follows a search then
/// races it: `remove_dir_all` lists the directory, the watcher creates its lock
/// file, and the removal fails with "Directory not empty". CI hit exactly that in
/// `rebuild_replaces_previous_documents`.
///
/// Every query here opens a fresh reader and drops it before returning, so there
/// is nothing a reload could ever serve: the watcher was cost and risk with no use.
fn open_reader(index: &Index) -> Result<IndexReader> {
    index
        .reader_builder()
        .reload_policy(ReloadPolicy::Manual)
        .try_into()
        .context("creating index reader")
}

/// Rebuild the full-text index from scratch for the given notes.
pub fn rebuild(vault: &Path, notes: &[IndexedNote]) -> Result<()> {
    let dir = index_dir(vault)?;
    if dir.exists() {
        fs::remove_dir_all(&dir)
            .with_context(|| format!("clearing index dir {}", dir.display()))?;
    }
    apply(vault, notes, &[])
}

/// Run a full-text query against the vault's index with default limits.
pub fn query(vault: &Path, text: &str) -> Result<Vec<SearchHit>> {
    query_with(vault, text, &SearchOptions::default())
}

/// The multiplier a note's connectedness earns it: `1.0` when nothing links to
/// it, rising to `1 + DEGREE_WEIGHT` and no further.
///
/// Logarithmic, so the first few links matter most and a note with fifty does not
/// bury one with five. Saturating, so a hub cannot dominate every query.
fn degree_boost(degree: usize) -> f32 {
    if degree == 0 {
        return 1.0;
    }
    let scaled = (1.0 + degree as f32).ln() / (1.0 + DEGREE_SATURATION).ln();
    1.0 + DEGREE_WEIGHT * scaled.min(1.0)
}

/// Fetch specific notes from the index by key, as hits.
///
/// For candidates that another ranking found and full-text search did not — a
/// semantic match on a note that shares no words with the query. Without this,
/// hybrid search could only reorder what BM25 already returned, which is useless
/// in exactly the case semantic search exists for: not remembering the words you
/// wrote.
///
/// Snippets are the opening of the note, because no query term matched anything to
/// highlight. Keys absent from the index are skipped rather than reported: they
/// are notes the text index does not know about, and returning one would hand back
/// a result that cannot be opened.
pub fn hits_for_keys(
    vault: &Path,
    keys: &[String],
    snippet_chars: usize,
) -> Result<Vec<SearchHit>> {
    if keys.is_empty() {
        return Ok(Vec::new());
    }
    let dir = index_dir(vault)?;
    if !dir.exists() {
        return Ok(Vec::new());
    }
    let index = Index::open_in_dir(&dir).context("opening tantivy index")?;
    register_tokenizers(&index, crate::scope::Scope::load(vault)?.search_words());
    let schema = index.schema();
    let path_field = schema.get_field("path")?;
    let title_field = schema.get_field("title")?;
    let body_field = schema.get_field("body")?;
    let searcher = open_reader(&index)?.searcher();

    let mut out = Vec::with_capacity(keys.len());
    for key in keys {
        let term = Term::from_field_text(path_field, key);
        let query = tantivy::query::TermQuery::new(term, IndexRecordOption::Basic);
        let found = searcher.search(&query, &TopDocs::with_limit(1).order_by_score())?;
        let Some((_, address)) = found.first() else {
            continue;
        };
        let retrieved: TantivyDocument = searcher.doc(*address)?;
        let stored = |field| {
            retrieved
                .get_first(field)
                .and_then(|v| v.as_str())
                .unwrap_or_default()
                .to_string()
        };
        out.push(SearchHit {
            key: key.clone(),
            title: stored(title_field),
            snippet: stored(body_field)
                .chars()
                .take(snippet_chars.max(20))
                .collect(),
            // Filled in by whoever fuses the rankings; on its own this hit has no
            // relevance score, because relevance is not why it is here.
            score: 0.0,
            source: None,
            superseded_by: None,
            stale_sources: Vec::new(),
        });
    }
    Ok(out)
}

/// Search, then rank by relevance *and* connectedness.
///
/// Fetches a larger pool than asked for, multiplies each BM25 score by the
/// note's [`degree_boost`], re-sorts and truncates. `degrees` comes from
/// [`crate::graph::Graph::degrees`]; a key that is absent scores as unconnected.
///
/// `SearchHit::score` carries the boosted value, because callers merging several
/// vaults sort on it and must compare like with like.
pub fn query_ranked(
    vault: &Path,
    text: &str,
    options: &SearchOptions,
    degrees: &std::collections::HashMap<String, usize>,
) -> Result<Vec<SearchHit>> {
    let wanted = options.limit();
    let pool = SearchOptions {
        limit: (wanted * RERANK_POOL_FACTOR).min(RERANK_POOL_MAX),
        snippet_chars: options.snippet_chars,
        semantic_floor: options.semantic_floor,
    };
    let mut hits = query_with(vault, text, &pool)?;
    for hit in &mut hits {
        hit.score *= degree_boost(degrees.get(&hit.key).copied().unwrap_or(0));
    }
    // Ties broken by key so the order is stable across runs and machines.
    hits.sort_by(|a, b| {
        b.score
            .partial_cmp(&a.score)
            .unwrap_or(std::cmp::Ordering::Equal)
            .then_with(|| a.key.cmp(&b.key))
    });
    hits.truncate(wanted);
    Ok(hits)
}

/// Run a full-text query, returning matches with a highlighted snippet.
pub fn query_with(vault: &Path, text: &str, options: &SearchOptions) -> Result<Vec<SearchHit>> {
    let dir = index_dir(vault)?;
    if !dir.exists() {
        return Ok(Vec::new());
    }
    let index = Index::open_in_dir(&dir).context("opening tantivy index")?;
    register_tokenizers(&index, crate::scope::Scope::load(vault)?.search_words());
    let schema = index.schema();
    let path_field = schema
        .get_field("path")
        .context("schema missing path field")?;
    let title_field = schema
        .get_field("title")
        .context("schema missing title field")?;
    let body_field = schema
        .get_field("body")
        .context("schema missing body field")?;

    let reader = open_reader(&index)?;
    let searcher = reader.searcher();

    let query_parser = QueryParser::for_index(&index, vec![title_field, body_field]);
    let parsed_query = match thai_question_query(&index, [title_field, body_field], text) {
        Some(question) => question,
        None => query_parser
            .parse_query(text)
            .context("parsing search query")?,
    };

    let mut snippet_generator = SnippetGenerator::create(&searcher, &*parsed_query, body_field)
        .context("creating snippet generator")?;
    snippet_generator.set_max_num_chars(options.snippet_chars());

    let top_docs = searcher.search(
        &*parsed_query,
        &TopDocs::with_limit(options.limit()).order_by_score(),
    )?;
    let mut hits = Vec::new();
    for (score, doc_address) in top_docs {
        let retrieved: TantivyDocument = searcher.doc(doc_address)?;
        let stored = |field| {
            retrieved
                .get_first(field)
                .and_then(|v| v.as_str())
                .unwrap_or_default()
                .to_string()
        };
        let key = stored(path_field);
        let title = stored(title_field);
        let snippet = snippet_generator.snippet_from_doc(&retrieved);
        let snippet_text = if snippet.is_empty() {
            // No term matched the body (a title-only hit): show the opening
            // instead, trimmed to the same budget.
            retrieved
                .get_first(body_field)
                .and_then(|v| v.as_str())
                .map(|s| s.chars().take(options.snippet_chars()).collect::<String>())
                .unwrap_or_default()
        } else {
            snippet.to_html()
        };
        hits.push(SearchHit {
            key,
            title,
            snippet: snippet_text,
            score,
            source: None,
            superseded_by: None,
            stale_sources: Vec::new(),
        });
    }
    Ok(hits)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A note whose key is `<title>.md` at the vault root.
    #[test]
    fn retry_only_denied_segment_writes_and_surface_persistent_errors() {
        let failure = || {
            let error = tantivy::directory::error::OpenWriteError::IoError {
                io_error: std::sync::Arc::new(std::io::Error::from_raw_os_error(5)),
                filepath: "test.fieldnorm".into(),
            };
            Err(tantivy::TantivyError::OpenWriteError(error)).context("committing index")
        };
        let mut calls = 0;
        retry_segment_write(|| {
            calls += 1;
            if calls == 1 {
                failure()
            } else {
                Ok(())
            }
        })
        .unwrap();
        assert_eq!(calls, 2);
        calls = 0;
        assert!(retry_segment_write(|| {
            calls += 1;
            failure()
        })
        .is_err());
        assert_eq!(calls, 3);
        calls = 0;
        assert!(retry_segment_write(|| {
            calls += 1;
            anyhow::bail!("invalid schema")
        })
        .is_err());
        assert_eq!(calls, 1);
    }

    fn note(title: &str, body: &str) -> IndexedNote {
        IndexedNote {
            key: format!("{title}.md"),
            title: title.to_string(),
            body: body.to_string(),
        }
    }

    fn at(key: &str, title: &str, body: &str) -> IndexedNote {
        IndexedNote {
            key: key.to_string(),
            title: title.to_string(),
            body: body.to_string(),
        }
    }

    #[test]
    fn rebuild_then_query_finds_match() {
        let dir = tempfile::tempdir().unwrap();
        rebuild(
            dir.path(),
            &[
                note("Rust", "Rust is a systems programming language"),
                note("Cooking", "How to bake bread at home"),
            ],
        )
        .unwrap();

        let hits = query(dir.path(), "systems programming").unwrap();
        assert_eq!(hits.len(), 1);
        assert_eq!(hits[0].title, "Rust");
        assert_eq!(hits[0].key, "Rust.md");
    }

    #[test]
    fn thai_questions_rank_topic_notes_without_requiring_the_question_phrase() {
        let dir = tempfile::tempdir().unwrap();
        rebuild(
            dir.path(),
            &[
                note("po-search", "ค้นหา PO จากหัวใบสั่งซื้อใน accpohdr"),
                note("pricing", "รายการสินค้า แสดงราคาสินค้าและเสนอราคาใหม่เพื่ออนุมัติ"),
                note("sql", "ข้อมูลและขั้นตอน SELECT จาก TABLE ใน SQL"),
                note("catalog", "ข้อมูลสินค้าและภาพสินค้า"),
            ],
        )
        .unwrap();

        for (question, key) in [
            ("ข้อมูลใบสั่งซื้อ select มาจาก table ไหน", "po-search.md"),
            ("การกำหนดราคาสินค้ามีโปรเซสอย่างไรบ้าง", "pricing.md"),
        ] {
            let hits = query(dir.path(), question).unwrap();
            assert_eq!(hits.first().map(|hit| hit.key.as_str()), Some(key));
        }

        let quoted = query(dir.path(), "\"การกำหนดราคาสินค้ามีโปรเซสอย่างไรบ้าง\"").unwrap();
        assert!(
            quoted.is_empty(),
            "explicit phrases keep the parser's semantics"
        );
    }

    #[test]
    fn limit_caps_the_number_of_hits() {
        let dir = tempfile::tempdir().unwrap();
        let notes: Vec<IndexedNote> = (0..30)
            .map(|i| note(&format!("Note {i}"), "shared keyword in every note"))
            .collect();
        rebuild(dir.path(), &notes).unwrap();

        // Default: the browsable list a human wants.
        assert_eq!(query(dir.path(), "keyword").unwrap().len(), DEFAULT_LIMIT);
        // An agent asking for the best few gets exactly that.
        let few = query_with(dir.path(), "keyword", &SearchOptions::with_limit(3)).unwrap();
        assert_eq!(few.len(), 3);
    }

    #[test]
    fn limit_is_clamped_into_range() {
        let dir = tempfile::tempdir().unwrap();
        let notes: Vec<IndexedNote> = (0..5)
            .map(|i| note(&format!("Note {i}"), "shared keyword"))
            .collect();
        rebuild(dir.path(), &notes).unwrap();

        // Zero would mean "no results at all", which no caller can want.
        assert_eq!(
            query_with(dir.path(), "keyword", &SearchOptions::with_limit(0))
                .unwrap()
                .len(),
            1
        );
        // Asking for the moon returns what exists, not an error.
        let huge = SearchOptions::with_limit(usize::MAX);
        assert_eq!(huge.limit, MAX_LIMIT);
        assert_eq!(query_with(dir.path(), "keyword", &huge).unwrap().len(), 5);
    }

    #[test]
    fn snippet_chars_bounds_the_context_per_hit() {
        let dir = tempfile::tempdir().unwrap();
        let long_body = format!(
            "{} keyword {}",
            "filler ".repeat(80),
            "trailing ".repeat(80)
        );
        rebuild(dir.path(), &[note("Long", &long_body)]).unwrap();

        let tight = SearchOptions {
            limit: 5,
            snippet_chars: 40,
            ..SearchOptions::default()
        };
        let wide = SearchOptions {
            limit: 5,
            snippet_chars: 300,
            ..SearchOptions::default()
        };
        let tight_len = query_with(dir.path(), "keyword", &tight).unwrap()[0]
            .snippet
            .chars()
            .count();
        let wide_len = query_with(dir.path(), "keyword", &wide).unwrap()[0]
            .snippet
            .chars()
            .count();
        assert!(
            tight_len < wide_len,
            "a smaller budget must produce a shorter snippet: {tight_len} vs {wide_len}"
        );
    }

    #[test]
    fn hits_carry_a_score_for_cross_vault_ranking() {
        let dir = tempfile::tempdir().unwrap();
        rebuild(
            dir.path(),
            &[
                note("Strong", "keyword keyword keyword"),
                note(
                    "Weak",
                    "keyword buried among many other unrelated words here",
                ),
            ],
        )
        .unwrap();

        let hits = query(dir.path(), "keyword").unwrap();
        assert_eq!(hits.len(), 2);
        assert!(hits[0].score > 0.0, "score must be populated");
        assert!(
            hits[0].score >= hits[1].score,
            "results already arrive ranked"
        );
    }

    fn degrees(pairs: &[(&str, usize)]) -> std::collections::HashMap<String, usize> {
        pairs
            .iter()
            .map(|(key, degree)| ((*key).to_string(), *degree))
            .collect()
    }

    /// The boost has to be bounded and monotonic, or one hub note answers every
    /// query in the vault.
    #[test]
    fn degree_boost_is_bounded_and_monotonic() {
        assert_eq!(degree_boost(0), 1.0, "unconnected notes are not penalised");
        let ceiling = 1.0 + DEGREE_WEIGHT;
        for degree in [1usize, 3, 12, 40, 1000, usize::MAX] {
            let boost = degree_boost(degree);
            assert!(
                (1.0..=ceiling).contains(&boost),
                "degree {degree} produced {boost}, outside 1.0..={ceiling}"
            );
        }
        assert!(degree_boost(1) < degree_boost(3));
        assert!(degree_boost(3) < degree_boost(12));
        // Saturated: fifty links must not beat twelve by a meaningful margin.
        assert_eq!(degree_boost(12), degree_boost(50));
    }

    /// The point of the feature: among notes the query cannot tell apart, the one
    /// the rest of the vault points at wins — even from outside the cut. Ranked
    /// last by tie-break, it comes back first.
    #[test]
    fn connectedness_decides_between_equally_relevant_notes() {
        let dir = tempfile::tempdir().unwrap();
        let notes: Vec<IndexedNote> = ["A", "B", "C", "D", "E", "F"]
            .iter()
            .map(|n| note(n, "identical body mentioning keyword once"))
            .collect();
        rebuild(dir.path(), &notes).unwrap();

        let plain = query_with(dir.path(), "keyword", &SearchOptions::with_limit(2)).unwrap();
        assert_eq!(plain.len(), 2);
        assert!(
            !plain.iter().any(|h| h.key == "F.md"),
            "F must be outside the cut before ranking: {:?}",
            plain.iter().map(|h| &h.key).collect::<Vec<_>>()
        );

        let ranked = query_ranked(
            dir.path(),
            "keyword",
            &SearchOptions::with_limit(2),
            &degrees(&[("F.md", 30)]),
        )
        .unwrap();
        assert_eq!(ranked.len(), 2, "the limit is still the limit");
        assert_eq!(ranked[0].key, "F.md", "the connected note is promoted");
    }

    /// And the guard on the other side: connectedness is a hint, not a veto. A
    /// note that plainly matches the words beats a popular one that barely does.
    #[test]
    fn relevance_still_outranks_connectedness() {
        let dir = tempfile::tempdir().unwrap();
        rebuild(
            dir.path(),
            &[
                note("Strong", &"keyword ".repeat(10)),
                note(
                    "Popular",
                    &format!("keyword {}", "unrelated filler words ".repeat(20)),
                ),
            ],
        )
        .unwrap();

        let ranked = query_ranked(
            dir.path(),
            "keyword",
            &SearchOptions::with_limit(2),
            &degrees(&[("Popular.md", 500)]),
        )
        .unwrap();
        assert_eq!(
            ranked[0].key,
            "Strong.md",
            "a weak match cannot win on popularity: {:?}",
            ranked.iter().map(|h| (&h.key, h.score)).collect::<Vec<_>>()
        );
    }

    /// An empty degree map is the "graph not built yet" case, and must behave
    /// exactly like plain relevance rather than erroring or reordering.
    #[test]
    fn ranking_without_degrees_matches_plain_relevance() {
        let dir = tempfile::tempdir().unwrap();
        rebuild(
            dir.path(),
            &[
                note("One", "keyword keyword keyword"),
                note("Two", "keyword mentioned once here"),
                note("Three", "keyword keyword"),
            ],
        )
        .unwrap();

        let options = SearchOptions::with_limit(3);
        let plain: Vec<String> = query_with(dir.path(), "keyword", &options)
            .unwrap()
            .into_iter()
            .map(|h| h.key)
            .collect();
        let ranked: Vec<String> = query_ranked(dir.path(), "keyword", &options, &degrees(&[]))
            .unwrap()
            .into_iter()
            .map(|h| h.key)
            .collect();
        assert_eq!(plain, ranked);
    }

    #[test]
    fn query_with_no_index_returns_empty() {
        let dir = tempfile::tempdir().unwrap();
        let hits = query(dir.path(), "anything").unwrap();
        assert!(hits.is_empty());
    }

    #[test]
    fn titles_are_searchable() {
        let dir = tempfile::tempdir().unwrap();
        rebuild(dir.path(), &[note("Deployment Runbook", "body text")]).unwrap();
        assert_eq!(query(dir.path(), "runbook").unwrap().len(), 1);
    }

    /// The watcher thread a default reader starts writes into the index directory
    /// after the query has returned, which is what let a following `rebuild`
    /// fail with "Directory not empty". Asserted by thread name rather than by
    /// provoking the race, which needs timing no test should depend on: a query
    /// must leave no watcher behind at all.
    #[cfg(target_os = "linux")]
    #[test]
    fn a_query_leaves_no_index_watcher_running() {
        fn watchers() -> usize {
            fs::read_dir("/proc/self/task")
                .unwrap()
                .filter_map(|t| fs::read_to_string(t.ok()?.path().join("comm")).ok())
                // Thread names are cut to 15 bytes: this is tantivy's
                // "thread-tantivy-meta-file-watcher".
                .filter(|name| name.starts_with("thread-tantivy-"))
                .count()
        }
        let dir = tempfile::tempdir().unwrap();
        rebuild(dir.path(), &[note("A", "alpha content")]).unwrap();
        query(dir.path(), "alpha").unwrap();
        hits_for_keys(dir.path(), &["A.md".to_string()], 40).unwrap();
        assert_eq!(
            watchers(),
            0,
            "a search left an index watcher thread running"
        );
    }

    #[test]
    fn rebuild_replaces_previous_documents() {
        let dir = tempfile::tempdir().unwrap();
        rebuild(dir.path(), &[note("A", "alpha content")]).unwrap();
        assert_eq!(query(dir.path(), "alpha").unwrap().len(), 1);

        rebuild(dir.path(), &[note("B", "beta content")]).unwrap();
        assert!(query(dir.path(), "alpha").unwrap().is_empty());
        assert_eq!(query(dir.path(), "beta").unwrap().len(), 1);
    }

    #[test]
    fn apply_upserts_single_note_without_touching_others() {
        let dir = tempfile::tempdir().unwrap();
        rebuild(
            dir.path(),
            &[note("A", "alpha content"), note("B", "beta content")],
        )
        .unwrap();

        apply(dir.path(), &[note("A", "gamma content")], &[]).unwrap();

        assert!(query(dir.path(), "alpha").unwrap().is_empty());
        assert_eq!(query(dir.path(), "gamma").unwrap().len(), 1);
        assert_eq!(query(dir.path(), "beta").unwrap().len(), 1);
    }

    #[test]
    fn apply_removes_deleted_note() {
        let dir = tempfile::tempdir().unwrap();
        rebuild(
            dir.path(),
            &[note("A", "alpha content"), note("B", "beta content")],
        )
        .unwrap();

        apply(dir.path(), &[], &["A.md".to_string()]).unwrap();

        assert!(query(dir.path(), "alpha").unwrap().is_empty());
        assert_eq!(query(dir.path(), "beta").unwrap().len(), 1);
    }

    /// Notes sharing a title are separate documents: updating one must not
    /// silently delete the others, which is what keying on title used to do.
    #[test]
    fn same_title_in_different_directories_are_separate_documents() {
        let dir = tempfile::tempdir().unwrap();
        rebuild(
            dir.path(),
            &[
                at("README.md", "README", "root readme alpha"),
                at("docs/README.md", "README", "docs readme beta"),
            ],
        )
        .unwrap();

        assert_eq!(query(dir.path(), "readme").unwrap().len(), 2);

        // Rewriting one leaves the other intact.
        apply(
            dir.path(),
            &[at("docs/README.md", "README", "docs readme gamma")],
            &[],
        )
        .unwrap();

        assert_eq!(query(dir.path(), "alpha").unwrap().len(), 1);
        assert!(query(dir.path(), "beta").unwrap().is_empty());
        let gamma = query(dir.path(), "gamma").unwrap();
        assert_eq!(gamma.len(), 1);
        assert_eq!(gamma[0].key, "docs/README.md");

        // And removing one by key leaves the other.
        apply(dir.path(), &[], &["docs/README.md".to_string()]).unwrap();
        let left = query(dir.path(), "readme").unwrap();
        assert_eq!(left.len(), 1);
        assert_eq!(left[0].key, "README.md");
    }
}
