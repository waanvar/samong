# Samong: แผนที่โครงการครบตามขอบเขต MCP

## 19 ธ.ค. 2026 · [[samong-p4-verification]]

ใช้ Tantivy 0.27 และคง Rust 1.88 • เพิ่มบันทึก P4

## บันทึกก่อน P4

## 18 ธ.ค. 2026 · [[samong-p3-verification]]

เพิ่มโมดูล guidance • ตรวจหลักฐานในผลค้นโดยสำรวจหนึ่งรอบและอ่านไฟล์ต้นทางที่อ้างถึง • MCP เตือนสถานะและหลักฐานในผลค้น พร้อมปฏิเสธการบันทึก credential ที่ตรวจพบ • REST ส่งคำเตือนและ missing_paths พร้อมเชื่อมกราฟข้าม vault ไปที่ไฟล์ • CLI แสดงสถานะโน้ตและไฟล์ที่หาไม่พบ กราฟคงโฟลเดอร์ต้นทาง • ใช้ชื่อ vault ร่วมกับ path ในกราฟรวม • เพิ่มชนิดข้อมูลสถานะ แหล่งข้อมูลและไฟล์ที่หาย • เพิ่มบันทึกตรวจสอบ P3

## บันทึกก่อน P3

## 18 ธ.ค. 2026 · [[samong-p2-verification]]

read_note ตาม section ไม่ส่ง base_hash • รองรับ conditional PUT และเริ่ม watcher เมื่อเพิ่ม vault ผ่าน API • เมื่อบันทึกล้มเหลวจะเก็บร่างและหยุดการเปลี่ยนโน้ตหรือ vault • ส่งเงื่อนไขการเขียนด้วย HTTP headers • รวมสามสาขาใน codex/storage-handoff แล้ว ยังไม่ release หรือย้ายข้อมูลจริง

## บันทึกก่อน P2

## ตรวจโค้ดวันที่ 17 ธ.ค. 2026

ตรวจสำเนาโครงการด้วย MCP พบ 180 ไฟล์ อ่านได้ 158 ไฟล์ รวม 39881 บรรทัด อีก 22 ไฟล์อยู่นอกขอบเขตการอ่านข้อความ โดย pkg.txt ถูกตัดออกตาม .gitignore ดู [[samong-module-storage]] และ [[samong-coverage-files-2]] สำหรับงานย้ายข้อมูล

## บันทึกเดิมวันที่ 28 พ.ย. 2026

อ่าน Samong ต่อจาก checkpoint และบันทึก source ปัจจุบันครบทุกไฟล์ที่ MCP อ่านได้ วันที่28พ.ย.2026: 156/156, pending0; อีก23ไฟล์อ่านไม่ได้ตามขอบเขตที่รายงาน. แต่ละโน้ตมี path/hash/ช่วงบรรทัดใน Source evidence ไม่ใช้ .brain เป็น checkpoint ถาวร.

## เริ่มจากคำถามงาน

- เมนูนี้ทำอะไร ส่งค่าไปไหน อ่าน/เขียนอะไร → [[samong-data-flow-map]]
- จะเปลี่ยนโมดูลไหน ต้องระวังอะไร → โน้ตโมดูลในรายการด้านล่างและ [[samong-project-unknowns]]
- จะสำรวจต่อหลังโค้ดเปลี่ยน → [[samong-module-exploration]] และ [[samong-project-discovery]]
- เชื่อcoverageได้แค่ไหน ไฟล์ไหนข้าม → [[samong-coverage-report]]
- เหตุผลและงานค้างจากคนก่อน → [[samong-memory-status]] และ notes/START.md

## ภาพรวม

Rust library เป็นแกนร่วม CLI, MCP stdio และ HTTP localhost; samong-app เป็นlauncher. React/TypeScript ใช้ REST/WebSocket เดียวกันและฝังweb/distเข้าbinaryตอนcompile. Python/shell/PowerShell/YAMLทำpackaging/CI/demo. publicsiteเป็นHTML/CSS/JSstatic ไม่ใช่หน้าvaultจริง.

Markdown เป็น source of truth, redb/Tantivy เป็น derived indexes; registry แยก vault name→root. ไม่มีSQL backend. AIภายนอกอ่านsourceและเขียนความรู้ผ่านMCP; Samongไม่เรียกAIเอง. multi-language คืออ่านUTF8ไม่จำกัดextension แล้วagentวิเคราะห์; ไม่ใช่compiler/parserครบทุกภาษา.

## แผนที่โมดูลทั้งหมด

| กลุ่ม | หน้าที่และลำดับเรียก |
|---|---|
| entrypoints/app/cli/server/mcp | เริ่มprocess เลือกroot รับcommand/request/tool แล้วเรียกแกนร่วม |
| vault/ops/scope/provenance | identity/path, read/write guards, scope/reference, attribution |
| indexer/graph/search/thai/watch | เดินnotes → incrementalhash/mtime → graph+search → tokenizer/ranking; filesystemupdates |
| exploration | survey/read/source evidence → searchableknowledge → resumecurrenthash |
| semantic/vectors/eval | opt-in embeddings/chunks/storage + question-set evaluation |
| git/install/verify/update | installedreferencevault trust/git; binaryupdaterแยกจากvaultupdate |

