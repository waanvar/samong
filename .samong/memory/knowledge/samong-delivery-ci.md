# CI และเส้นทาง release

## P9.1

CI ตรวจไฟล์ข้อความต้นทางใน Git หลัง checkout ทั้งสามระบบ ต้องได้ LF และมี attribute กำหนด LF เพื่อให้ hash ของหลักฐานตรงกัน

## 24 ธ.ค. 2026 · เตรียม 0.8.0

CI ตรวจ MIGRATION.md ใน crate และ workflow ออกเวอร์ชันคัดลอกคู่มือเข้า archive ทุกระบบ ยังไม่ได้สร้าง tag

## 19 ธ.ค. 2026 · [[samong-p4-verification]]

เพิ่ม Windows และ macOS ใน CI พร้อม build เว็บก่อนทดสอบ Rust

## บันทึกก่อน P4

## 18 ธ.ค. 2026 · [[samong-p2-verification]]

CI รัน npm test สำหรับการบันทึกร่าง

## บันทึกก่อน P2

สำรวจ source ปัจจุบันผ่าน MCP วันที่ 28 พ.ย. 2026

CI แยก stable test/clippy/fmt, MSRV จาก Cargo.toml, semantic feature และ web Node 22. ขั้น package ตรวจ embedded assets, dictionary, legal files, dirty tree และ cargo publish dry-run แบบ locked. Audit ตรวจ Cargo.lock และ npm production; dev audit ไม่บล็อกเท่ากัน. Release ใช้ tag เป็น source สร้าง 5 targets, build web ก่อน Rust, stage 4 binaries และตรวจ archive ก่อน upload พร้อม SHA256. MCP registry ใช้ archive ที่ปล่อยจริง, Mac lipo, hash bundle, OIDC; winget/AUR มี token/key gate. tag-release ตรวจ version/changelog/tag แล้ว dispatch release เพราะ tag จาก GITHUB_TOKEN ไม่ trigger workflow ต่อเอง. สิ่งนี้เป็นคำสั่งใน workflow ไม่ใช่หลักฐานว่า remote release ล่าสุดสำเร็จ.

## ไฟล์ที่อ่าน

- .github/workflows/ci.yml — บรรทัด 1–466
- .github/workflows/release.yml — บรรทัด 1–538
- .github/workflows/audit.yml — บรรทัด 1–103
- .github/workflows/tag-release.yml — บรรทัด 1–76
- .cargo/audit.toml — บรรทัด 1–17

## ความเชื่อมโยง

- [[samong-entrypoints]]
- [[samong-delivery-mcpb]]
- [[samong-data-manifests]]

## ส่วนที่ยังไม่ทราบและข้อจำกัด

เป็นการวิเคราะห์ source แบบ static; ไม่ได้ยืนยันทุก branch ขณะรัน และไม่ถือว่าการสรุปครบไฟล์พิสูจน์พฤติกรรมครบทุก environment

## Source evidence

```json
{
  "version": 1,
  "sources": [
    {
      "path": ".github/workflows/ci.yml",
      "hash": "ecf2749eb656cd5fdafaae61df0262aabadb9fe059b48f402c887c57eaf6c636",
      "start_line": 1,
      "end_line": 466
    },
    {
      "path": ".github/workflows/release.yml",
      "hash": "a745c301c8ffd8e1438ec0fea1e62ed9c263b01e30e200ed25c01f89d05f7113",
      "start_line": 1,
      "end_line": 538
    },
    {
      "path": ".github/workflows/audit.yml",
      "hash": "29c6577674002d0707ab1f823847b79075e5de7b9c421d8cf21824040c0a7d81",
      "start_line": 1,
      "end_line": 103
    },
    {
      "path": ".github/workflows/tag-release.yml",
      "hash": "8c4ddddfa6a9ae5b0c7bed9dd47c7d87b941a3f4ae88c9b37a8d81f81ecaf0ac",
      "start_line": 1,
      "end_line": 76
    },
    {
      "path": ".cargo/audit.toml",
      "hash": "0f251b09161914ecef8b085e3dbdfd1d05ef2c826a8164b3859b2307d7750285",
      "start_line": 1,
      "end_line": 17
    }
  ]
}
```
