# ดัชนีข้อความและอันดับคำค้น — search module

## ตรวจโค้ดวันที่ 17 ธ.ค. 2026

- คำถามภาษาไทยที่เข้าเงื่อนไขใช้คำสำคัญและเพิ่มคะแนนคู่คำติดกัน คำค้นแบบระบุ operator หรือใส่อัญประกาศยังใช้ QueryParser ส่วน Tantivy ใช้ index ตาม layout

## บันทึกเดิมวันที่ 28 พ.ย. 2026

## Schema และการเขียน

Tantivy อยู่ .brain/tantivy: path เป็น STRING|STORED ใช้เป็น identity/delete term; title และ body เก็บข้อความพร้อม positions ใช้ tokenizer thai_mixed → RemoveLongFilter(100) → LowerCaser apply ลบ document เดิมตาม path ก่อน add upserts และ commit ครั้งเดียว; rebuild ลบ directory แล้ว apply ใหม่

## Query และการจัดอันดับ

query_with เปิด manual-reload reader ใหม่ต่อ query (ไม่ปล่อย watcher ล็อก directory ค้าง) QueryParser ค้น title/body ด้วย syntax ของ Tantivy ไม่ได้ query path เป็น default field และไม่ใช่ SQL WHERE

SearchOptions default limit20, snippet150chars, semantic_floor=None; limit clamp1–100, snippetขั้นต่ำ20 title-only hit ใช้ต้น body แทน highlight

query_ranked ดึง pool=min(limit*3,100) คูณ BM25 ด้วย degree_boost logarithmic สูงสุด1.25ที่degree12 เรียงคะแนน/key และ truncate เมื่อขอ100ไม่มี overfetch เส้นทาง ops จะเปลี่ยน score เป็น RRF rank scale อีกชั้น

hits_for_keys รองรับ semantic candidates ที่ไม่ติด lexical โดยเปิด document ผ่าน path term และใช้ต้นเนื้อหาเป็น snippet attribution ยังเป็นNoneจน opsเติม

เทสต์ฝังตรวจ limits, snippets, rankings, watcher race, upsert/delete และชื่อซ้ำ

## ไฟล์ที่อ่าน

- src/search.rs — บรรทัด 1–962

## ความเชื่อมโยง

- [[samong-module-thai]]
- [[samong-module-graph]]
- [[samong-module-ops]]
- [[samong-web-search-flow]]

## ส่วนที่ยังไม่ทราบและข้อจำกัด

เป็นการวิเคราะห์ source แบบ static; ไม่ได้ยืนยันทุก branch ขณะรัน และไม่ถือว่าการสรุปครบไฟล์พิสูจน์พฤติกรรมครบทุก environment

## Source evidence

```json
{
  "version": 1,
  "sources": [
    {
      "path": "src/search.rs",
      "hash": "2f9dd0b2d0e84539f26af792cd06bc1524f4c49c0268e2e424d936cbb9563da3",
      "start_line": 1,
      "end_line": 962
    }
  ]
}
```