## เมนูและส่วนหน้าจอ

Appควบคุมvault/search/note/editor/reader/dialog/theme/lang/quit. SearchPanelรับคำและผลค้น; NoteTreeจัดpathfolders; GraphCanvasแสดงnodes/edges/filter/layout; DetailPanelแสดงlinks/provenance; Editorแก้Markdownและautocomplete; VaultHealthรายงานscope. api.tsคือrequestcontract; ws.tsrefresh; markdown.tsrender/sanitize; i18n/styles/fontsกำหนดภาษาและdesign.

## ชุดทดสอบ เอกสาร และส่งมอบ

โน้ตtestsเก็บassertions/fixturesที่อ่านจากsource ไม่อ้างว่าทุกtestถูกรันใหม่ในรอบนี้. Docs/historyแยกreleased/unreleased/proposal; CI/packageเป็นกระบวนการตามsourceไม่ใช่การยืนยันremoteล่าสุด. Lockfilesอ่านครบเชิงโครงสร้างแต่ไม่auditdependency sourceทั้งหมด. Brand/legalเก็บตามข้อความในrepo.

## แนวทาง session ถัดไป

อ่านSTARTและdecisions → surveyใหม่ก่อนพึ่งcoverage → ถ้าไฟล์เปลี่ยนตามstale_notesไปตรวจโน้ตเดิมและอ่านrangeใหม่ → save_project_knowledgeพร้อมhashปัจจุบันและlinkโมดูล/menu/dataflow → surveyให้pendingที่ต้องทำหมด. อย่าแก้Source evidenceเองเพื่อเปลี่ยนสถานะ. ก่อนแก้โค้ดให้ตรวจข้อที่ยังไม่ทราบและรันchecksตามAGENTS.

## ดัชนีความรู้รายส่วน

- [[samong-coverage-files-1]] — บัญชี source/hash/หลักฐานส่วน1
- [[samong-coverage-files-2]] — บัญชี source/hash/หลักฐานส่วน2

- [[samong-module-vault]] — ตัวตนโน้ตและ wikilink — vault module
- [[samong-module-registry]] — ทะเบียน vault — registry module
- [[samong-module-provenance]] — ที่มาและใบอนุญาตของโน้ตอ้างอิง — provenance module
- [[samong-module-indexer]] — สร้างและอัปเดตดัชนี — indexer module
- [[samong-module-graph]] — ตารางกราฟและ backlinks — graph module
- [[samong-module-scope]] — ขอบเขตโน้ตและ dependency reference — scope module
- [[samong-module-search]] — ดัชนีข้อความและอันดับคำค้น — search module
- [[samong-module-ops]] — ปฏิบัติการร่วมของ CLI เว็บ และ AI — ops module
- [[samong-module-thai]] — ตัดคำไทยและข้อจำกัดภาษาอื่น — thai tokenizer
- [[samong-module-watch]] — เฝ้าดูไฟล์และ reindex — watch module
- [[samong-module-git]] — ตัวเรียก git ภายนอก — git module
- [[samong-module-install]] — ติดตั้งและอัปเดต reference vault — install module
- [[samong-module-verify]] — ตรวจลายเซ็นและ pin ผู้เผยแพร่ — verify module
- [[samong-module-update]] — อัปเดต executable จาก release — update module
- [[samong-module-app]] — เปิดโปรแกรมครั้งแรกและเลือก port — app module
- [[samong-module-mcp]] — เครื่องมือ AI ผ่าน stdio — MCP module
- [[samong-module-server]] — HTTP API, WebSocket และตัวเสิร์ฟเว็บ — server module
- [[samong-module-cli]] — คำสั่งผู้ใช้และเงื่อนไขงาน — CLI module
- [[samong-module-semantic]] — Embedding แบบเลือกเปิด — semantic module
- [[samong-module-vectors]] — ที่เก็บเวกเตอร์และ cosine — vectors module
- [[samong-module-eval]] — วัดคุณภาพการค้นและคำถามที่ไม่มีคำตอบ — eval module
- [[samong-entrypoints]] — สี่ executable และ build pipeline — entry points
- [[samong-ui-app]] — เมนูหลักและสถานะหน้าจอ — App.tsx
- [[samong-ui-editor]] — แผงอ่าน แก้ไข และ wikilink — Editor และ DetailPanel
- [[samong-ui-tree]] — รายการโน้ตและโฟลเดอร์ — NoteTree
- [[samong-ui-graph]] — แผนที่ความรู้และการเลือกโน้ต — GraphCanvas
- [[samong-ui-health]] — เมนูสภาพ vault — VaultHealth
- [[samong-ui-support]] — Markdown ภาษา สัญลักษณ์ และ WebSocket — UI support
- [[samong-ui-design-build]] — ภาษา ธีม token และการ build เว็บ — UI foundations
- [[samong-tests-design]] — เทสต์ที่ผูกเอกสาร ดีไซน์ และ manifest กับโค้ด
- [[samong-tests-search]] — เทสต์การค้น ภาษาไทย อันดับ และคำตอบที่ไม่ควรมี
- [[samong-tests-data]] — เทสต์วงจรโน้ต ขอบเขต และลิงก์ข้าม vault
- [[samong-tests-delivery]] — เทสต์แบ่งปัน ติดตั้ง ลายเซ็น และ launcher
- [[samong-tests-mcp]] — เทสต์ REST MCP และ checkpoint ข้าม process
- [[samong-delivery-ci]] — CI และเส้นทาง release
- [[samong-dev-setup]] — สภาพแวดล้อมพัฒนาและสัญญาการทำงาน
- [[samong-delivery-mcpb]] — MCP bundle และ registry metadata
- [[samong-delivery-platforms]] — แพ็กเกจ Windows Linux และ macOS
- [[samong-delivery-verification]] — ตรวจ archive attribution และภาพที่ส่งมอบ
- [[samong-docs-history]] — คู่มือ ประวัติ และสถานะความรู้
- [[samong-docs-design-eval]] — สัญญาดีไซน์และการวัดคุณภาพค้น
- [[samong-memory-status]] — การตัดสินใจ งานส่งต่อ และข้อมูลที่อาจล้าสมัย
- [[samong-governance-licenses]] — การรายงานปัญหาและขอบเขตสิทธิ์ไฟล์
- [[samong-site-brand]] — เว็บไซต์ public กับแบรนด์และ assets
- [[samong-data-manifests]] — ขอบเขต build และ dependency ที่ล็อกไว้
- [[samong-memory-entry]] — START และทางเข้าองค์ความรู้ข้าม session
- [[samong-module-exploration]] — สำรวจ source และ checkpoint แบบ Markdown
- [[samong-data-flow-map]] — เมนู โมดูล และเส้นทางอ่านเขียนข้อมูล
- [[samong-project-unknowns]] — สิ่งที่ยังไม่ทราบและพฤติกรรมที่ต้องยืนยัน

