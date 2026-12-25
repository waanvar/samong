# คู่มือ ประวัติ และสถานะความรู้

## 24 ธ.ค. 2026 · เตรียม 0.8.0

CHANGELOG มีหัวข้อ 0.8.0 สำหรับตัวดึง release notes และ README ลิงก์คู่มือย้ายและกู้คืนใน MIGRATION.md

## 19 ธ.ค. 2026 · [[samong-p4-verification]]

แก้ขอบเขต updater และ WinGet พร้อมขั้นตอนสำรองและกู้คืน vault • บันทึกการเปลี่ยน updater และ dependency ใน Unreleased

## บันทึกก่อน P4

## 18 ธ.ค. 2026 · [[samong-p3-verification]]

P3 อยู่ใน Unreleased • เพิ่มขอบเขตการตรวจ secret และการตรวจแหล่งข้อมูล

## บันทึกก่อน P3

## 18 ธ.ค. 2026 · [[samong-p2-verification]]

เพิ่มขั้นตอน trust สำหรับ Homebrew • งาน P2 อยู่ใน Unreleased

## บันทึกก่อน P2

## ตรวจโค้ดวันที่ 17 ธ.ค. 2026

- เอกสารอธิบายการย้ายด้วย migrate --dry-run ก่อน migrate และการเก็บต้นฉบับใน .samong/backup
- งานสำรวจโครงการ การค้นไทย การเปิดโน้ต และการย้าย layout อยู่ใน Unreleased
- ให้เลือกปลายทางจาก knowledge_directory และใช้ survey ตรวจความสดของหลักฐานก่อนใช้คำตอบ

## บันทึกเดิมวันที่ 28 พ.ย. 2026

README เป็นคู่มือ product/install/CLI/API/architecture และข้อจำกัด semantic/unsigned; ยังระบุ MCP 6 tools ขณะที่ source ปัจจุบันมี9 และ CHANGELOG Unreleased เพิ่ม project exploration กับ responsive note opening จึงต้องแยก installed local build จาก released0.7.0. PLAN เป็น engineering log Phase0–32 ไม่ใช่คำสั่งงานใหม่หรือหลักฐาน runtime วันนี้: Markdown source → redb graph/Tantivy, path identity, scope/reference, hybrid RRF, publication/verification, launcher. CHANGELOG เรียงรุ่นย้อนกลับและบันทึก release withdrawn0.3.3, updater faultถึง0.3.5, MCP metadata0.3.7/8 และ security fixes0.7.0; ไม่ได้ทำ remote version/advisory audit รอบนี้. RELEASE-LESSONS เชื่อม defect กับ checks และแผนอนาคต: CIเขียวอาจไม่มี artifact/publish ที่ต้องการ; validate-server-json ที่เอกสารเรียกว่า whole schema เป็น subset ในโค้ดจริง. CONTRIBUTING กำหนด plain Markdown, visible failure, regression tests และไม่ทำ MCP delete/reference write/custom sync. docs/AI-AGENT อธิบาย agent เป็นผู้อ่าน ไม่ auto-start AI ตอนเพิ่มvault; survey/read/save หลายภาษาและหลักฐานhash/range เป็นวงจรข้ามsession พร้อม templates START/decision/handoff. ตัวอย่าง config/client เป็นคู่มือในrepo ไม่ได้ตรวจการรองรับของ third-party client วันนี้.

## ไฟล์ที่อ่าน

- CONTRIBUTING.md — บรรทัด 1–83
- README.md — บรรทัด 1–760
- CHANGELOG.md — บรรทัด 1–844
- PLAN.md — บรรทัด 1–1339
- docs/AI-AGENT.md — บรรทัด 1–383
- docs/RELEASE-LESSONS.md — บรรทัด 1–243

## ความเชื่อมโยง

- [[samong-project-discovery]]
- [[samong-module-cli]]
- [[samong-delivery-ci]]
- [[samong-memory-status]]

## ส่วนที่ยังไม่ทราบและข้อจำกัด

เป็นการวิเคราะห์ source แบบ static; ไม่ได้ยืนยันทุก branch ขณะรัน และไม่ถือว่าการสรุปครบไฟล์พิสูจน์พฤติกรรมครบทุก environment

## Source evidence

```json
{
  "version": 1,
  "sources": [
    {
      "path": "CONTRIBUTING.md",
      "hash": "72906de61b14d7616713af5b93d04b0832bf04c2b03292a13fdb2344192a956f",
      "start_line": 1,
      "end_line": 83
    },
    {
      "path": "README.md",
      "hash": "8ad9efbcc4c58438c4ce7fe89e2b8218dddf2e5939e68f03f21830d1635f6360",
      "start_line": 1,
      "end_line": 760
    },
    {
      "path": "CHANGELOG.md",
      "hash": "6e724e5e4ef2b35716ddfaccfb6543401220977a13d24a0fc53f8fa3216cc3dc",
      "start_line": 1,
      "end_line": 844
    },
    {
      "path": "PLAN.md",
      "hash": "79c15677abda7120993f657c526231abc4ff82936d7b0c0757a36826f7d76925",
      "start_line": 1,
      "end_line": 1339
    },
    {
      "path": "docs/AI-AGENT.md",
      "hash": "3ac105eab6ccde0daf5717fdd7c13d8e925882b90262e9e81d53d0ab7b449e14",
      "start_line": 1,
      "end_line": 383
    },
    {
      "path": "docs/RELEASE-LESSONS.md",
      "hash": "c21797d407ddffd7290ef36777737f38c9dcc01b335561964893ad98f108374c",
      "start_line": 1,
      "end_line": 243
    }
  ]
}
```
