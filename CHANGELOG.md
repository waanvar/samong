# Changelog

Notable changes per release. Dates are the tag date.

The version starts at 0.3.0: two earlier generations of the index and API existed
during development but were never published, and the numbering keeps their
lineage rather than pretending this is the first shape the project took.

## Unreleased

_Nothing yet._

## 0.8.0

Samong can keep project knowledge in `.samong/` and resume source exploration
across sessions. Existing vaults can stay in their current layout.

### Upgrading from 0.7.0

Back up the entire vault before opening it with a new build. The first
reindex rebuilds older search indexes. Changing the storage layout is a
separate, optional step. Read **MIGRATION.md** in the archive for a rehearsal,
verification and rollback procedure. Stop older clients before moving files.

The 0.7.0 updater leaves the desktop launcher behind. Replace the complete
distribution when upgrading from that version. Binaries are unsigned.
Semantic search remains off by default and requires a separate build.

### Changes

- Update the desktop launcher with the CLI, server and MCP binaries. The
  updater stops on the first failure and replaces the CLI last for retries.
  Previously updated files are not rolled back.
- Update Tantivy to 0.27 and refresh the web build dependencies.

- Search flags superseded decisions and changed or unverifiable source evidence
  without changing the ranking. Checking evidence can add a project walk.
- Doctor lists missing inline source paths. MCP rejects likely credentials on
  note saves. Pattern matching can miss secrets and flag examples.
- Search uses character positions for Han, kana, Lao, Khmer and Myanmar text.
  This is substring matching. The next reindex rebuilds older indexes.
- The combined graph connects cross-vault links to files and keeps selections
  and search highlights distinct when paths repeat across vaults.

- Web autosave keeps pending edits on failure and checks for intervening changes
  before replacing a note. Clients that omit conditional headers still use
  unconditional PUT. The server watches vaults added through the web API.
- Reindex checks content even when timestamps are preserved and rebuilds after
  an interrupted graph or search update. This requires reading unchanged files.

- MCP `read_note` accepts a section heading. Only full reads of editable notes
  include the base hash required to replace a note.

- Vaults can add Thai terms in `[search]` under `words`. Search also indexes
  parts of mixed-case identifiers and numbers.

- Document the trust step for the Homebrew tap.

- The CLI checks for read-only reference notes before launching an editor.
  Watch mode includes memory even on the first run after a fresh checkout.
- Updated the embedded UI's DOMPurify to 3.5.1.

- New vaults store config, searchable memory and indexes under `.samong/`.
  Existing layouts remain readable. Run `samong migrate --dry-run` in a vault
  to preview migration, then `samong migrate` to keep a local backup and reindex.

- MCP connection instructions ask agents to verify project answers against
  source, cite file and line numbers for technical answers, and state what
  remains unverified. Flow overviews keep source locations on request.

- Thai questions in search use their topic words and nearby phrases for ranking.
  Explicit query operators and quoted phrases keep their existing behavior.

- Opening a note from search, the tree or graph now opens the reader at widths
  up to 900px, where the detail column is hidden. Previously the selection
  changed without showing the note.
- Project exploration through MCP: `survey_project` inventories source files,
  language hints, recorded coverage and changed sources; `read_project_file`
  returns bounded source lines with content hashes; `save_project_knowledge`
  saves AI-written summaries and evidence as searchable Markdown notes. Progress
  survives MCP restarts and index rebuilds. A connected AI must perform the
  analysis; Samong neither runs a model nor starts an agent when a vault is added.
  Coverage records summarised lines, not verified runtime behaviour. Source files
  up to 1 MiB can use UTF-8, or TIS-620/Windows-874 for recognised text extensions.
  Evidence hashes the original bytes, so existing UTF-8 checkpoints still apply.

## 0.7.0

Twenty dependency advisories closed, one of them critical and in the web UI; a
race between search and reindex fixed; and an MCP server that tells any client
how to use the notes, whichever model is behind it.

### Added

- **`--explain` on `samong search` and `samong eval`.** The cosine scores behind
  semantic ranking were computed and then reduced to an order, so no command
  could show them — and the first similarity floor swept on a real vault was swept
  in a range below every score the model produces, which no amount of reading the
  output could have revealed. `search --explain` prints, under each hit, its place
  by words, its place and cosine by meaning, and whether the floor dropped it, then
  one line saying whether meaning took part at all: "not in this build", "this vault
  has no embeddings" and a fused ranking that agreed with the words all look the
  same otherwise, and need different fixes.

  `eval --explain` prints each question's right-answer cosine and closest-candidate
  cosine, then the two ranges a floor is chosen from. Where every right answer
  scores above every unanswerable question's closest match it names the band a
  floor can sit in; where they overlap it says so and gives the overlap rather than
  a number. Right answers meaning never surfaced are counted, not dropped.

  One code path: `search_vault` is now the explained search with the evidence
  thrown away, so the explanation cannot describe a different order from the one
  returned — a test compares the two.

