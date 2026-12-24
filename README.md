# Samong 🧠

[![CI](https://github.com/waanvar/samong/actions/workflows/ci.yml/badge.svg)](https://github.com/waanvar/samong/actions/workflows/ci.yml)
[![crates.io](https://img.shields.io/crates/v/samong.svg)](https://crates.io/crates/samong)
[![MCP registry](https://img.shields.io/badge/MCP%20registry-io.github.waanvar%2Fsamong-6f8dff)](https://registry.modelcontextprotocol.io)
[![License: Apache 2.0](https://img.shields.io/badge/license-Apache--2.0-blue.svg)](LICENSE)

**A local-first knowledge base for the notes already in your repositories**

You solved it once and wrote it down. Six months later the note is still in the
repo and you cannot find it. Point Samong at a project root and the `.md` files
you would commit become searchable and linked — and readable by the AI tools you
already work with. Plain Markdown,
[Obsidian](https://obsidian.md)-compatible (`[[wikilink]]` /
`[[wikilink|alias]]`), no account, no cloud, one binary.

![Samong — the graph is the workspace, with note titles, hub sizing and folder clusters](docs/graph-dark.png)

## Why Samong

- 📁 **A note is a `.md` file you would commit.** Point it at a repository, not
  at a special notes folder. `.gitignore` is respected and dependency
  directories are always skipped, so a project root indexes your ADRs, runbooks
  and design docs without dragging in `node_modules` — and `samong doctor` tells
  you exactly what counted and what did not.
- 🤖 **Your notes become an agent's memory.** `samong-mcp` speaks MCP, so Claude
  Code and Claude Desktop search, read and write the same knowledge base you do.
  No pasting context back in every session ([setup](docs/AI-AGENT.md)).
- 🗺 **The graph is the workspace, not a novelty tab.** A vault is a shape;
  typing dims everything that does not match, so a query becomes a place.
- 🔎 **Notes are addressed by path, not by title.** One repository holds twenty
  files called `README.md`. A title cannot tell them apart, and an index keyed on
  titles silently collapses them — so search results, the API and the MCP tools
  all carry the real path.
- 📚 **Learn from documentation you never commit.** `.gitignore` answers "what do
  I distribute?"; a knowledge base has to answer "what do I learn from?".
  `scope.include` pulls a dependency's own docs in as read-only reference notes —
  one project, one brain, no second vault.
- 🔗 **One repository per vault, links across all of them.** `[[other-vault/note]]`
  resolves across every registered vault, and backlinks come back the other way
  without any cross-vault index to keep in sync.
- 🧭 **Ranked by relevance *and* connectedness.** When the words cannot tell two
  notes apart, the one the rest of your notes point at comes first. Capped at a
  25% boost, so a popular note never outranks one that plainly matches better.
- 🧠 **Semantic search, optional and local.** Build with `--features semantic`
  and run `samong embed` to rank by meaning as well as by words, with a
  multilingual model that never leaves your machine. Off by default on purpose:
  see below.
- ⚡ **Fast, and yours.** Link graph in [redb](https://github.com/cberner/redb),
  search in [tantivy](https://github.com/quickwit-oss/tantivy), incremental
  reindexing that checks file hashes and updates changed documents. Every index lives in
  `<vault>/.samong/index/` and can be rebuilt from the `.md` files at any time — there
  is nothing to lock you in.

## Install

Four ways in, in the order that costs you least trouble.

### 1. A package manager

**macOS and Linux** — [waanvar/homebrew-samong](https://github.com/waanvar/homebrew-samong):

```sh
brew trust --tap waanvar/samong
brew tap waanvar/samong
brew install samong
```

Homebrew 6 requires explicit trust for third-party taps. Review the linked repository before granting trust. To trust only this formula, use `brew trust --formula waanvar/samong/samong`.

**Windows** — [waanvar/scoop-samong](https://github.com/waanvar/scoop-samong):

```powershell
scoop bucket add samong https://github.com/waanvar/scoop-samong
scoop install samong
```

Check availability with `winget show --id Waanvar.Samong --exact --source winget`.
If there is no match, use Scoop above. CI checks the local manifests in
`packaging/winget/`. A successful local check does not mean the package has
been accepted into Microsoft's public catalog.
**If you are on Windows and want to avoid the SmartScreen warning below, this
section is the answer** — not the download links.

**Arch Linux** — `paru -S samong-bin`, once the package is submitted. Until then
`packaging/aur/` builds it: `cd packaging/aur && makepkg -si`.

**No Gatekeeper prompt, no SmartScreen warning.** Both fetch the archive
themselves and verify it against the SHA-256 published beside it. Nothing arrives
through a browser, so macOS never sets the `com.apple.quarantine` attribute it
would otherwise refuse to open, and Windows has no download reputation to weigh.
Each tap's CI installs on a real runner and asserts this rather than assuming it.

### 2. With Rust already installed

```sh
cargo install samong
```

Builds all four binaries with the web UI inside them; needs Rust 1.88 or newer.
Compiling locally, there is likewise no download for either OS to object to.

### 3. Download and double-click

Download, extract, **double-click**:

| | |
|---|---|
| **Windows** | `Open Samong.exe` |
| **macOS** | `Samong.app` |
| **Linux** | `samong-app` (copy `samong.desktop` to `~/.local/share/applications/` for a menu entry) |

No terminal, no configuration, no account. On the very first run it makes a
vault at **`Documents/Samong`** with two notes in it, indexes them, and opens
your browser. Everything after that is your own folder of Markdown files.

The `⏻` button in the top right stops it — the server outlives the browser tab,
so closing the tab is not the same as quitting.

> Already have notes somewhere? Use **+ Add vault…** in the vault menu and point
> it at that folder. Nothing is moved or converted.

Two environment variables exist for the awkward cases, because a double-clicked
program has no arguments: `SAMONG_PORT` when 3117-3128 are all taken by
something that stays, and `SAMONG_NO_OPEN=1` to start without a browser.
If the launcher fails it writes `~/.config/samong/launcher.log` and opens it.

### 4. Download the binaries and run them yourself

Grab one from [Releases](https://github.com/waanvar/samong/releases), extract,
run. Direct links that always point at the newest release:
[Linux](https://github.com/waanvar/samong/releases/latest/download/samong-x86_64-linux.tar.gz) ·
[Linux ARM](https://github.com/waanvar/samong/releases/latest/download/samong-aarch64-linux.tar.gz) ·
[Windows](https://github.com/waanvar/samong/releases/latest/download/samong-x86_64-windows.zip) ·
[macOS Apple Silicon](https://github.com/waanvar/samong/releases/latest/download/samong-aarch64-macos.tar.gz) ·
[macOS Intel](https://github.com/waanvar/samong/releases/latest/download/samong-x86_64-macos.tar.gz). **No Rust or Node needed** — the web UI is already inside the binary. Five
platforms: `x86_64-linux`, `aarch64-linux` (Raspberry Pi, ARM servers, Asahi),
`x86_64-windows`, `aarch64-macos` (Apple Silicon), `x86_64-macos` (Intel).
Windows on ARM has no archive yet.

Verify what you downloaded against the `.sha256` published beside it:

```sh
sha256sum -c samong-x86_64-linux.tar.gz.sha256
```

#### ⚠️ Downloaded binaries are not code-signed

This applies to options 3 and 4 above — anything that arrives through a browser.
A package manager and `cargo install` are unaffected: neither leaves a download
for the OS to be suspicious of.

Samong has no code-signing certificate, so the OS gets in the way:

**macOS** — Gatekeeper *refuses* to open it (not merely a warning). Either
right-click `Samong.app` → **Open**, which asks once, or clear the flag:

```sh
xattr -dr com.apple.quarantine Samong.app samong samong-server samong-mcp
```

**Windows** — SmartScreen warns and names the publisher as unknown; choose
**More info → Run anyway**. The executables do carry an embedded icon and version
information, so the dialog names Samong rather than a bare filename, but that is
as far as it goes without a certificate.

> Both happen to any open-source project without a paid certificate and are not a
> sign that something is wrong with the file — but do check the checksum above,
> and only download from the official Releases page.

**Buying a certificate would not remove the Windows warning**, which is worth
saying because it looks like it should. A certificate replaces "Unknown publisher"
with a name; the warning itself is driven by SmartScreen *reputation*, and since
2024 not even an EV certificate grants that on sight. Reputation is also tied to
the certificate's thumbprint, so it resets when the certificate is renewed — at
most every 459 days under the rules that took effect in February 2026.

**Option 1 avoids all of this**, today and for free. Scoop, Homebrew and winget
fetch and verify the archive themselves, so there is no browser download for
either OS to weigh.

### Or build from source

Needs [**Rust**](https://rustup.rs) (stable) and [**Node.js**](https://nodejs.org)
20+ (Node only if you want the web UI, which is embedded into the binary at build
time — without it you get the CLI + API).

```sh
git clone https://github.com/waanvar/samong.git
cd samong
cd web && npm install && npm run build   # build the web UI first (it gets embedded)
cd .. && cargo install --path .          # installs samong / samong-server / samong-mcp
```

> **Order matters**: build the web UI before `cargo build`/`cargo install` —
> `samong-server` **embeds the web UI into the binary**, so it ships as a single
> file with no UI folder alongside it. (To build without installing, use
> `cargo build --release`; binaries land in `target/release/`.)

Update to the latest version later with `samong update` (see *Updating* below).

## Quickstart

```sh
mkdir my-vault && cd my-vault
samong new "My First Note"         # create + index
samong vault add my-vault .        # register in ~/.config/samong
samong-server start               # opens http://127.0.0.1:3117 in your browser
```

`samong-server start` serves the embedded web UI and opens your browser — no UI
files needed alongside it. Change the port with `--port 8080`, skip the browser
with `--no-open` (the old `samong-server --port 8080` form still works).

![The same vault in the light theme](docs/graph-light.png)

## CLI commands

| Command | What it does |
|---|---|
| `samong new <title>` | Create a note + index it |
| `samong edit <title>` | Open in `$EDITOR`, reindex on close |
| `samong rename <old> <new>` | Rename + rewrite every `[[wikilink]]` pointing at it |
| `samong delete <title>` | Delete + warn about dangling backlinks |
| `samong links <title> [--all-vaults]` | Forward links + backlinks (incl. cross-vault) |
| `samong orphans` / `samong broken` | Unlinked notes / links to missing notes |
| `samong search <q> [--vault <name>\|--all-vaults] [--limit N] [--explain]` | Full-text search; `--explain` shows what each hit was ranked on |
| `samong graph [--all-vaults]` | Link-graph edges |
| `samong list` | Every note's key, one per line — the identity `answers`, links and the MCP server use |
| `samong reindex [--full]` | Sync the index (changed files only / everything) |
| `samong embed [--reference]` | Embed notes for semantic search (needs `--features semantic`) |
| `samong pack <dir> [--include-reference]` | Copy the publishable part of the vault out — notes and manifest, never the index |
| `samong watch` | Watch the vault, keep the index fresh |
| `samong vault add/list/remove` | Manage the central registry |
| `samong vault install <git-url>` | Install someone else's vault as read-only reference notes |
| `samong vault update [name]` | Pull the latest content for installed vaults |
| `samong vault verify [name] [--require-signature]` | Check installed vaults are what their publishers published |
| `samong doctor` | Report what counts as a note, what was skipped, and any ambiguous titles |
| `samong eval <questions.toml> [--at N] [--vault <name>]` | Score search against real questions — hit@k, MRR, and how often an unanswerable question gets answered ([docs](docs/EVAL.md)) |
| `samong update [--check]` | Update to the latest GitHub release (--check only reports) |
| `samong-app` | The double-click launcher: finds or creates a vault, serves, opens the browser |

### What counts as a note (vault scope)

One rule: **a note is a `.md` file you would commit.** Point `samong vault add`
straight at a project root — no configuration needed. Samong will:

- respect `.gitignore`, so `node_modules/`, `dist/` and `target/` never get indexed
- always skip dependency directories even when they are not gitignored
  (`node_modules`, `vendor`, `site-packages`, `__pycache__`, `Pods`, `bower_components`)
- skip dot-directories outside the dedicated memory scan (`.git`, `.obsidian`, `.brain`)

`samong doctor` shows what that adds up to:

```sh
samong doctor
# vault: /home/me/myproject
# gitignore: respected
# 4 note(s) in scope
# skipped 90 .md file(s) not tracked as notes (web 90)
```

To adjust it, edit `.samong/config.toml` (legacy vaults use `samong.toml`) — **commit it**, so every
machine and any central server reads the same rules. Every field is optional:

```toml
[vault]
name = "myproject"        # the name used in [[myproject/note]] links

[scope]
notes_dir = "docs"        # only scan this subtree (default ".")
exclude = ["archive/**"]  # extra rules, gitignore syntax
include = []              # directories to index anyway (see below)
follow_gitignore = true   # turn off to index gitignored files too
max_depth = 0             # 0 = unlimited
```

If your repo gitignores its own notes, `.samongignore` brings them back. Same
syntax as gitignore, negation included:

```
!notes/
drafts/
```

### Learning from documentation you never commit (`scope.include`)

`.gitignore` answers **"what do I distribute?"**. A knowledge base has to answer
**"what do I learn from?"** — not the same question. The clearest case is
documentation shipped inside a dependency: Next.js puts 400-odd Markdown files
in `node_modules`.

```toml
[scope]
include = ["node_modules/next/dist/docs"]
```

Those become **reference notes** — same vault, same index, so `[[installation]]`
from your own note resolves. One project, one brain; no second vault.

> `.samongignore` with `!node_modules/...` cannot do this. Dependency
> directories are pruned before the walker looks inside them, so there is nothing
> for a negation to match, and gitignore itself cannot re-include a path whose
> parent is excluded. `scope.include` is the right lever.

**Two things to know:**

1. **Reference notes are machine-local.** the scope configuration travels with git;
   `node_modules` does not. A machine that has not installed dependencies — or a
   server holding only git history — will not find them. That is *not* an error:
   Samong skips them and prints one warning line, and `samong doctor` reports
   which roots are present.
2. **Reference notes are read-only.** `save_note` / `PUT` / `delete` / `rename`
   refuse them: the file belongs to a dependency and any edit would be erased on
   the next install. This matters most for agents — `save_note("installation")`
   must not overwrite a framework's own docs page.

`exclude` applies to the main scan only. To leave part of an include root out,
point `include` at a narrower directory.

> Deliberately ignored: the global gitignore (`~/.config/git/ignore`),
> `.git/info/exclude`, and `.gitignore` files above the vault. Those are
> per-machine, and honoring them would make one repo index differently on two
> laptops.

### Installing a vault someone else published

A vault can be handed to another person. `samong pack` copies out the
publishable part — notes and manifest, never the index — and the reader installs
the result straight from git:

```bash
samong vault install https://github.com/someone/sre-handbook.git
```

That clones into `vendor/sre-handbook`, adds it to `scope.include`, adds it to
your `.gitignore`, and reindexes. The notes land as **reference notes** by the
rules above: same graph, same search, `[[Runbook]]` from your own note resolves
into them — and read-only, because an edit would be erased by the next
`samong vault update`.

The `.gitignore` line is written for you, with the reason attached:

```gitignore
# installed vaults (samong vault install)
# Someone else's notes. Committing them here would redistribute
# content that is not yours to redistribute.
/vendor/sre-handbook/
```

**Results say whose they are.** A hit from an installed vault carries that
vault's name and licence, in the CLI, the web UI, the API and the MCP tools:

```
vendor/sre-handbook/Runbook.md: When the queue backs up, drain it before …
  ↳ from SRE Handbook · CC-BY-4.0
```

The moment worth protecting is not search, it is the paragraph somebody copies
out of a result into work of their own — after which nothing records where it
came from. A vault that states no licence is reported as
`licence not stated` rather than left blank: that is an answer, not a gap.

### Proving a vault is the publisher's (`samong vault verify`)

Integrity is not the missing piece — an installed vault is a git checkout, and
every byte is already covered by the commit hash. A `SHA256SUMS` beside the
content would restate that, and restate it weaker: whoever can change a note can
change the checksum file next to it.

What is missing is **authenticity**, which is a signature. Publishers should sign
**commits**, not release tags — `samong vault update` follows a branch, so
readers take commits between tags and a tag signature says nothing about the
commit they just pulled:

```bash
git config commit.gpgsign true
```

Readers get that key **pinned at install**, the way SSH pins a host key: whoever
gave you the URL is the authority the first time, and every update afterwards is
checked against it.

```bash
samong vault verify                       # who signed each one, and has anything changed
samong vault verify --require-signature   # fail on unproven, not only on wrong
```

- An update signed by a **different key — or suddenly not signed at all** — is
  refused *before* the merge, so nothing reaches your working tree or your index.
  (Dropping the signature is the cheapest attack on pinning, so it counts as
  changing it.) Accept a genuine key change deliberately:
  `git -C vendor/<name> config --unset samong.signer`.
- **Local changes are reported, including untracked files.** A stray `.md`
  dropped into an installed vault would be indexed and would show up in search
  attributed to its publisher.
- **Unsigned vaults pass by default.** Almost every vault in the world is
  unsigned today, and a check that always fails is a check nobody runs;
  `--require-signature` is there for anyone who has decided otherwise.

Nothing about who published what is stored outside the checkout. The clone is
its own provenance, and a record kept elsewhere could only drift away from it.

### Updating

`samong update` downloads the latest GitHub release. Through 0.7.0 it replaces
the CLI, server and MCP binaries only. To refresh the desktop launcher too,
replace the whole extracted distribution with the new archive.

The 0.8.0 updater also replaces `samong-app` and an existing Windows
`Open Samong.exe` beside the CLI. Close running programs first. If an update
fails partway, earlier files may already have changed. The CLI is replaced
last so the same command can retry. Replace the macOS app bundle separately.

`samong update --check` reports whether a newer version exists without
installing, and `samong-server start` prints a one-line notice when an update is
available (best-effort; never blocks, never fails offline).

> A published GitHub release is required first
> (`git tag v0.1.0 && git push origin v0.1.0` triggers the workflow that builds
> binaries for all three OSes) before `samong update` can find anything.

## Semantic search (optional)

Lexical search only finds notes that use the words you typed. When you cannot
remember the words you wrote, it finds nothing. Semantic search fixes that by
comparing meaning — and it is **off by default**, which is a decision, not an
oversight.

```bash
cargo install --path . --features semantic
samong embed              # your notes; run it again after you write a lot
samong embed --reference  # also the vendored docs from scope.include (slow)
samong search "how do we stop repeated requests"
```

**What it costs you.** The feature pulls in ONNX Runtime, and the first `embed`
downloads `intfloat/multilingual-e5-small` from Hugging Face into
`~/.config/samong/models` — **465 MB on disk**, measured, not estimated: a 470 MB
float32 ONNX graph plus a 17 MB tokenizer. Your notes and your queries still never
leave the machine, and nothing needs a network after that download. But "one
binary, nothing to fetch" stops being true, and that promise is why people choose
this over a cloud tool — so it is yours to opt into, not ours to impose.

Embedding is the slowest thing the program does. A real measurement: 430 notes,
most of them vendored Next.js documentation, took **11m 25s** on a laptop CPU.
That is also why reference notes are excluded unless you ask for them — they were
95% of that time.

**Searching loads the model once per process, not once per vault.** The cost of
that is a process which has answered one semantic search keeping the model
resident — for the CLI, the length of one command; for `samong-server` and
`samong-mcp`, the rest of their run. The trade is deliberate: the alternative was
loading it again for every vault of every search.

**The model is multilingual on purpose.** `multilingual-e5-small` covers 100+
languages, and it is what you get without configuring anything — which is the
claim, and the whole of it. The nearest comparable project, Basic Memory,
*defaults* to `bge-small-en-v1.5`, an English-only model, so its semantic search
starts out blind to Thai notes; but the model is a setting there
(`semantic_embedding_model`, alongside query/document prefix settings a model
like E5 needs), so anyone who knows to change it can. The difference is the
default, not the ceiling. Which of the two actually ranks Thai better is
unmeasured: nobody has run both over the same vault, and until somebody has,
neither of us should say. (Checked against Basic Memory in September 2026;
defaults move.)

**Words your team made up.** The bundled dictionary knows Thai; it does not know
`LHVendor`, your project codename, or the Thai compound your team writes as one
word. Two things address that. Words are now also split at case and letter/digit
boundaries, so `LHVendor` is found by `vendor`, `JDBCDriver` by `driver`, and
`LH2291` by `2291` — the whole word still matches too, since the pieces are added
rather than substituted. And a vault can declare its own vocabulary:

```toml
# .samong/config.toml (legacy vaults use samong.toml)
[search]
words = ["LHVendor", "สมองกลอัจฉริยะ"]
```

Those words go to the Thai segmenter, so a compound it would otherwise cut into
unrelated pieces stays one term. They live in the vault manifest so `samong pack` carries them with a published vault. **Changing the
list rebuilds the index automatically** — it has to, because every note already
indexed was cut into terms by the old list, and a search answered from those
would return the wrong notes without saying so.

**Judging a ranking change.** `samong eval questions.toml` scores search against
questions somebody actually asked, paired with the notes that answer them, and
reports hit@k, MRR, and how often a question the vault *cannot* answer gets
answered anyway. That last number is why the similarity floor is still unset: it
has to be measured against real vaults rather than guessed, and this is the
measuring. `samong eval --floors 0.75,0.80,0.85,0.90 questions.toml` scores the set
once per candidate floor and prints a row for each, `none` first, so the three
numbers can be read against each other — a floor that lifts hit@1 while lifting
*answered anyway* has made search more confidently wrong.
[docs/EVAL.md](docs/EVAL.md) has the file format, what makes a question set worth
trusting, and how to read the sweep.

**How the two rankings combine.** Reciprocal Rank Fusion, not a weighted sum of
scores: BM25 is unbounded and cosine similarity is −1 to 1, so mixing the raw
numbers needs a calibration that drifts with every vault. Fusing *positions*
needs none. A note ranked well by both wins; a note ranked first by only one still
places.

Notes are chunked (~900 characters, split at paragraph breaks) so a long document
is matched by its relevant section rather than its first page, and each note
scores as its best chunk. Vectors live in `<vault>/.samong/index/vectors.redb`, stamped
with the same content hash the reindexer uses, so re-embedding skips unchanged
notes. Delete that file and the vault is exactly what it was.

`samong doctor` reports how many notes have vectors, so "semantic search did not
help" can be told apart from "nothing was embedded".

## Web UI

An original design, not an Obsidian clone. The whole UI is **embedded into the
`samong-server` binary** (rust-embed) — ships as one file, runs instantly, and
the fonts are bundled so it works offline.

- **The graph is the workspace**, painted to canvas (d3-force for layout) so it
  survives a vault of several hundred notes. Node size is its link count,
  colour is its vault.
- **Search is the way in**: `Ctrl+K` focuses the field in the frame — there is
  no palette to open. Typing dims every node that does not match, so a query
  becomes a place; `Esc` brings the whole map back.
- Selecting a node opens it beside the graph, with its links as chips that say
  whether they resolve. Reading full screen is a state on top of the map.
- Type `[[` for note autocomplete across vaults; click wikilinks to follow
  (missing notes are created on the spot)
- **English or Thai**, from `?lang=`, your saved choice, or the browser, and
  switchable in the header. English is the default.
- Dark/light themes, autosave, real-time over WebSocket — edit a file in
  Obsidian or any editor and the page updates itself
- **Vault health** reports what was indexed and what was skipped, so four notes
  where you expected ninety is a visible answer rather than a mystery

UI development: `cd web && npm run dev` (Vite proxies to samong-server on
port 3117).

## API (samong-server)

Binds to `127.0.0.1` only (local-first, no auth).

| Endpoint | Purpose |
|---|---|
| `GET /api/vaults` | Registered vaults |
| `POST /api/vaults` | Register a vault (`{name, path}`) — no terminal needed |
| `GET /api/vaults/{vault}/notes` | Notes in a vault: `{key, title, reference}` |
| `GET /api/vaults/{vault}/doctor` | The same scope report as `samong doctor` |
| `GET/PUT/DELETE /api/notes/{vault}/{path}` | Read / write / delete markdown, addressed by **path** |
| `GET /api/links/{vault}/{path}` | Forward + backlinks + cross-vault |
| `GET /api/search?q=&vault=&limit=` | Search (omit `vault` for all vaults) — results include the file `path` |
| `GET /api/graph?vault=` | Nodes + edges as JSON |
| `WS /ws` | Events when .md files change |

## AI agents (samong-mcp)

`samong-mcp` is an MCP server over stdio. Agents get these tools:
`search_notes`, `read_note`, `save_note`, `get_links`,
`list_notes`, `list_vaults` — deliberately no delete tool; erasing knowledge
stays a human action.

**An agent can read one section instead of the whole file.** `read_note` takes an
optional `section` — a heading, with or without its `#`s, matched exactly but
ignoring case — and returns that heading and its body, subsections included. A
runbook's "วิธีแก้" is a fraction of the file, and usually the whole answer. A
name that is not there comes back as an error listing the note's real headings,
so an agent can correct itself without reading the file to find out. A section
read deliberately carries **no `base_hash`**: `save_note` replaces the whole file,
so an agent holding a hash from a partial read could send the section back as the
note's new content and delete the rest. Editing requires reading the whole note.

**An agent cannot overwrite a note it has not read.** No delete tool was never
enough on its own: `save_note` writes the whole file, so an agent that had not
read a note could replace all of it with one paragraph and be told "saved" —
deletion under a friendlier name. So `read_note` returns a `[samong base_hash=…]`
line above an editable note, and overwriting that note requires passing the hash
back; a stale hash, a missing one, or a hash for a note that has since been
deleted are all refused, and the file is left alone. Creating a note that does not
exist yet needs no hash. The web UI's `PUT` has no such precondition — there the
editor is a person looking at the note — but every write, from either surface,
goes to disk atomically, so an interrupted save cannot leave a note truncated.

```json
// .mcp.json in your repo
{ "mcpServers": { "samong": { "command": "samong-mcp" } } }
```

### Connecting each assistant

**MCP is a feature of the client, not of the model.** The useful question is not
"can Gemini use MCP" but "can the program I talk to Gemini through use MCP" — the
same model connects or does not depending on what you run it in.

`samong-mcp` runs on your machine over stdio, so it works with any client on the
same machine. **A browser-only assistant cannot reach it** — ChatGPT on the web,
Gemini on the web and Grok in X all run on someone else's server, and their
connector features want an MCP server at a public URL. That is the opposite of
what Samong is for.

| Client | Model | Add it with | Config file |
|---|---|---|---|
| Claude Code | Claude | `claude mcp add --scope user samong -- samong-mcp` | `.mcp.json` |
| Claude Desktop | Claude | install the `.mcpb` from the release page | `claude_desktop_config.json` |
| Codex CLI / ChatGPT desktop | GPT | `codex mcp add samong -- samong-mcp` | `~/.codex/config.toml` |
| Gemini CLI | Gemini | `gemini mcp add samong samong-mcp` | `~/.gemini/settings.json` |
| Qwen Code | Qwen | `qwen mcp add samong samong-mcp` | `~/.qwen/settings.json` |
| Kimi Code CLI | Kimi | `kimi mcp add samong -- samong-mcp` | managed by `kimi mcp` |
| Grok Build | Grok | `grok mcp add samong -- samong-mcp` | `~/.grok/config.toml` |
| GLM (Z.ai) | GLM | through another client — see below | that client's |
| DeepSeek | DeepSeek | through another client — see below | that client's |

Claude Code, Gemini CLI and Qwen Code all take the same JSON shown above; only the
file location differs. Codex and Grok take TOML instead:

```toml
[mcp_servers.samong]
command = "samong-mcp"
```

Note the underscore — Codex spells it `mcp_servers`, not `mcpServers`, and gets it
wrong silently.

**GLM and DeepSeek are models, not MCP clients.** Z.ai's GLM Coding Plan is built
to run inside clients you already have (Claude Code, Cline, OpenCode), and
DeepSeek ships no MCP client of its own — so configure Samong in the host client
and the model sees the tools through it. The same rule covers anything not listed:
pick a client that speaks MCP, then pick the model.

If a binary is not on `PATH`, use its full path instead of `samong-mcp` — the
`PATH` a GUI client inherits is often not the one your terminal has.

Full setup, a verification step, an `AGENTS.md` recipe that every provider's
agent reads, and note templates for decisions and handoffs:
[docs/AI-AGENT.md](docs/AI-AGENT.md)

## Architecture

```
<vault>/
  *.md            ← source of truth (Obsidian-compatible)
  .samong/
    config.toml   ← vault manifest and scope
    memory/       ← writable Markdown, scanned independently of scope.notes_dir
      knowledge/  ← project summaries and source checkpoints
    index/        ← graph.redb, tantivy/ and optional vectors.redb
    backup/       ← local originals after migration
~/.config/samong/
  registry.redb   ← vault name -> path, for cross-vault links
```

Keep `.samong/memory/` and `.samong/config.toml` with your notes. Only the
index is disposable. `samong reindex --full` rebuilds text search and links.
Embeddings require a semantic build and a separate `samong embed`.

### Migrating an existing vault with 0.8.0

Migration is optional. See [Migration and rollback](MIGRATION.md) for how
to rehearse on a separate copy and recover if checks fail. The guide is also
included in the binary archives. When upgrading from 0.7.0, replace the
whole distribution so the desktop launcher and CLI use the same layout.

New vaults use `.samong/`. Existing vaults with `.brain/`, `samong.toml` or
`samong-knowledge/` keep their layout until migration. Stop writers and
watchers. Back up the complete vault outside the project, including ignored
files, and verify that the backup can be read. Test on a disposable copy
first. With the updated CLI, preview the changes from the vault root.

```sh
samong migrate --dry-run
```

The preview reads the source files without writing. Only after reviewing it,
run `samong migrate` to change the layout. Migration copies the
manifest and the entire configured `<notes_dir>/samong-knowledge/` tree,
checks the copies, archives originals including `.brain/` in `.samong/backup/`
and rebuilds search and links. Retry the same command after interruption.
Conflicts stop migration. Run `samong doctor`, compare note contents and
check representative searches and links. Keep both backups until verified.
To roll back, stop writers and restore the entire external backup into a
separate directory. Preserve any post-migration edits before switching back.
Ordinary notes stay in place. Update explicit paths in external tools and
Markdown links to moved files. Title-based wikilinks retain their targets.
Run `samong embed` again for changed note keys if using semantic search.
The generated `.samong/.gitignore` excludes local indexes, cache and backups.
Review memory files before committing or packing a vault.

## Development

```sh
cargo test                              # unit + integration tests
cargo clippy --all --all-targets -- -D warnings
cargo fmt --all -- --check
```

> Note: run `cd web && npm run build` before the first `cargo test` so the
> embedded-UI tests exercise a real build (they self-skip the UI part otherwise).

### Changing the web UI means reinstalling

The UI is **embedded into the binary at compile time** (rust-embed), so editing
anything under `web/` and then running an already-installed `samong-server` still
serves the old UI. Build, then install over it:

```sh
cd web && npm run build && cd ..
cargo install --path . --force
```

While working on the UI, use `cd web && npm run dev` (hot reload, proxied to the
API) or `cargo run --bin samong-server -- start`, which always picks up the
latest `web/dist` — much faster than reinstalling on every change.

## Roadmap

Done since the first public release: binaries for five platforms, an "add vault"
button in the web UI, connectedness-aware ranking, and optional local semantic
search.

- **A default similarity floor for semantic search.** Rank fusion admits the top
  semantic hit whatever its score, so an unremarkable match can still reach
  position two. The floor itself exists — `--semantic-floor` on `search` and
  `eval`, and `--floors` to sweep it — but it ships unset, because the threshold
  has to be measured against real vaults rather than guessed. Nobody has run the
  sweep on one yet; until somebody does, there is no number here worth defaulting
  to.
- **A smaller embedding model.** 465 MB is a lot to ask; a quantised build of the
  same model would cut it substantially.
- A user dictionary, for words the bundled segmentation dictionary does not know.
- Package as a desktop app via Tauri.
- **A central server that indexes git** — a team's vaults, searchable together,
  ingested from repositories rather than synced. Never a sync protocol of our own:
  git already solved conflicts, history, offline and auth.
- Cross-device sync and AI features (note summaries, ask-your-vault) — later, as
  an open-core layer.

## License

[Apache-2.0](LICENSE) — free to use, modify, and ship commercially, including
inside your own closed-source software. Keep the copyright notice and give
attribution.

All third-party components are credited in [THIRD-PARTY.md](THIRD-PARTY.md) —
the `words_th.txt` segmentation dictionary comes from
[PyThaiNLP](https://github.com/PyThaiNLP/pythainlp) (Apache-2.0).

### Name and logo

**"Samong" and the logo are not covered by Apache-2.0.** Fork the code, change
it, sell it — but please pick a different name for anything you ship separately,
so users are never confused about who maintains which version. Referring to this
project, comparing against it, or saying you are compatible with Samong needs no
permission.

The exclusion is written out in **[site/brand/LICENSE](site/brand/LICENSE)**,
beside the files it applies to, because the root LICENSE would otherwise read as
covering them: Apache-2.0 withholds trademark rights but grants broad rights over
artwork, and a clone of this repository has no way to guess that those six SVGs
are different. That file also lists what you may do without asking — which is
most things.
