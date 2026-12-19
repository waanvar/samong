# เมนู โมดูล และเส้นทางอ่านเขียนข้อมูล

## 18 ธ.ค. 2026 · [[samong-p3-verification]]

ใช้ชื่อ vault ร่วมกับ path ในกราฟรวม • เพิ่มชนิดข้อมูลสถานะ แหล่งข้อมูลและไฟล์ที่หาย • แสดงสถานะ แยก vault และทิ้งคำตอบจากการค้นก่อนหน้า • REST ส่งคำเตือนและ missing_paths พร้อมเชื่อมกราฟข้าม vault ไปที่ไฟล์ • MCP เตือนสถานะและหลักฐานในผลค้น พร้อมปฏิเสธการบันทึก credential ที่ตรวจพบ • เพิ่มข้อมูลสถานะและหลักฐานหลังจัดอันดับ • INDEX_VERSION เป็น 5 เพื่อสร้างดัชนีใหม่สำหรับการค้นหลายภาษา • SearchHit เพิ่ม superseded_by กับ stale_sources • ตรวจหลักฐานในผลค้นโดยสำรวจหนึ่งรอบและอ่านไฟล์ต้นทางที่อ้างถึง

## บันทึกก่อน P3

## 18 ธ.ค. 2026 · [[samong-p2-verification]]

เมื่อบันทึกล้มเหลวจะเก็บร่างและหยุดการเปลี่ยนโน้ตหรือ vault • ส่งเงื่อนไขการเขียนด้วย HTTP headers • รองรับ conditional PUT และเริ่ม watcher เมื่อเพิ่ม vault ผ่าน API • read_note ตาม section ไม่ส่ง base_hash • ถือ registry ระหว่างตรวจเงื่อนไขและเขียนโน้ต • graph เก็บ hash พจนานุกรมต่อ vault • ตรวจ hash แม้ mtime เท่าเดิม และสร้างดัชนีใหม่เมื่อรอบก่อนค้าง • รอ merge และลองเปิดไฟล์ดัชนีเพื่อเขียนซ้ำแบบจำกัดเมื่อ Windows คืน error 5 • Registry::open_in ระบุที่เก็บแยกได้ • อ่าน [search] words และตรวจชื่อโฟลเดอร์อ้างอิงแบบไม่แยกตัวพิมพ์ ASCII บน Windows และ macOS

## บันทึกก่อน P2

## ตรวจโค้ดวันที่ 17 ธ.ค. 2026

- คำแนะนำตอน initialize ให้ค้นโน้ตแล้วเปิด source เพื่อตรวจคำตอบ อ้างบรรทัดสำหรับคำถามเทคนิค และแยกผลที่ทดสอบจริงออกจากข้อสันนิษฐาน
- resolve_key จำกัดการเข้าถึงใต้ .samong เฉพาะ memory จึงไม่เปิด backup หรือ index เป็นโน้ต
- Graph::open เตรียม layout ก่อนเปิด graph.redb ใน .samong/index หรือ .brain ของ vault เดิม
- คำถามภาษาไทยที่เข้าเงื่อนไขใช้คำสำคัญและเพิ่มคะแนนคู่คำติดกัน คำค้นแบบระบุ operator หรือใส่อัญประกาศยังใช้ QueryParser ส่วน Tantivy ใช้ index ตาม layout
- Registry::add ตรวจชื่อและ path แล้วเตรียมที่เก็บก่อนลงทะเบียน ไม่ย้าย vault เดิมอัตโนมัติ
- Scope อ่าน .samong/config.toml หรือ samong.toml และเดิน .samong/memory แยกจาก notes_dir โดยให้ notes_root เป็นเป้าหมายแรกของ watcher
- survey_project คืน knowledge_directory ตาม layout รองรับ UTF-8 และ TIS-620/Windows-874 ในไฟล์ข้อความบางนามสกุลที่ไม่เกิน 1 MiB ใช้ hash ของไบต์ต้นฉบับ ข้าม .samong และโฟลเดอร์พักระหว่างย้าย

## บันทึกเดิมวันที่ 28 พ.ย. 2026

## เมนู → งาน → เส้นทางข้อมูล

