# ทะเบียน vault — registry module

## ตรวจโค้ดวันที่ 17 ธ.ค. 2026

- Registry::add ตรวจชื่อและ path แล้วเตรียมที่เก็บก่อนลงทะเบียน ไม่ย้าย vault เดิมอัตโนมัติ

## บันทึกเดิมวันที่ 28 พ.ย. 2026

## ที่เก็บและ transaction

Registry เก็บ name → canonical root path ในตาราง redb ชื่อ vaults ภายใน registry.redb ค่าเริ่มต้น ~/.config/samong และใช้ SAMONG_CONFIG_DIR เพื่อแยก environment

add ตรวจชื่อไม่ว่าง/ไม่มี slash, canonicalize, directory และชื่อซ้ำ ก่อน begin_write → insert → commit; remove ลบแค่ทะเบียนและคืน bool ไม่ลบ vault บน disk get/list เริ่ม read transaction และคืนว่างเมื่อยังไม่มีตาราง list เรียงชื่อ ส่วน name_of canonicalize path แล้วค้นทะเบียน

## ผู้เรียกและผลกระทบ

CLI vault add/remove, server endpoints และ MCP resolve_vault ใช้ทะเบียนเดียวตาม environment; cross-vault links อาศัยรายการนี้ จึงอย่าคิดว่า samong.toml อย่างเดียวลงทะเบียน vault บนเครื่องใหม่ให้แล้ว

เทสต์ของการสำรวจรอบนี้ใช้ทะเบียนแยก ไม่แก้ทะเบียนจริงของผู้ใช้

## ไฟล์ที่อ่าน

- src/registry.rs — บรรทัด 1–177

## ความเชื่อมโยง

- [[samong-module-vault]]
- [[samong-module-cli]]
- [[samong-module-server]]
- [[samong-module-mcp]]

## ส่วนที่ยังไม่ทราบและข้อจำกัด

เป็นการวิเคราะห์ source แบบ static; ไม่ได้ยืนยันทุก branch ขณะรัน และไม่ถือว่าการสรุปครบไฟล์พิสูจน์พฤติกรรมครบทุก environment

## Source evidence

```json
{
  "version": 1,
  "sources": [
    {
      "path": "src/registry.rs",
      "hash": "e280bb51dcde7ee2df4decd097e34d9909f0666297b8d32b3cdd2d06815a8612",
      "start_line": 1,
      "end_line": 177
    }
  ]
}
```
