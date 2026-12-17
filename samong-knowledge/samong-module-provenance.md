# ที่มาและใบอนุญาตของโน้ตอ้างอิง — provenance module

สำรวจ source ปัจจุบันผ่าน MCP วันที่ 28 พ.ย. 2026

## หน้าที่

Sources.for_scope อ่าน manifest ของ include root ที่มีอยู่ สร้าง Source(root/name/license/version) เพียงครั้งต่อชุดผลค้น ชื่อสำรองใช้ชื่อ directory เมื่อ manifest อ่านไม่ได้หรือผิดรูปแบบ (ตั้งใจ fallback เพราะผู้อ่านแก้ต้นทางไม่ได้)

entries เรียง prefix ยาวก่อน เพื่อให้ nested include ชนะ source.of เปรียบเทียบขอบ path separator ไม่ใช่ string prefix ล้วน ป้องกัน vendor/handbook-notes ถูกนับเป็น vendor/handbook

Source.label แสดงชื่อและ license หรือ licence not stated; นี่เป็นข้อมูลผู้เผยแพร่ประกาศ ไม่ใช่การยืนยันสิทธิ์การใช้งานทางกฎหมาย ผู้เรียกส่ง source แนบ search/read API แล้วเว็บแสดง SourceBadge

Inline tests ตรวจ attribution, โน้ตเจ้าของไม่มี source, manifest fallback และ prefix ชื่อคล้ายกัน

## ไฟล์ที่อ่าน

- src/provenance.rs — บรรทัด 1–181

## ความเชื่อมโยง

- [[samong-module-scope]]
- [[samong-module-search]]
- [[samong-module-server]]
- [[samong-ui-support]]

## ส่วนที่ยังไม่ทราบและข้อจำกัด

เป็นการวิเคราะห์ source แบบ static; ไม่ได้ยืนยันทุก branch ขณะรัน และไม่ถือว่าการสรุปครบไฟล์พิสูจน์พฤติกรรมครบทุก environment
## Source evidence

```json
{
  "version": 1,
  "sources": [
    {
      "path": "src/provenance.rs",
      "hash": "d5cb552752b9e07b00201e40e22c4da9bc0b44ab65a8bb26902d33b279b9b9d3",
      "start_line": 1,
      "end_line": 181
    }
  ]
}
```
