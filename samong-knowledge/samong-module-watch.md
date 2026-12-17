# เฝ้าดูไฟล์และ reindex — watch module

สำรวจ source ปัจจุบันผ่าน MCP วันที่ 28 พ.ย. 2026

## วงจร

run โหลด Scope และ reindex ก่อนสร้าง notify watcher รับ event ผ่าน mpsc is_relevant ใช้ scope.may_include; ดูด event burst ด้วย deadline300ms แล้ว reload scope ก่อน incremental reindex

watch_targets ใช้รายการจาก Scope: สมาชิกแรก non-recursive ที่เหลือ recursive ถ้ารายการเปลี่ยนหลัง reindex ที่มี indexed/removed จะ unwatchเก่าและ watchใหม่ Errors reindex แสดง stderr แล้วรอ event รอบถัดไป

## ขอบเขต

ไม่เก็บเนื้อหาเอง แต่เป็นตัวกระตุ้น indexer; .brain หรือ dependencyไม่ควร trigger Inline test ตรวจ event paths ตาม scope

จุดควรตรวจเพิ่ม: event ของ samong.toml/.gitignore ไม่ใช่ .md จึง may_include=false; การเปลี่ยน config อย่างเดียวอาจยังไม่ reload จนมี note event และ watcher ใช้ลำดับ targets index0 เป็นรากโดยสมมติรายการที่ Scopeส่งมา ไม่ได้ยืนยันครบทุกกรณี include root ที่เรียงก่อน root

## ไฟล์ที่อ่าน

- src/watch.rs — บรรทัด 1–156

## ความเชื่อมโยง

- [[samong-module-scope]]
- [[samong-module-indexer]]
- [[samong-module-server]]

## ส่วนที่ยังไม่ทราบและข้อจำกัด

เป็นการวิเคราะห์ source แบบ static; ไม่ได้ยืนยันทุก branch ขณะรัน และไม่ถือว่าการสรุปครบไฟล์พิสูจน์พฤติกรรมครบทุก environment
## Source evidence

```json
{
  "version": 1,
  "sources": [
    {
      "path": "src/watch.rs",
      "hash": "9b17522c425b2121fd1b3bec2eb166b1927f146035efc0b24e3d273302c70695",
      "start_line": 1,
      "end_line": 156
    }
  ]
}
```