## ไฟล์ที่อ่าน

- src/lib.rs — บรรทัด 1–34
- src/exploration.rs — บรรทัด 1–656
- src/mcp.rs — บรรทัด 1–856
- src/server.rs — บรรทัด 1–1259
- src/cli.rs — บรรทัด 1–1613
- web/src/App.tsx — บรรทัด 1–526
- web/src/api.ts — บรรทัด 1–195
- Cargo.toml — บรรทัด 1–133
- notes/START.md — บรรทัด 1–70

## ความเชื่อมโยง

- [[samong-data-flow-map]]
- [[samong-project-unknowns]]
- [[samong-coverage-report]]

## ส่วนที่ยังไม่ทราบและข้อจำกัด

เป็นการวิเคราะห์ source แบบ static; ไม่ได้ยืนยันทุก branch ขณะรัน และไม่ถือว่าการสรุปครบไฟล์พิสูจน์พฤติกรรมครบทุก environment

## Source evidence

```json
{
  "version": 1,
  "sources": [
    {
      "path": "src/lib.rs",
      "hash": "a7a5c7572e45ad0694912cf440cc41c1a0d9b426d60c30412ed71278c6c78e16",
      "start_line": 1,
      "end_line": 34
    },
    {
      "path": "src/exploration.rs",
      "hash": "cb31ecf56dae2d419091d42e73d94067b2a516f38e8e25da8eb674e299acf851",
      "start_line": 1,
      "end_line": 656
    },
    {
      "path": "src/mcp.rs",
      "hash": "bb8aebcfdb65e7deaef653526ead4d7bcbfffee5834a5660a5cf7cb46ff35fea",
      "start_line": 1,
      "end_line": 856
    },
    {
      "path": "src/server.rs",
      "hash": "a302c5e257ceb3e73b3451e379f351bd987c8e5398cce083d396a8f5d160c761",
      "start_line": 1,
      "end_line": 1259
    },
    {
      "path": "src/cli.rs",
      "hash": "bfcfb863feb1861749ca6fe251e2e9bc55eff423a383f493028af59d89fbc38d",
      "start_line": 1,
      "end_line": 1613
    },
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
      "path": "Cargo.toml",
      "hash": "f964e848b7be8193fbaf7df1fdfb45173da19850c23c79b6a21a8fcd3aaeefde",
      "start_line": 1,
      "end_line": 133
    },
    {
      "path": "notes/START.md",
      "hash": "d75df43d1fd3e1785ab7071f234ee5ace7ed8daae1e96898ba5a5fb05dff93ee",
      "start_line": 1,
      "end_line": 70
    }
  ]
}
```
