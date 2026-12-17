# คู่มือ ประวัติ และสถานะความรู้

สำรวจ source ปัจจุบันผ่าน MCP วันที่ 28 พ.ย. 2026

README เป็นคู่มือ product/install/CLI/API/architecture และข้อจำกัด semantic/unsigned; ยังระบุ MCP 6 tools ขณะที่ source ปัจจุบันมี9 และ CHANGELOG Unreleased เพิ่ม project exploration กับ responsive note opening จึงต้องแยก installed local build จาก released0.7.0. PLAN เป็น engineering log Phase0–32 ไม่ใช่คำสั่งงานใหม่หรือหลักฐาน runtime วันนี้: Markdown source → redb graph/Tantivy, path identity, scope/reference, hybrid RRF, publication/verification, launcher. CHANGELOG เรียงรุ่นย้อนกลับและบันทึก release withdrawn0.3.3, updater faultถึง0.3.5, MCP metadata0.3.7/8 และ security fixes0.7.0; ไม่ได้ทำ remote version/advisory audit รอบนี้. RELEASE-LESSONS เชื่อม defect กับ checks และแผนอนาคต: CIเขียวอาจไม่มี artifact/publish ที่ต้องการ; validate-server-json ที่เอกสารเรียกว่า whole schema เป็น subset ในโค้ดจริง. CONTRIBUTING กำหนด plain Markdown, visible failure, regression tests และไม่ทำ MCP delete/reference write/custom sync. docs/AI-AGENT อธิบาย agent เป็นผู้อ่าน ไม่ auto-start AI ตอนเพิ่มvault; survey/read/save หลายภาษาและหลักฐานhash/range เป็นวงจรข้ามsession พร้อม templates START/decision/handoff. ตัวอย่าง config/client เป็นคู่มือในrepo ไม่ได้ตรวจการรองรับของ third-party client วันนี้.

## ไฟล์ที่อ่าน

- CONTRIBUTING.md — บรรทัด 1–83
- README.md — บรรทัด 1–686
- CHANGELOG.md — บรรทัด 1–781
- PLAN.md — บรรทัด 1–1339
- docs/AI-AGENT.md — บรรทัด 1–355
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
      "hash": "f39cad4995833b75e6f3228581e54d0b17a30f01d3217d9d74db13c11634aa19",
      "start_line": 1,
      "end_line": 686
    },
    {
      "path": "CHANGELOG.md",
      "hash": "a11213c49f463f4ed1edb88768bb95d1d91c0ebc746324a123a3094c31955251",
      "start_line": 1,
      "end_line": 781
    },
    {
      "path": "PLAN.md",
      "hash": "789ecf6d63c56c37f38532a4cd29c6cad7548d85710f23f2cd4a1eb93e25336f",
      "start_line": 1,
      "end_line": 1339
    },
    {
      "path": "docs/AI-AGENT.md",
      "hash": "43dd0269322a61a6a3bd15af7ca727b9d471224327993182cecdacb536ad1553",
      "start_line": 1,
      "end_line": 355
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
