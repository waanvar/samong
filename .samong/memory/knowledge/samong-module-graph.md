# ตารางกราฟและ backlinks — graph module

## 18 ธ.ค. 2026 · [[samong-p2-verification]]

graph เก็บ hash พจนานุกรมต่อ vault

## บันทึกก่อน P2

## ตรวจโค้ดวันที่ 17 ธ.ค. 2026

- Graph::open เตรียม layout ก่อนเปิด graph.redb ใน .samong/index หรือ .brain ของ vault เดิม

## บันทึกเดิมวันที่ 28 พ.ย. 2026

## Schema ของ redb ที่ตรวจพบ

ไฟล์ .brain/graph.redb มี multimap forward: note key → raw target, backward: raw target → source key, titles: title → keys; table files: key → (mtime nanoseconds, content hash); meta เก็บ index_version ตาราง mtimes เก่าใช้เฉพาะลบทิ้งตอน rebuild

## อ่านและเขียน

Graph.apply(upserts,removals) ทำใน write transaction เดียว: detach ลบ outgoing edges เก่าและ reverse entries, title mapping และ file state แล้ว insert outgoing/reverse/title/file state ใหม่ ก่อน commit การลบโน้ตยังเก็บลิงก์จากโน้ตอื่นที่ชี้มาหามันเพื่อให้ตรวจ broken ได้

rebuild ล้างตารางใน transaction แรก แล้วเรียก apply ใน transaction ถัดไป จึงไม่ได้ atomic ระหว่าง clear/repopulate ทั้งหมด; set_index_version เป็น write transaction แยก

lookup อ่าน forward/backward/titles ตาม key แล้วเรียงผล duplicate_titles คืน title ที่มีหลาย keys; all_edges ให้ source/raw target ไม่ได้ resolve schema SQL

degrees ใช้ read transaction เดียว resolve target ผ่าน titles เพิ่ม degree ทั้งต้นและปลาย ลิงก์ค้างหรือต่าง vault เพิ่มเฉพาะต้นทาง ค่า degree ใช้เพิ่มอันดับคำค้น ไม่ได้เป็น typed graph ของ SELECT/INSERT/UPDATE

Inline tests ตรวจ replace edges, removal ที่ยังเก็บ incoming, roundtrip metadata, rebuild และชื่อซ้ำ

## ไฟล์ที่อ่าน

- src/graph.rs — บรรทัด 1–609

## ความเชื่อมโยง

- [[samong-module-indexer]]
- [[samong-module-search]]
- [[samong-module-ops]]
- [[samong-ui-graph]]

## ส่วนที่ยังไม่ทราบและข้อจำกัด

เป็นการวิเคราะห์ source แบบ static; ไม่ได้ยืนยันทุก branch ขณะรัน และไม่ถือว่าการสรุปครบไฟล์พิสูจน์พฤติกรรมครบทุก environment

## Source evidence

```json
{
  "version": 1,
  "sources": [
    {
      "path": "src/graph.rs",
      "hash": "c028d47e99e9f87f18334e7c741c522ec942a627d9f73b50661ab3e81cae5e65",
      "start_line": 1,
      "end_line": 609
    }
  ]
}
```