- **`samong-mcp` tells the client how to use the notes when it connects.** The
  working loop — search before starting, read the vault's `START` note, keep what
  decision notes say must not break, save decisions, leave a handoff note when
  stopping mid-task, never put a secret value in a note — lived only in a
  project's `CLAUDE.md`, which one provider's tools read. An agent from another
  provider connected to the same notes and was told nothing about them. The loop
  now goes out in MCP's `instructions` field, which reaches any client that
  honours it whatever model is behind it. A client that ignores the field still
  sees nothing, so this does not replace the project's instruction file; it covers
  the gap the file cannot. Tests hold the text under 2,000 bytes, since every
  session pays for it, and fail if it names a tool that does not exist.

- **`AGENTS.md` instead of `CLAUDE.md`, in this repository and in the recipe.**
  The project's instructions now live in one file most agents read; `CLAUDE.md`
  is a single `@AGENTS.md` import, and a test fails if that line goes, since
  Claude would then lose every instruction without anything else noticing. The
  MSRV check moved with the text — and now fails on a file that states no
  version, where before it would have passed against the emptied `CLAUDE.md`
  while checking nothing. `docs/AI-AGENT.md` has the provider-neutral recipe and
  templates for a vault's `START` note, decision notes and handoff notes. The
  `status` and `superseded_by` lines in those templates are a convention for now:
  Samong indexes frontmatter as text and does not yet mark superseded notes in
  results.

- **`docs/DESIGN.md`, the interface written down.** What each colour means, the
  tokens for both themes, type, layout, the components to reuse, and a recipe for
  the few shapes a new screen can take — so a screen added later, by anyone, is
  built from the same palette and frame as the rest. It is read off the code
  rather than aspired to, and `tests/design_system.rs` holds it there: the token
  table is compared with the stylesheet cell by cell, colour literals outside the
  token blocks fail, as do colour transitions and animations that ignore
  reduced motion. The four vault hues were written out in three files that agreed
  only by care; they are now checked against each other. `docs/AI-AGENT.md` has
  the same pattern as a recipe for other projects. What the test cannot judge —
  whether a new screen chose the right meaning for a colour — is still a matter of
  reading the document.

### Fixed

- **A search could make the next reindex fail with "Directory not empty".**
  Every query opened its index reader with tantivy's default reload policy,
  which starts a thread that watches `meta.json` and, on its first pass,
  reloads — taking a lock file inside the index directory. The thread outlived
  the query. A full rebuild that came soon after removed the directory while
  that file was being created, and failed. CI hit it once in
  `rebuild_replaces_previous_documents`; the window is narrow and it did not
  reproduce locally, but five queries were measured leaving five watcher threads
  running. Each query opens a fresh reader and drops it, so a reload could never
  serve anything: readers are now opened with no watcher, and a test fails if a
  search leaves one behind.

- **Twenty advisories against the dependency set, and one critical one in the
  web UI.** The `Audit` workflow failed on `main` at every run from 1 October —
  the push that day and five scheduled Monday runs after it — and nothing else
  in the repository went red, so for five weeks the only signal was a check that
  had stopped being read. The advisories behind it were published between August
  and late October. A red `Audit` on an unrelated pull request was the same
  failure, not that pull request's.

  - `dompurify` 3.4.17 (critical, DOM XSS bypasses). It sanitises rendered
    Markdown in the web UI, which ships inside the binary, so a note pulled in
    from someone else's vault is exactly the input it exists to defend against.
  - `self_update` 1.3.3, which moves `zip` from 8 to 9: `zip` 8 extracted
    symlinks and SUID bits as the archive gave them, and extracting a release
    archive is what `samong update` does. The `Cargo.toml` floor is raised to
    1.3.3 so a resolve without `--locked` cannot land on the old one.
  - `rustls` 0.23.46, `rustls-webpki` 0.103.16, `webpki-roots` and
    `webpki-root-certs` 1.0.11 — the updater's TLS and the roots it trusts,
    including distrusted intermediates still accepted.
  - `zstd` 0.13.4, `zstd-safe` 7.4.0, `zstd-sys` 2.1.2, through `tantivy`.
  - `quinn-proto` 0.11.19 and `chacha20` 0.10.2 (yanked). `quinn-proto` is in the
    lockfile but compiled into no build; it is updated so the audit says
    nothing that needs a footnote.

  Two warnings remain and do not fail the audit: `lru` (unsound) and `paste`
  (unmaintained), both through `tantivy`, neither with a fixed release. `vite`,
  a build tool not embedded in the binary, has a high advisory that the audit's
  `--omit=dev` does not cover; it is left for a change of its own.

## 0.6.1

A TLS fix for the updater, published the day 0.6.0 was.

### Fixed

- **`rustls` 0.23.42 → 0.23.45, for RUSTSEC-2026-0285.** TLS 1.3 handshake
  messages were accepted across encryption level boundaries (medium, 5.3). The
  advisory was published on 14 September — the same day 0.6.0 was tagged — so
  `cargo audit` was clean when the release went out and the binaries on the
  release page have carried it since. The scheduled `Audit` run found it the
  following Monday, which is the entire reason that workflow has a `schedule:`
  and nothing else in this repository does.

  The reachable path is the updater: `samong update` is the only thing here that
  speaks TLS, as a client fetching from GitHub. The local server has no TLS of
  its own. Exploiting it needs a position on that connection.

  `cargo update -p rustls` alone lands on 0.23.43, which the advisory still
  covers; `--precise 0.23.45` is what actually clears it, and it carries
  `aws-lc-rs`, `aws-lc-sys` and `rustls-webpki` forward with it. Lockfile only —
  no direct dependency changed, so `THIRD-PARTY.md` is untouched.

