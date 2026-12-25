# สร้างและอัปเดตดัชนี — indexer module

## 18 ธ.ค. 2026 · [[samong-p3-verification]]

INDEX_VERSION เป็น 5 เพื่อสร้างดัชนีใหม่สำหรับการค้นหลายภาษา

## บันทึกก่อน P3

## 18 ธ.ค. 2026 · [[samong-p2-verification]]

ตรวจ hash แม้ mtime เท่าเดิม และสร้างดัชนีใหม่เมื่อรอบก่อนค้าง

## บันทึกก่อน P2

สำรวจ source ปัจจุบันผ่าน MCP วันที่ 28 พ.ย. 2026

## เส้นทางข้อมูล

reindex → Scope.load → vault.list_notes_in → Graph.open → ตรวจ INDEX_VERSION=3 หาก force หรือ version ไม่ตรง อ่าน Markdown ทั้งหมด สร้าง NoteUpdate(key/title/targets/mtime/hash) และ IndexedNote(key/title/body) แล้ว graph.rebuild, search.rebuild, graph.set_index_version

โหมด incremental เอา stored_files ออกจาก map เมื่อพบ key ปัจจุบัน ถ้า mtime ไม่เปลี่ยนข้ามการอ่าน ถ้า mtime เปลี่ยนแต่ BLAKE3 เท่าเดิมอัปเดต metadata และ untouched โดยไม่สร้าง search document ใหม่ เนื้อหาเปลี่ยนจึงส่ง bodies/update; keys ที่เหลือคือไฟล์หาย ส่ง removals ไป graph/search

## การอ่านเขียนและข้อจำกัด

ต้นฉบับคือ Markdown; .brain เป็น derived data รายงาน indexed/removed/full/upgraded/untouched และ missing includes ทุกครั้ง graph กับ search ถูกเขียนคนละขั้น ไม่ได้เป็น transaction เดียวร่วมกัน

mtime ที่เท่าเดิมทำให้ไม่ตรวจ hash ในรอบนั้น จึงไม่ควรอ้างว่าตรวจเนื้อหาทุกไฟล์ทุกครั้ง Inline tests มีไฟล์เปลี่ยน/ลบ, touch ไม่เปลี่ยน bytes, ชื่อซ้ำ และไฟล์นอก scope

## ไฟล์ที่อ่าน

- src/indexer.rs — บรรทัด 1–419

## ความเชื่อมโยง

- [[samong-module-vault]]
- [[samong-module-scope]]
- [[samong-module-graph]]
- [[samong-module-search]]
- [[samong-module-watch]]

## ส่วนที่ยังไม่ทราบและข้อจำกัด

เป็นการวิเคราะห์ source แบบ static; ไม่ได้ยืนยันทุก branch ขณะรัน และไม่ถือว่าการสรุปครบไฟล์พิสูจน์พฤติกรรมครบทุก environment

## Source evidence

```json
{
  "version": 1,
  "sources": [
    {
      "path": "src/indexer.rs",
      "hash": "96db2856bb17c25c3b7e7896273cabf6a643514ace998e2bad9adc5360e99f72",
      "start_line": 1,
      "end_line": 419
    }
  ]
}
```