| เมนู/การกระทำ | เส้นทางเรียก | อ่าน/เขียนและเงื่อนไข |
|---|---|---|
| เลือก vault / ทุก vault | App → api.ts → GET /api/vaults และ notes/graph/search | Registry name→root; identity ต้องรวม vault กับ path |
| + Add vault | App dialog → POST /api/vaults | รับ name/path ตรวจ root/register แล้ว index; ไม่เริ่ม AI เอง |
| Search (Ctrl+K) | SearchPanel → GET /api/search → ops → search/thai | คำจาก input ค้น title/body ใน Tantivy; path เป็น identity ไม่ใช่ default search field; vault/limit จาก request |
| ผลค้น/Tree/Graph node | App.openNote → GET /api/notes/{vault}/{path} และ /api/links | resolve path อ่าน Markdown; reference อ่านได้แก้ไม่ได้; จอ <=900 เปิด reader |
| New note / missing target | App → PUT note → ops::save_note | สร้าง .md ที่ path ตรวจแล้ว; title จาก filename; update index/graph หลัง save |
| Reader / Editor / autosave | Editor → App.saveNow → PUT note | markdown จาก editor, validate/reference guard, atomic file replacement; HTTP ไม่มี base_hash เหมือน MCP |
| Links / backlinks | DetailPanel → links API → graph/ops | forward rawtarget→title resolution, backward/crossvault; ambiguity/missing เป็นสถานะ |
| Graph legend / reference toggle | GraphCanvas → graph API + client filters/layout | vault/folder identity, one-hop/default reference visibility, d3-force/canvas; ไม่เขียน storage |
| Vault health | VaultHealth → doctor API → scope/graph | counts/skips/ambiguity/brokenlinks; report ไม่ repair อัตโนมัติ |
| Rename/Delete | CLI/server → ops/graph/indexer | CLI rename ย้ายไฟล์+rewrite wikilinks หลายไฟล์ไม่ transaction; delete ลบไฟล์แล้ว index/รายงาน backlinks; MCP ไม่มี delete tool |
| Theme / ภาษา / pane / Quit | App/localStorage; quit API เมื่อ launcher อนุญาต | preferences อยู่ browser; quit หยุด server |

## ไฟล์ → ความรู้ → ค้นหา

1. registry เลือก root → scope เลือก .md และ reference → indexer ตรวจ mtime/hash → graph.redb + Tantivy. watch จับการเปลี่ยนไฟล์แล้ว sync; WebSocket ให้ UI refresh.
2. MCP initialize ส่ง instructions → survey_project หา firstgap → read_project_file คืน source/hash/range → AI วิเคราะห์ → save_project_knowledge ตรวจหลักฐาน → ops atomic Markdown save + reindex. ค้นความรู้เดียวกันผ่าน MCP search_notes หรือ REST ที่เว็บใช้; ไม่มี LLM ภายใน server.
3. Session ใหม่อ่าน START → survey เทียบ hash กับ Source evidence ใน notes; ไม่พึ่ง memory ของ model/process. อ่าน pending/changed/partial แล้วบันทึกใหม่. stale ยังค้นเจอทั่วไปได้ จึงต้องตรวจ survey.
4. CLI pack คัด publishable notes/config ไม่คัด .brain; install git clone เข้า reference include และแก้ config/gitignore; verify ตรวจ commit/signature/pin.

## ที่เก็บข้อมูลและ CRUD

Samong ไม่มี SELECT/JOIN/WHERE หรือ relational schema ใน source นี้. เงื่อนไขค้นเป็น Tantivy query/scope/path lookup; อย่าสร้าง SQL ที่ไม่มีจริง.

| ที่เก็บ | Key/ข้อมูล | จุดอ่าน/เปลี่ยนข้อมูล |
|---|---|---|
| root/**/*.md | path เป็น key, filename เป็น title, body รวม frontmatter | vault/ops อ่าน; save atomic replace; CLI rename/delete; source of truth |
| configdir/registry.redb | vault name→absolute root | registry register/list/remove |
| .brain/graph.redb forward | source note key→raw target | graph.apply/remove และ indexer |
| .brain/graph.redb backward | raw target→source note key | backlinks, degree, broken/orphans |
| .brain/graph.redb titles | title→note keys | target resolution/ambiguity |
| .brain/graph.redb files/meta | path→mtime/hash; index_version | incremental/rebuild; mtime เท่าเดิมอาจ skip hash |
| .brain/tantivy | path STRING, title/body text และ stored content | replace document ตาม path, BM25+Thai tokenizer; rebuild จาก Markdown |
| optional vectors | note chunks/hash + embeddings | semantic/embed/vectors opt-in; ไม่ download model รอบนี้ |
| samong.toml/.samongignore | notes_dir/exclude/include/installed trust/search config | scope อ่าน; install ใช้ toml_edit รักษา comments |

Graph transaction กับ Tantivy/file write แยกกัน ไม่ใช่ transaction เดียวครอบทุก store. ดัชนีมีสำเนาข้อความ ต้องถือเป็นข้อมูล vault และสร้างใหม่ได้จาก Markdown.

## ความต่างระหว่างช่องทาง