## 0.6.0

Release notes, an ARM Linux build, and the first numbers the search has ever
been given.

### Added

- **A Linux ARM64 archive**, `samong-aarch64-linux.tar.gz`. Raspberry Pi, the
  instance types most clouds now price as the default, and Asahi had no binary at
  all — the only way in was `cargo install` and a compiler. Built on a native
  arm64 runner rather than cross-compiled, so the packaging step that installs
  the hicolor icon tree and the desktop entry is the same code path as x86_64
  rather than a second one that has to be kept agreeing. Windows on ARM still has
  no archive, and the README says so.
- **`samong update` knows about the ARM Linux archive.** The target table in the
  updater is written out by hand, so a platform the release workflow builds for
  is still invisible to it until the name is added — an ARM machine would have
  been told there was no prebuilt release while one sat on the release page.

- **Releases arrive with their notes.** Every release up to 0.5.0 was published
  with an empty description: the workflow passed a tag and a list of files and
  nothing else, so the page reached from the site, from `samong update`, and from
  every link in a post said nothing about what had changed — while `CHANGELOG.md`
  said all of it. The body is now cut out of that file at tag time by
  `packaging/changelog-section.py`, which refuses rather than publishes a blank
  page: a missing section, or one still holding the `_Nothing yet._` placeholder,
  fails the release. CI checks on every push that every released section can
  still be used that way, so a change to the file's shape is caught by the commit
  that made it instead of by the next tag.

### Changed

- **The similarity floor has been measured once, and still ships unset.**
  `docs/EVAL.md` now carries a real sweep instead of a table of blanks: 38 notes,
  21 questions their author had actually asked, `multilingual-e5-small`. It put a
  number on a defect the roadmap had only described — semantic retrieval with no
  floor knocked four correct notes off the top spot and answered all six questions
  the vault cannot answer, against one for words alone. It did not produce a
  default. Lexical retrieval already scored the maximum on that set, so every
  floor could only approach it, and the highest tried matched the lexical numbers
  exactly, which is the feature switched off by another name. A set in which
  meaning-based search never wins measures one side of a trade; the write-up says
  so, and says what kind of question the set is missing.

- **`samong eval` stops mangling Thai.** The report and the broken-answer-key
  error both went through `{:?}`, and Rust's `Debug` for a string escapes every
  grapheme-extended character — which is nearly every Thai vowel and tone mark. A
  question printed as `"ปร\u{e31}บเป\u{e47}น"` on the one line a reader has to
  recognise to act on the miss, and a mistyped key the same way, keys in this
  vault being Thai too. For a search engine whose reason to exist is Thai
  segmentation, the report was the last place that should have been unreadable in
  Thai. Both now print the text inside literal quotes.

- **The floor values in the docs were in a range that does nothing.** Every
  example — `docs/EVAL.md`, the README, the flag's own help — suggested 0.2 to
  0.4, the numbers the word "similarity" invites. Samong embeds with
  `intfloat/multilingual-e5-small`, which packs cosine into a narrow band near the
  top: unrelated text still scores about 0.75, a real match 0.85–0.92. Every one
  of those floors sat below the entire distribution and filtered nothing, and the
  failure is silent in the worst way — each row of the sweep comes back identical,
  which reads as "the floor changes nothing" rather than "these floors are below
  the lowest score there is". The first sweep ever run on a real vault lost a
  round to exactly that. The examples now start at 0.70, and the places a reader
  meets the flag say why.

- **`samong list` prints keys, not titles.** A title is a display name and is not
  unique: a vault holding `README.md` and `docs/README.md` got two lines reading
  `README`, and nothing said which was which. The `answers` of an eval question
  set — the one place that consumes this list — match on keys, so every key
  copied out of `samong list` was rejected as naming no note in the vault, by an
  error message that named `samong list` as the place to get them. Keys are what
  `samong search` prints in front of each hit and what the MCP server returns, so
  one identifier now runs through all of them. Found by the first person to write
  a real question set, against the vault of another project; the test added with
  the fix builds a set out of the command's own output and scores it, which is
  the loop that was never closed.

