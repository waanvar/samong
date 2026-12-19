# CI และเส้นทาง release

## 19 ธ.ค. 2026 · [[samong-p4-verification]]

เพิ่ม Windows และ macOS ใน CI พร้อม build เว็บก่อนทดสอบ Rust

## บันทึกก่อน P4

## 18 ธ.ค. 2026 · [[samong-p2-verification]]

CI รัน npm test สำหรับการบันทึกร่าง

## บันทึกก่อน P2

สำรวจ source ปัจจุบันผ่าน MCP วันที่ 28 พ.ย. 2026

CI แยก stable test/clippy/fmt, MSRV จาก Cargo.toml, semantic feature และ web Node 22. ขั้น package ตรวจ embedded assets, dictionary, legal files, dirty tree และ cargo publish dry-run แบบ locked. Audit ตรวจ Cargo.lock และ npm production; dev audit ไม่บล็อกเท่ากัน. Release ใช้ tag เป็น source สร้าง 5 targets, build web ก่อน Rust, stage 4 binaries และตรวจ archive ก่อน upload พร้อม SHA256. MCP registry ใช้ archive ที่ปล่อยจริง, Mac lipo, hash bundle, OIDC; winget/AUR มี token/key gate. tag-release ตรวจ version/changelog/tag แล้ว dispatch release เพราะ tag จาก GITHUB_TOKEN ไม่ trigger workflow ต่อเอง. สิ่งนี้เป็นคำสั่งใน workflow ไม่ใช่หลักฐานว่า remote release ล่าสุดสำเร็จ.

## ไฟล์ที่อ่าน

- .github/workflows/ci.yml — บรรทัด 1–460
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
      "hash": "e1850b87fc029b2427bf969b243c0dc1470ffff07ac423425d7d8fa6301162da",
      "start_line": 1,
      "end_line": 460
    },
    {
      "path": ".github/workflows/release.yml",
      "hash": "0269e8e83f0c6e1c8480084516d56fdccb4c24ba2df2eb9fb213186969d38808",
      "start_line": 1,
      "end_line": 538
    },
    {
      "path": ".github/workflows/audit.yml",
      "hash": "4ac214fd70d821c0d5707572b5602bb463f8de8e0eab7ca69862a7ea015c9d9c",
      "start_line": 1,
      "end_line": 103
    },
    {
      "path": ".github/workflows/tag-release.yml",
      "hash": "548b3882f7951929c7fd0981ce42e9e65c67bda3f68f53eaa85b512df34e69fd",
      "start_line": 1,
      "end_line": 76
    },
    {
      "path": ".cargo/audit.toml",
      "hash": "06bd0f982c55a6d754cce032a61f3f2f019c9e278b98e64c08ab7cfc13cf49d2",
      "start_line": 1,
      "end_line": 17
    }
  ]
}
```
