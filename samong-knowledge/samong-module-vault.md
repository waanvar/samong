# ตัวตนโน้ตและ wikilink — vault module

สำรวจ source ปัจจุบันผ่าน MCP วันที่ 28 พ.ย. 2026

## หน้าที่และกฎ

Note ใช้ key เป็น path เทียบ vault root โดยใช้ / ทุก OS; title มาจากชื่อไฟล์และซ้ำได้ reference บอกว่าเป็นโน้ต dependency ที่อ่านอย่างเดียว list_notes โหลด Scope แล้วจัดลำดับ title/key

parse_wikilinks รองรับ target และ alias แต่ไม่ข้ามบรรทัด เพื่อไม่ให้ตัวอย่าง [[ ที่ไม่ปิดกลืนเนื้อหาอื่น split_cross_vault แยก prefix/title เท่านั้น ผู้เรียกต้องตรวจ prefix กับ Registry

find_notes คืนทุก path ของ title; find_note เลือกตัวแรกอย่าง deterministic จึงยังมีความกำกวมเมื่อชื่อซ้ำ rewrite_wikilinks escape regex และเก็บ alias; create_note สร้าง Markdown ด้วย fs::write หลังตรวจว่าไฟล์ไม่มี (ไม่ได้ใช้ atomic writer ของ ops)

## เส้นทางข้อมูล

Scope.notes → list_notes_in → Note(key/title/reference) → indexer → graph/search; การ parse และ rewrite ใช้ในการ rename จาก CLI ส่วน MCP/REST อ้างโน้ตด้วย path

Inline tests ครอบคลุมชื่อซ้ำ, slash ข้าม OS, scope, alias, regex metacharacter และ link ที่ไม่ควรข้ามบรรทัด

## ไฟล์ที่อ่าน

- src/vault.rs — บรรทัด 1–394

## ความเชื่อมโยง

- [[samong-module-scope]]
- [[samong-module-indexer]]
- [[samong-module-graph]]
- [[samong-module-ops]]

## ส่วนที่ยังไม่ทราบและข้อจำกัด

เป็นการวิเคราะห์ source แบบ static; ไม่ได้ยืนยันทุก branch ขณะรัน และไม่ถือว่าการสรุปครบไฟล์พิสูจน์พฤติกรรมครบทุก environment
## Source evidence

```json
{
  "version": 1,
  "sources": [
    {
      "path": "src/vault.rs",
      "hash": "436c9699a39fcb661af7bf650a3b7112c9c033ac1ebf16ac113341ace42d34d2",
      "start_line": 1,
      "end_line": 394
    }
  ]
}
```
