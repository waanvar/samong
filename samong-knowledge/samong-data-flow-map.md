# เมนู โมดูล และเส้นทางอ่านเขียนข้อมูล

สำรวจ source ปัจจุบันผ่าน MCP วันที่ 28 พ.ย. 2026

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

- web/src/App.tsx — บรรทัด 1–495
- web/src/api.ts — บรรทัด 1–189
- web/src/components/SearchPanel.tsx — บรรทัด 1–183
- src/server.rs — บรรทัด 1–1149
- src/mcp.rs — บรรทัด 1–779
- src/ops.rs — บรรทัด 1–638
- src/graph.rs — บรรทัด 1–576
- src/indexer.rs — บรรทัด 1–339
- src/search.rs — บรรทัด 1–827
- src/registry.rs — บรรทัด 1–176
- src/scope.rs — บรรทัด 1–1085
- src/exploration.rs — บรรทัด 1–492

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
      "hash": "69a57807a131f10e1a8ad6d0f7a54603e8c566d2b5446adadaab80351c40fc53",
      "start_line": 1,
      "end_line": 495
    },
    {
      "path": "web/src/api.ts",
      "hash": "3d6e290b82d46f270c32581cca0e092c333c1b7d3e0c0881162797552ac5e398",
      "start_line": 1,
      "end_line": 189
    },
    {
      "path": "web/src/components/SearchPanel.tsx",
      "hash": "fdf04dd725774b41618eff93384502b274462cd92c79644e92c9cec711805040",
      "start_line": 1,
      "end_line": 183
    },
    {
      "path": "src/server.rs",
      "hash": "277a276f4c2b2b09ba41ffa43ad75eb754f1bf59c959f216929f2b0693a2cca0",
      "start_line": 1,
      "end_line": 1149
    },
    {
      "path": "src/mcp.rs",
      "hash": "3d4d0b74ff72ce29258ef9de0f9bb94d745c174bffd46c98b014b3d48b9fa4d7",
      "start_line": 1,
      "end_line": 779
    },
    {
      "path": "src/ops.rs",
      "hash": "48fd1324565e48e3d596393fac5f3ce45a9067cf15d82788a45a0272f93e5d2d",
      "start_line": 1,
      "end_line": 638
    },
    {
      "path": "src/graph.rs",
      "hash": "85db00aea1b376db1bfe877bbbd82350caa4cf54ed931db2026c456806ec44aa",
      "start_line": 1,
      "end_line": 576
    },
    {
      "path": "src/indexer.rs",
      "hash": "8d65791838118dc2b1579f65f17c2e8c42628819291233816dfc15eb02a54410",
      "start_line": 1,
      "end_line": 339
    },
    {
      "path": "src/search.rs",
      "hash": "8c0fbb5f41ef1bd7ec477bb2728060e93faeff24ea62d6258c84777e49657e21",
      "start_line": 1,
      "end_line": 827
    },
    {
      "path": "src/registry.rs",
      "hash": "3746a87566d02f3ab7597aa458c94f54865265b0fd927bd56827d7bbd2ebe89f",
      "start_line": 1,
      "end_line": 176
    },
    {
      "path": "src/scope.rs",
      "hash": "b924a349592ba1c6585aba442b1634bef506046c4617de142bd69376ab02ed03",
      "start_line": 1,
      "end_line": 1085
    },
    {
      "path": "src/exploration.rs",
      "hash": "7245ca687e6574c66ee142795991d13e92a4935ad3ac6787c8e37b83f3fa8bd5",
      "start_line": 1,
      "end_line": 492
    }
  ]
}
```
