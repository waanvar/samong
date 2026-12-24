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
      "hash": "86700485ee51d29d684eea70924c8f71b466dd40cc47a60bceceb5f95d50322b",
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
      "hash": "5ea37f66ce20beac11a1de8c586e356d79293b486706e7a62a21f79aa17771bd",
      "start_line": 1,
      "end_line": 350
    },
    {
      "path": "packaging/icons/check-exe-icon.py",
      "hash": "38e68c82ee48a914ea1b057fae0c73fbbdd3afe1b44555c6f16ca4aa1e2c6adb",
      "start_line": 1,
      "end_line": 148
    },
    {
      "path": "packaging/site/make-social-card.py",
      "hash": "e53d21aa2d82196ee7ba8588537357319c0707348081e78d5432b519ef53f5bb",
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
      "hash": "a89c5fc030d9adb11b2b8f35607494fafcbb52983818f19a5eb84b2f28c44b32",
      "start_line": 1,
      "end_line": 48
    }
  ]
}
```
