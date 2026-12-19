# คู่มือ ประวัติ และสถานะความรู้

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
- README.md — บรรทัด 1–755
- CHANGELOG.md — บรรทัด 1–822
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
      "hash": "3a5c8d4ff0b88a3cc4bc4a38281d727da9d58224b70618f59c914f0396fa9ee3",
      "start_line": 1,
      "end_line": 83
    },
    {
      "path": "README.md",
      "hash": "7a928826791b3bf2bc2ab066dc32ccc48e2fc4360bf38d542aa4d3d55e3294ac",
      "start_line": 1,
      "end_line": 755
    },
    {
      "path": "CHANGELOG.md",
      "hash": "2cda5b032c3d6dc090ffcf82466d9d52365557a515a9231c5d72d3a08352689e",
      "start_line": 1,
      "end_line": 822
    },
    {
      "path": "PLAN.md",
      "hash": "789ecf6d63c56c37f38532a4cd29c6cad7548d85710f23f2cd4a1eb93e25336f",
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
      "hash": "5a23a117beb9af0c9a24ae7e8744660cfb952884fa3ee07e2d76560b7e6d4ebf",
      "start_line": 1,
      "end_line": 243
    }
  ]
}
```