MCP search default8 และ limit รวมทุก vault พร้อม rank รวม; REST/CLI all-vault อาจ concatenate ต่อ vault. Degree boost สูงสุด25% ที่12 links; lexical candidate pool3x/max100. Semantic ถ้าสร้าง feature ไว้ใช้ union RRF k60 และ default floor ยัง unset.

ตารางนี้เป็น static call map ไม่ใช่ trace จากการ execute ทุกเส้นทาง. รายละเอียดอยู่ในโน้ตโมดูลและ UI ที่เชื่อมด้านล่าง.

## ไฟล์ที่อ่าน

- web/src/App.tsx — บรรทัด 1–526
- web/src/api.ts — บรรทัด 1–195
- web/src/components/SearchPanel.tsx — บรรทัด 1–196
- src/server.rs — บรรทัด 1–1259
- src/mcp.rs — บรรทัด 1–856
- src/ops.rs — บรรทัด 1–703
- src/graph.rs — บรรทัด 1–609
- src/indexer.rs — บรรทัด 1–419
- src/search.rs — บรรทัด 1–1068
- src/registry.rs — บรรทัด 1–178
- src/scope.rs — บรรทัด 1–1163
- src/exploration.rs — บรรทัด 1–656

## ความเชื่อมโยง

- [[samong-ui-app]]
- [[samong-ui-editor]]
- [[samong-ui-tree]]
- [[samong-ui-graph]]
- [[samong-ui-health]]
- [[samong-module-vault]]
- [[samong-module-search]]
- [[samong-module-ops]]
- [[samong-module-exploration]]
- [[samong-project-unknowns]]

## ส่วนที่ยังไม่ทราบและข้อจำกัด

เป็นการวิเคราะห์ source แบบ static; ไม่ได้ยืนยันทุก branch ขณะรัน และไม่ถือว่าการสรุปครบไฟล์พิสูจน์พฤติกรรมครบทุก environment

## Source evidence

```json
{
  "version": 1,
  "sources": [
    {
      "path": "web/src/App.tsx",
      "hash": "acd0fc444a250efb120bb1023ba74bd723be5c70259a77d2820c7168b2d3d1e8",
      "start_line": 1,
      "end_line": 526
    },
    {
      "path": "web/src/api.ts",
      "hash": "0fb94d37c88a7a913ffdfaa49fedf70076efc69d0b3fbe9716425e14f9563d71",
      "start_line": 1,
      "end_line": 195
    },
    {
      "path": "web/src/components/SearchPanel.tsx",
      "hash": "a2cda4da17bd4631570693fcb0dc8e7a72b9c1246175e05682575ec69e72da9f",
      "start_line": 1,
      "end_line": 196
    },
    {
      "path": "src/server.rs",
      "hash": "a302c5e257ceb3e73b3451e379f351bd987c8e5398cce083d396a8f5d160c761",
      "start_line": 1,
      "end_line": 1259
    },
    {
      "path": "src/mcp.rs",
      "hash": "bb8aebcfdb65e7deaef653526ead4d7bcbfffee5834a5660a5cf7cb46ff35fea",
      "start_line": 1,
      "end_line": 856
    },
    {
      "path": "src/ops.rs",
      "hash": "26c80bdab5b5e559bfeac7cdceea78c783be4498ec981135dbaf878c61532633",
      "start_line": 1,
      "end_line": 703
    },
    {
      "path": "src/graph.rs",
      "hash": "c028d47e99e9f87f18334e7c741c522ec942a627d9f73b50661ab3e81cae5e65",
      "start_line": 1,
      "end_line": 609
    },
    {
      "path": "src/indexer.rs",
      "hash": "96db2856bb17c25c3b7e7896273cabf6a643514ace998e2bad9adc5360e99f72",
      "start_line": 1,
      "end_line": 419
    },
    {
      "path": "src/search.rs",
      "hash": "f09221e3fa2720c01a19541ff6ef37bb9dea5cb3b1586429a6cf99a7da7537a8",
      "start_line": 1,
      "end_line": 1068
    },
    {
      "path": "src/registry.rs",
      "hash": "9e22cac5101df1107ab1d7d3b34fb3aa896f23e256e738f931ace6ee50564721",
      "start_line": 1,
      "end_line": 178
    },
    {
      "path": "src/scope.rs",
      "hash": "f86a759d5f273aa884b2a6e223fce833ed1966baf2284ead2fa9965b83297af7",
      "start_line": 1,
      "end_line": 1163
    },
    {
      "path": "src/exploration.rs",
      "hash": "cb31ecf56dae2d419091d42e73d94067b2a516f38e8e25da8eb674e299acf851",
      "start_line": 1,
      "end_line": 656
    }
  ]
}
```