- **Semantic hits can be given a floor to clear.** Rank fusion reads position,
  never score, and the vector store always returns *something* — so the best
  candidate entered the fusion however unlike the question it was, and an
  unremarkable match could reach position two behind a hit that plainly answers.
  `rank_by_similarity` used to discard the cosine scores it had just computed,
  which is why there was nothing to threshold against; it returns them now, and
  `--semantic-floor` on `samong search` and `samong eval` drops candidates below
  a score before the rankings are fused.

  **It ships unset, and that is the feature.** The README has said since the
  first public release that this threshold "has to be measured against real
  vaults, not guessed", and nobody has measured one yet. `samong eval --floors
  0.25,0.30,0.35` scores the same question set once per candidate floor and
  prints a row for each with `none` first, so hit@1, hit@k, MRR and the count of
  questions answered that should not have been can be read against each other —
  a floor that lifts the first three while lifting the last has made search more
  confidently wrong. Until a value has been through that on a real vault there is
  no default worth shipping, so behaviour is unchanged for everyone.

  A build without the `semantic` feature has no candidates to filter, so every
  row of a sweep comes back identical. It says so rather than letting the table
  imply the floor did nothing.

- **`self_update` 0.44 → 1.x, and `quick-xml` leaves the binary with it.** 0.44
  depended on that parser unconditionally, for an S3 backend Samong never calls,
  so `RUSTSEC-2026-0194` and `RUSTSEC-2026-0195` were compiled into every build
  and carried as written-down ignores in `.cargo/audit.toml`. In 1.x the S3
  backend is behind an optional feature this build does not enable: the parser is
  not in the dependency graph at all. The two ignores are gone — not aged out,
  not re-reviewed, removed along with the code they were excusing — and
  `cargo audit` is clean with an empty ignore list.

  The upgrade crosses a major version of the crate that owns the update path, the
  module that reported success while replacing nothing through five releases, so
  the evidence is not that the tests pass. A build labelled 0.4.9 was pointed at
  the real release page and told to update itself: it fetched the *versioned*
  archive rather than the unversioned alias, replaced all three binaries, and
  each one afterwards was a different file reporting 0.5.0 — including
  `samong-mcp`, which answered an MCP `initialize` as itself rather than as a
  copy of the CLI, which is the exact shape the v0.3.x updater got wrong.

## 0.5.0

Harder to lose a note, and a way to measure the search.

### Added

- **`samong eval <questions.toml>`** — scores search against questions somebody
  actually asked, each paired with the notes that answer it, and reports hit@k,
  MRR, and how often a question the vault *cannot* answer gets answered anyway.
  Written because the roadmap's similarity floor "has to be measured against real
  vaults, not guessed", and there was nothing to measure with: every ranking
  change so far was judged by trying a few queries and forming an impression.
  Questions with no answer are counted on their own line rather than averaged in
  — a change that improves every other number while making search confidently
  answer what it cannot is worse, not better, and that is the failure that
  misleads an agent reading through MCP. An answer key naming a note that does not
  exist is an error, not a miss: a typo would otherwise look exactly like a search
  failure and send someone to fix ranking that works. Format and guidance on
  writing a set worth trusting: `docs/EVAL.md`.
- **An `Audit` workflow**, which is what noticed the dependency fixes below. It
  runs on every push and again every Monday, because a pinned dependency set does
  not rot in the repository — it rots in the advisory database, while the
  repository sits still and green. Advisories against what ships fail it;
  build-only ones are reported and do not. Anything ignored has to carry its
  reason in `.cargo/audit.toml`.

### Changed

- **`save_note` refuses to overwrite a note the agent has not read.** The MCP
  server has no delete tool on purpose, but that was only half a guarantee:
  `save_note` replaces the whole file, so an agent that never read a note could
  drop three years of it and be told "saved". `read_note` now returns a
  `[samong base_hash=…]` line above an editable note, and overwriting one
  requires passing that hash back. A stale hash, a missing hash, or a hash for a
  note deleted in the meantime are all errors, and the note on disk is untouched.
  Creating a new note is unchanged and needs no hash. **This changes the MCP
  contract:** an agent that blind-writes over existing notes will start getting
  errors that tell it to read first.

### Fixed

- **Saving a note is now atomic**, from both the MCP server and the HTTP API.
  Both used `fs::write`, which truncates the file before writing it, so a crash
  or a full disk during a save left a note shorter than it was. The `.brain/`
  index can be rebuilt from the notes; the notes cannot be rebuilt from anything.
- **The README's comparison to Basic Memory was overstated.** It said the nearest
  comparable project embeds with an English-only model, full stop; that is its
  default (`bge-small-en-v1.5`), not its ceiling — the model is a setting there.
  The paragraph now says default rather than capability, and says plainly that
  nobody has measured the two over the same vault.
- **Semantic search loaded the embedding model once per vault, per query.**
  `rank_by_similarity` loaded it itself, and search runs once per vault — so
  asking one question across five vaults loaded 465 MB of model five times,
  embedded the same query string five times, and discarded all five. The CLI paid
  it per search; `samong-server` and `samong-mcp` paid it per request for as long
  as they ran. The model is now loaded at most once per process and the query
  vector is reused across the vaults of one search. The cost of the trade, stated
  plainly: a process that has answered one semantic search keeps the model
  resident afterwards.
- **The bundled HTML sanitiser was behind two XSS advisories.** `markdown.ts`
  passes everything the web UI renders through `DOMPurify.sanitize`, and 3.4.11 —
  the version `npm ci` put inside both the published 0.4.0 and 0.4.1 binaries — is
  affected by `GHSA-c2j3-45gr-mqc4` and `GHSA-55q2-fjhq-7xh7`, fixed in 3.4.13. It
  is now 3.4.15. `h2`, which serves HTTP/2 for the local API, moved from 0.4.15 to
  0.4.19 for `RUSTSEC-2026-0258`. Neither was noticed by anything: the lockfiles
  are pinned on purpose, and nothing was reading them against an advisory
  database.

## 0.4.1

A port that stays put.

### Changed

- **The default port is 3117, was 3000.** 3000 is the default of Node, Rails,
  Grafana and most scaffolded dev servers, so on a developer's machine the first
  port was usually taken and the launcher walked up the range on every start —
  which works, but moves the URL between runs so no bookmark stays valid. 3117 is
  in the registered-but-unassigned range. `--port` and `SAMONG_PORT` are
  unchanged, and anything already bookmarked on 3000 needs `--port 3000`.
- `samong-server --port` now defaults to the same constant the launcher probes.
  They were two separate literals that happened to agree; had they ever drifted,
  the launcher would have looked for the server on a port it never listens on.

## 0.4.0

The release where the double-click path stops looking unfinished.

### Added

- **The executables have an icon.** On Windows it is embedded as a resource inside
  each `.exe` by a new `build.rs`, which is the only place Explorer, the taskbar
  and the SmartScreen dialog look; macOS gets an `.icns` in the app bundle, Linux
  the hicolor PNGs in the archive with `Icon=samong` in the desktop entry.
  Everything is generated from one master by `packaging/icons/make-icons.py`.
- **Two artworks, not one.** Below about 24px the mark's four links and four nodes
  fall under a pixel each and render as grey haze, so the small sizes use a
  reduced drawing — one node, one link, the lit node — and the full mark takes
  over from 32px.
- **An AUR package**, `samong-bin`. CI builds it in an Arch container and asserts
  what it is for rather than that it installs: `namcap` on both the PKGBUILD and
  the built package, `pacman -U`, every binary on `PATH`, then a real search, a
  wikilink resolved, and a Thai sentence segmented — the last only passes if the
  dictionary was compiled into the binary.
- `CODE_OF_CONDUCT.md`, issue forms and a pull-request template. The bug form's
  required fields are the questions that turned out to matter: install method,
  version, and whether a fresh vault reproduces it.
- A `.gitattributes` pinning the files where a carriage return changes behaviour
  rather than appearance — `PKGBUILD`, `.SRCINFO`, `*.sh`.

### Changed

- The published crate no longer carries the icon assets. `include` listed
  `/assets/**/*`, which was right while the Thai dictionary was the only thing in
  there; it would now have added 1.16 MB that no `include_str!` reads.
- `actions/checkout` and `actions/setup-node` moved to v5; both were being forced
  onto Node 24 with a deprecation warning.
- The landing page: the hero had no bottom padding, so the demo card's rounded
  corner landed exactly on the next section's rule. The ambient field was drawn at
  a size and opacity that made it invisible, and is now a depth-layered
  constellation in the product's own vault hues with retrieval travelling along
  the links. The share card was rebuilt and versioned — Facebook and X cache per
  URL, so a new filename is the only thing that reliably forces a refetch.

### Fixed

- **Documentation that had become false.** `packaging/README.md` — which ships in
  every archive as `DOUBLE-CLICK.md`, so it is what somebody who just met the
  SmartScreen warning reads — said the fix was money. It is not: since 2024
  SmartScreen grants reputation on downloads rather than on sight, even for an EV
  certificate, and that reputation resets when the certificate is renewed. A
  certificate replaces "Unknown publisher" with a name and removes no warning. The
  install paths that avoid the prompt entirely already exist and are free, so all
  three documents now lead with them.

## 0.3.9

The registry entry, third attempt — and the last one to be found out by the
registry rather than by a check here.

### Fixed

- **MCPB packages must not carry `registryBaseUrl`**; the whole download URL goes
  in `identifier`. 0.3.8 was rejected for it with a 400. The schema *permits* the
  field on any package — the registry forbids it on mcpb specifically, in code, so
  no amount of schema validation would have caught it.
- Rather than discover the next one the same way, the nine rules the registry
  applies to mcpb packages are now read out of its own validator source and
  checked before publishing: no `registryBaseUrl`, HTTPS, `mcp` in the URL, a
  GitHub or GitLab host, the release-asset path shape, a real digest, and a bundle
  that actually answers. `--require-published` runs the last two at release time,
  after the upload, which is exactly when the registry will try them.
- The validator also tolerates a UTF-8 BOM, since that is what PowerShell writes
  by default on Windows.

> Both earlier attempts published the **bundle** correctly. `samong-mcp.mcpb` on
> 0.3.7 and 0.3.8 is a working universal-macOS, Windows and Linux bundle whose
> checksum verifies; only the registry metadata was refused.

## 0.3.8

The registry entry v0.3.7 could not publish.

### Fixed

- **`server.json`'s description was 170 characters against a limit of 100**, so
  the MCP registry rejected it with a 422 and the listing never appeared. The
  bundle itself published fine — `samong-mcp.mcpb` is attached to 0.3.7, its
  macOS binary is universal, and its checksum verifies. Only the metadata was
  wrong.
- The limit was in the published schema the whole time
  (`ServerDetail.description.maxLength`). It was missed because the schema had
  been read for enumerations rather than validated against, so
  **`server.json` is now checked against the schema it names** — in CI, and again
  in the release workflow before anything is published. The two field limits that
  actually bit are asserted offline by a test as well.

## 0.3.7

Listed in the official MCP registry, and installable without a Rust toolchain.

### The MCP server is in the registry

`samong-mcp` is published to the [MCP registry](https://registry.modelcontextprotocol.io)
as **`io.github.waanvar/samong`**, so a client can find and install it without
being told where to look.

- Each release now also publishes **`samong-mcp.mcpb`** — an MCP bundle carrying
  the server for Linux, Windows, and both Mac architectures in one file, with a
  `.sha256` beside it. No toolchain, no npm wrapper package.
- The macOS binary inside is **universal** (`lipo`), because the bundle manifest
  has one `darwin` key and two architectures exist. The build fails rather than
  warns if it cannot make one: an arm64-only bundle installs cleanly on an Intel
  Mac and then cannot execute.
- Publishing authenticates with **GitHub OIDC** from the release workflow, so
  there is no long-lived registry token to store.

> Not published via `registryType: "cargo"`, though the registry supports it. A
> cargo entry has clients invoke the binary named after the crate — and this crate
> is `samong`, whose `samong` binary is the CLI, not the MCP server. Doing it
> properly means a separate thin crate; until then MCPB is both correct and
> toolchain-free.

### With Rust already installed

```sh
cargo install samong
```

Also new: the crate is publishable at all. `cargo package` honours `.gitignore`,
and both the built web UI and the Thai dictionary were being excluded — the second
of which meant the crate did not compile. See 0.3.6's notes for the shape of it;
this is the release where it works.

## 0.3.6

`samong update` works. It never had.

### Fixed

Self-updating was broken in every release from 0.3.0 to 0.3.5, in three separate
ways, and reported success anyway — which is why nobody noticed.

- **It printed "updated to <version>" while every binary had been skipped.** The
  loop caught each failure, printed it, and then announced success unconditionally.
  A command that cannot fail visibly is a command whose failures accumulate. It now
  says how many binaries were replaced, names the ones that were not, and exits
  non-zero when none were.
- **It looked for the binary at the root of the archive.** Every archive unpacks
  into one directory named after the release, so extraction failed with "specified
  file not found in archive".
- **On Windows it could not decompress the archive at all** — "Compression method
  not supported". The `self_update` dependency had `archive-zip`, which reads a zip
  but only decompresses *stored* entries; deflated ones need
  `compression-zip-deflate`, which was not enabled.
- **And it installed every binary over the running one.** `bin_install_path`
  defaults to the current executable, so updating three binaries in a loop
  overwrote the running one three times: `samong.exe` ended up being `samong-mcp`.

> **If you are on 0.3.5 or earlier, `samong update` cannot bring you here** — the
> broken updater is the thing being fixed. Download 0.3.6 by hand once, and
> updates work from then on.

Two tests now assert what could previously only fail on a user's machine: that the
in-archive path still matches what the release workflow builds, and that the
features needed to unpack a release are compiled in.

## 0.3.5

Download links that lead to a file.

### Fixed

- **The four download buttons on samong.dev all pointed at the releases page.**
  Each was labelled by platform and architecture and none of them delivered one:
  clicking "Windows · x86_64 · zip" landed on a list of eight files, for exactly
  the audience the double-click launcher exists for. A direct link needs the exact
  filename, and every filename carried the version.
- Each release now also publishes **an unversioned copy of every archive**, so
  `releases/latest/download/samong-x86_64-windows.zip` is a permanent link that
  resolves against whatever the newest release is — the website never has to know
  the version. Versioned names stay, because "which build is this" has to remain
  answerable from the filename alone, and each name gets its own `.sha256`
  (`sha256sum -c` matches on the filename recorded inside the file).
- The landing page linked `brand.html`, which the clean-URL rule redirects to
  `/brand` — a wasted round trip on every click. It links `/brand` directly now.

## 0.3.4

The release where Samong stops requiring a terminal, and where a vault becomes
something you can hand to another person.

> **0.3.3 was published and withdrawn.** Its Windows archive shipped the GUI
> launcher as `samong.exe`: the packaging step copied the launcher to
> `Samong.exe`, which on a case-insensitive filesystem *is* `samong.exe`, so it
> replaced the command-line tool — anyone who unpacked it and ran `samong search`
> would have got a browser window. The double-click copy is now **`Open
> Samong.exe`**, which cannot collide, and packaging **checks the staged archive
> before creating it**: every expected binary present, and no two
> differently-named binaries turning out to be the same file. Four jobs went green
> on the broken archive because nothing looked. The macOS and Linux archives were
> unaffected, and 0.3.4 is 0.3.3 plus that fix.

### Double-click to open it

Windows `Open Samong.exe`, macOS `Samong.app`, Linux `samong-app` with a
`.desktop` file. No terminal, no configuration, no account.

- **A first run with nothing to answer.** It creates a vault at
  `Documents/Samong`, writes two notes that link to each other, indexes them, and
  opens your browser. Two notes rather than one because the first thing you see is
  the map, and one note draws a single dot that demonstrates nothing.
- **A second double-click brings you back to the window that is already open**
  instead of starting a second server on the same vault.
- **It moves off a busy port rather than failing** — and checks that what is on
  port 3000 is actually Samong before pointing your browser at it.
- **The `⏻` button quits.** The server outlives the browser tab, so closing the
  tab is not the same as stopping the program; without this the only way out was
  the task manager.
- No console window on Windows, and no Dock icon on macOS: the interface is the
  browser window. If the launcher fails it writes `~/.config/samong/launcher.log`
  and opens it, because a windowless program has nowhere else to say anything.

> Neither the app bundle nor the `.exe` is code-signed. macOS **refuses** to open
> it on first launch — right-click → **Open** — and Windows SmartScreen may warn.
> Each archive ships a `DOUBLE-CLICK.md` that says so plainly.

### A vault can be published, installed, updated, and verified

- **`samong pack <dir>`** copies out the publishable part of a vault: in-scope
  `.md` files and `samong.toml`, nothing else. A whitelist, not a
  copy-then-delete — `.brain/` holds a full copy of every note body *and* the
  titles of notes you deleted, so a vault tidied up before publishing would have
  shipped the tidying too. Refuses to run until `[vault] license` says what
  people may do with the notes.
- **`samong vault install <git-url>`** clones someone else's vault in as
  **read-only reference notes**: same graph, same search, `[[links]]` from your
  own notes resolve into it. It wires the path into `scope.include` *and* into
  your `.gitignore`, with the reason written beside the rule — committing notes
  you bought into your own repository is a licence breach nobody chose to make.
- **`samong vault update [name]`** pulls new content. One vault whose access has
  lapsed does not stop the others.
- **`samong vault verify [name]`** answers "is this the vault its publisher
  published". Not a checksum file — a git checkout is already a Merkle tree, and a
  digest sitting beside the content it describes is not a security control.
  Instead: the commit signature, the signer **pinned at install** the way SSH pins
  a host key, and any local change to a copy that is supposed to be read-only —
  including files nobody published, since a stray `.md` dropped into an installed
  vault would appear in your search results credited to its author.
- An update **signed by a different key, or suddenly not signed at all, is
  refused before the merge** — nothing reaches your working tree or your index.
- Publishers should sign **commits**, not release tags: updates follow a branch,
  so a tag signature says nothing about the commit you just pulled.
- **`samong.toml`** is edited with a format-preserving parser, so the comments and
  ordering in a file you wrote by hand survive us writing to it.

### Search results say whose notes they are

A hit from an installed vault now carries that vault's name and its licence — in
the CLI, the web UI, the API, and the MCP tools. The moment worth protecting is
not the search; it is the paragraph somebody copies out of a result into work of
their own, after which nothing records where it came from. A vault that states no
licence reads `licence not stated`, because that is an answer rather than a gap.

The MCP `read_note` tool prefixes reference notes with their source for the same
reason: an agent is the most likely thing to lift a paragraph out of a bought
vault and drop it into a note of yours.

### Search finds notes by meaning, if you ask for it

- **Optional local semantic search.** Build with `--features semantic` and run
  `samong embed` to rank by meaning as well as by words, with a multilingual model
  so it works on Thai notes and not only English ones. Off by default and absent
  from the published binaries: it pulls in ONNX Runtime and downloads a 465 MB
  model, and "one binary, nothing to fetch" is a promise worth keeping for
  everyone who does not need this.
- Reference notes are excluded from embedding unless you pass `--reference`; on a
  430-note vault they were 95% of an eleven-minute run.
- **Search ranks by connectedness as well as relevance.** When the words cannot
  tell two notes apart, the one the rest of your notes point at comes first.

### Fixed

- **A `[[` with no closing `]]` no longer swallows the next real link.** The
  pattern could match across line breaks, so a note that *described* wikilinks —
  a bare `[[` in prose on one line, a real link two lines below — produced a graph
  node whose label was a paragraph of text. Wikilinks are now single-line, which
  is also Obsidian's rule. Renaming was fixed to match, so it can no longer miss
  some links while mangling others.

## 0.3.2

The first release with an archive for every platform — see the last item.

### The map is readable in a vault full of vendored docs

A vault pointed at a project root can hold 425 read-only notes from
`node_modules` against 5 of your own. At that ratio the graph stopped being a map
and became a uniform field of rings with your own knowledge lost inside it.

- **The graph now shows your notes plus one hop**: everything you wrote, and
  whatever those notes link to directly. A borrowed documentation page you
  actually cite belongs on your map; the other 423 do not.
- Reference notes are one click away — **the legend is the switch**, and it says
  how many are currently off the map. When they are shown they are drawn smaller
  and fainter, so your own notes stay in front.
- **A "not created yet" target only appears beside the note that names it.** They
  used to float unattached once their source was filtered out.
- Layout clusters by the folder a note actually sits in. It used to cluster by
  the top-level folder, which is `node_modules` for every vendored file, so every
  reference note landed in one group and the clustering said nothing.

### The note list is usable at depth

- **Chains of folders that contain nothing but each other collapse into one row.**
  `node_modules/next/dist/docs` was five rows deep before the first readable
  name, and the indentation truncated leaf labels to `0…`.

### Fixed

- **The Intel Mac archive is built again.** It asked for a `macos-13` runner,
  which GitHub has retired, so that job queued indefinitely and the archive was
  never published for 0.3.0 or 0.3.1. It now cross-compiles from the arm64
  runner.

## 0.3.1

The 0.3.0 binaries were built from a commit that predates the brand work below,
so this is the first build where what you download matches what the website
shows. No data format changed: the index and `samong.toml` are unchanged, and
0.3.0 vaults are read as-is.

- **The wordmark is outlined.** The name used to be live text set in Bai
  Jamjuree; it is now SVG paths, so it renders identically without the font
  present and can be handed to a printer as-is. The letterforms are the same
  ones — they were extracted from the font, not redrawn.
- **The brand is bigger in the app**, and sized from cap height rather than
  font-size so the mark and the name scale as one object.
- Brand assets — mark, wordmark and lockup, in colour and one-colour versions —
  with usage rules, at `site/brand.html`.
- Fixed a rendering bug where the wordmark showed only a fragment of one letter
  when referenced through an SVG `<use>`.

### Fixed for contributors

- `cargo test` no longer opens the real registry at `~/.config/samong`. Five test
  files were using it, which made parallel runs fight over redb's exclusive lock
  — and meant running the suite could modify vaults you actually use.
- Replaced a wall-clock assertion in the incremental-reindex test with a check on
  the work done, which is what the feature promises and does not depend on how
  busy the machine is.

## 0.3.0 — first public release

The first build published as a downloadable binary. Everything below is new to
anyone outside the project.

### Knowledge base

- Notes are plain Markdown, fully Obsidian-compatible (`[[wikilink]]` and
  `[[wikilink|alias]]`). The `.md` files are the only source of truth; every
  index lives in `<vault>/.brain/` and can be rebuilt with `samong reindex`.
- **Thai full-text search that segments words.** Thai has no spaces between
  words, so ordinary search treats a sentence as one token. Samong segments with
  the newmm dictionary via [nlpo3](https://github.com/PyThaiNLP/nlpo3), so
  searching `ตลาดหลักทรัพย์` matches inside
  `ตลาดหลักทรัพย์แห่งประเทศไทยเปิดทำการ`, with the matched tokens highlighted.
- Link graph in [redb](https://github.com/cberner/redb), search in
  [tantivy](https://github.com/quickwit-oss/tantivy).
- Multi-vault: link across projects with `[[vault-name/note]]`; cross-vault
  backlinks resolve at query time with no cross-vault index writes.
- Incremental reindex compares mtime first, then a blake3 content hash — so a
  `git checkout` that rewrites every mtime does not reindex the vault.

### What counts as a note

- **A note is a `.md` file you would commit.** Point `samong vault add` at a
  project root: `.gitignore` is respected, dependency directories
  (`node_modules`, `vendor`, `site-packages`, `__pycache__`, `Pods`,
  `bower_components`) are always skipped, and so is every dot-directory.
- Scope is decided only by files committed inside the vault — `samong.toml`,
  `.samongignore`, `.gitignore`. Per-machine sources (global gitignore,
  `.git/info/exclude`, parent-directory `.gitignore`) are deliberately ignored so
  the same commit indexes identically on every machine.
- `scope.include` pulls in documentation that git does not track — the docs a
  dependency ships, for instance. Those become **reference notes**: same vault,
  same index, but read-only, since the files belong to a dependency and any edit
  would be erased on the next install.
- `samong doctor` reports what was indexed, what was skipped and why, which
  include roots are missing on this machine, and which titles are ambiguous.

### Addressing

- Notes are identified by their **vault-relative path**, not by title. One repo
  can hold twenty files called `README.md`; a title cannot address them and a
  title-keyed index silently collapsed them.
- The HTTP API and the MCP tools both address notes by path. Search results carry
  the path so a caller never has to guess which file matched.

### Surfaces

- **CLI**: `new`, `edit`, `rename`, `delete`, `links`, `orphans`, `broken`,
  `search`, `graph`, `list`, `reindex`, `watch`, `vault`, `doctor`, `update`.
- **Local API + web UI** (`samong-server`), bound to `127.0.0.1` only. The web UI
  is embedded in the binary, so it ships as one file.
- **MCP server** (`samong-mcp`) over stdio with six tools: `list_vaults`,
  `list_notes`, `read_note`, `save_note`, `search_notes`, `get_links`.
  Deliberately no delete tool — an agent's memory should accumulate.
  `search_notes` takes a `limit` that is a total across vaults, because every hit
  is context the agent pays for on every later turn.
- The web UI puts the **graph** at the centre: a vault is a shape, and searching
  dims everything that does not match, so a query becomes a place.
- The interface is in **English or Thai**, picked from `?lang=`, a saved choice,
  or the browser, and switchable from the header. English is the default: Thai
  segmentation is what Samong is good at, but it should not be what you have to
  read to use it. The CLI and MCP server are English only.

### Licence

Apache-2.0. The name and logo are not covered by it — fork freely, rename what
you ship. Third-party attribution is in `THIRD-PARTY.md`.

### Known limitations

- Binaries are **not code-signed**. macOS Gatekeeper blocks unsigned downloads
  outright and Windows SmartScreen warns; see the README for how to open them.
- No authentication: `samong-server` is local-only by design.
- `read_note` / `save_note` address notes by path, but a `[[wikilink]]` still
  names a title, so an ambiguous title resolves to the first match in path order.
  `samong doctor` reports those.
