# ตรวจ archive attribution และภาพที่ส่งมอบ

## 24 ธ.ค. 2026 · เตรียม 0.8.0

verify-stage.sh ปฏิเสธ archive ที่ขาด MIGRATION.md หรือคู่มือว่าง ตัวตรวจไอคอนใช้ get_flattened_data เมื่อ Pillow รองรับ

สำรวจ source ปัจจุบันผ่าน MCP วันที่ 28 พ.ย. 2026

changelog-section แยก released ## semver หยุดที่หัวข้อ ## ถัดไปและปฏิเสธว่าง/placeholder; --check ไม่ถือ Unreleased เป็น release. check-publish-tree ปฏิเสธ dirty source แล้วตรวจ cargo package list ว่า untracked มีเฉพาะ web/dist และต้องมี UI จริง. verify-stage ตรวจ 4 binaries, CLI กับ app ต้อง hash ต่าง, launcher/desktop และ embedded icon ต่อ OS. PE checker เดิน resource directory ตรวจ icon sizes; version strings เป็นรายงานไม่ได้เป็น required failure. Icon generator render full1024/small512 แล้ว resize LANCZOS (small <=24), เขียน PNG/ICO/ICNS; check ตรวจ dimensions/opacity/lime/container แต่ ICO มาจาก full master1024 จึงไม่ได้ใช้ small artwork เช่น PNG16. Social-card script รอ fonts, ตรวจ1280x640/size/meta paths; --check ใช้ขนาดไฟล์ต่างไม่เกิน10% ไม่ใช่ pixel equality. demo-vault เป็นข้อมูล payments จำลองและล้างปลายทางก่อนสร้าง; screenshots ต้องใช้ demo server ระบุ port และ Edge. รอบนี้อ่านอย่างเดียว ไม่เรียกสคริปต์ลบ/ส่งมอบ/เผยแพร่.

## ไฟล์ที่อ่าน

- packaging/changelog-section.py — บรรทัด 1–117
- packaging/check-publish-tree.sh — บรรทัด 1–74
- packaging/verify-stage.sh — บรรทัด 1–92
- packaging/icons/make-icons.py — บรรทัด 1–350
- packaging/icons/check-exe-icon.py — บรรทัด 1–148
- packaging/site/make-social-card.py — บรรทัด 1–240
- docs/demo-vault.sh — บรรทัด 1–139
- docs/screenshots.ps1 — บรรทัด 1–48

## ความเชื่อมโยง

- [[samong-delivery-ci]]
- [[samong-site-brand]]

## ส่วนที่ยังไม่ทราบและข้อจำกัด

เป็นการวิเคราะห์ source แบบ static; ไม่ได้ยืนยันทุก branch ขณะรัน และไม่ถือว่าการสรุปครบไฟล์พิสูจน์พฤติกรรมครบทุก environment
## Source evidence

```json
{
  "version": 1,
  "sources": [
    {
      "path": "packaging/changelog-section.py",
      "hash": "dfe1ecb88102de9df4d4645917758d55a415fb2a9ca8405e947224e2b604fbe4",
      "start_line": 1,
      "end_line": 117
    },
    {
      "path": "packaging/check-publish-tree.sh",
      "hash": "01b1d0c6cbb5e5fe9564b152817419907407301efbdf9c36c729a466b58bbdab",
      "start_line": 1,
      "end_line": 74
    },
    {
      "path": "packaging/verify-stage.sh",
      "hash": "ec3fe927d40e668fb2a740c8d779b579d2b9c3108e490976cf5c5a765b7b438f",
      "start_line": 1,
      "end_line": 92
    },
    {
      "path": "packaging/icons/make-icons.py",
      "hash": "65d56185c50c5dd1e4d549e452ca2f11738bed2887a00bb994925f37770f8c1a",
      "start_line": 1,
      "end_line": 350
    },
    {
      "path": "packaging/icons/check-exe-icon.py",
      "hash": "8d4374a7ec970fdf7c131aa70015655c3971444c7403a31f2ee8847265faa5e6",
      "start_line": 1,
      "end_line": 148
    },
    {
      "path": "packaging/site/make-social-card.py",
      "hash": "ba2a863abe99c4769064ce2bd26db4eac7635f5de7bc8aa5fc03fdf12ca0028e",
      "start_line": 1,
      "end_line": 240
    },
    {
      "path": "docs/demo-vault.sh",
      "hash": "799c362d1a77da0a8014e1cc6f01c00f91dcbbdd02098e2993cc348196032114",
      "start_line": 1,
      "end_line": 139
    },
    {
      "path": "docs/screenshots.ps1",
      "hash": "91e0bc765d40ffb5049579a4f9d5468a6ddccab193a0d76872677904025918bc",
      "start_line": 1,
      "end_line": 48
    }
  ]
}
```
