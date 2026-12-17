# ที่เก็บเวกเตอร์และ cosine — vectors module

## ตรวจโค้ดวันที่ 17 ธ.ค. 2026

- Store เปิด vectors.redb จาก index ตาม layout ฟีเจอร์ semantic ยังปิดโดยค่าเริ่มต้น หลังย้ายต้อง embed ใหม่สำหรับ key ที่เปลี่ยน

## บันทึกเดิมวันที่ 28 พ.ย. 2026

## Schema

.brain/vectors.redb แยกจากgraphเพื่อไม่migrate/lockฐานหลักเมื่อเปิดfeature vectors table: note key → (contenthash,bytes) ส่วนmetaเก็บmodelและdimเป็นข้อความ หนึ่งrowต่อโน้ตแม้หลายchunks

claimปฏิเสธmodelหรือdimensionที่ต่างจากของเดิม ต้องrebuildแทนmix;applyupserts/removalswrite transactionเดียว thencommit stored_hashesอ่านhashเพื่อskipงาน embed

packเขียนf32little-endianต่อกัน unpackแบ่งตามdim*4 โดยทิ้งtrailingpartialrecord ไม่มีerrorเฉพาะกรณีbytesขาดท้าย metaไม่ครบ/parseมิติไม่ได้จะอ่านเสมือนไม่มีclaimedmodel

allอ่านทุกrowและunpackchunks;ranksemanticจึงเป็นfullscan cosineตรวจlengthเท่ากัน/ไม่ว่าง/normไม่ศูนย์ แล้วdot/(norms) ไม่สมมติว่าnormalized

Inline testsตรวจfloatbytes,roundtrip,modelmismatch,transactionupsertremoveและcosine แต่รอบนี้ไม่ได้เปิดfeatureหรือโหลดmodel จึงไม่อ้างผลruntimeจากการอ่านอย่างเดียว

## ไฟล์ที่อ่าน

- src/vectors.rs — บรรทัด 1–447

## ความเชื่อมโยง

- [[samong-module-semantic]]
- [[samong-module-ops]]
- [[samong-module-graph]]

## ส่วนที่ยังไม่ทราบและข้อจำกัด

เป็นการวิเคราะห์ source แบบ static; ไม่ได้ยืนยันทุก branch ขณะรัน และไม่ถือว่าการสรุปครบไฟล์พิสูจน์พฤติกรรมครบทุก environment

## Source evidence

```json
{
  "version": 1,
  "sources": [
    {
      "path": "src/vectors.rs",
      "hash": "4238aea5536556e5ec39de07af818650e57830e05517427cc09a857f6ab54014",
      "start_line": 1,
      "end_line": 447
    }
  ]
}
```
