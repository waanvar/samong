# ปฏิบัติการร่วมของ CLI เว็บ และ AI — ops module

## Review PR #17

resolve_key ปฏิเสธ .brain และ .samong-stage-* ที่ระดับราก รวมถึง .samong นอก memory โดยตรวจชื่อพื้นที่สงวนแบบไม่แยกตัวพิมพ์ ASCII

## 18 ธ.ค. 2026 · [[samong-p3-verification]]

เพิ่มข้อมูลสถานะและหลักฐานหลังจัดอันดับ

## บันทึกก่อน P3

## 18 ธ.ค. 2026 · [[samong-p2-verification]]

ถือ registry ระหว่างตรวจเงื่อนไขและเขียนโน้ต

## บันทึกก่อน P2

## ตรวจโค้ดวันที่ 17 ธ.ค. 2026

- resolve_key จำกัดการเข้าถึงใต้ .samong เฉพาะ memory จึงไม่เปิด backup หรือ index เป็นโน้ต

## บันทึกเดิมวันที่ 28 พ.ย. 2026

## ค้นและเชื่อมข้าม vault

search_vault เป็น wrapper ของ search_vault_explained: อ่าน graph.degrees (ถ้าเปิดไม่ได้ fallbackว่าง), lexical query_ranked, optional semantic candidates, filter cosine floor แล้ว RRF ด้วย k60 ใช้ union รวมโน้ตที่ semantic เจอแต่ lexical ไม่เจอ ก่อน sort/key, truncate และเติม provenance

แม้ไม่มี semantic ก็ใช้ score=1/(60+rank) เพื่อรวมผลข้าม vault บน scaleเดียว Meaning แยก NotCompiled/NotEmbedded/Used และ HitTrace เก็บ lexical_rank/semantic_rank/cosine ส่วน model error เตือนแล้วคืน lexical

cross_vault_backlinks วน registry ของ vault อื่น lookup backward ด้วย vault/title แล้วแสดง vault/note โดยไม่มีดัชนีข้าม vault แยก

## เขียนไฟล์และ path

write_note_atomically สร้าง sibling tempชื่อ dotfile+PID+timestamp เขียน bytes, sync_all, drop แล้ว rename ทับ; error จะเก็บ errorหลักและพยายามลบ temp ไม่ sync parent directory ในโค้ดนี้

validate_key รับ relative slash-separated .md ห้ามnull,backslash,leading/,driveprefix,empty segment, . และ .. resolve_key ตรวจ canonical ของ ancestor ที่มีอยู่ไม่ให้ออก vault (ไม่ได้ canonicalize final file โดยตรง จึงไม่อ้างว่าครอบคลุม symlink race ทุกกรณี) reject_reference_write ห้ามแก้ dependencyreference

Inline tests ตรวจ failedwriteไม่ทำลายของเดิม, cleanup temp, pathescape และ semanticfloor โดยไม่ต้องโหลดmodel

## ไฟล์ที่อ่าน

- src/ops.rs — บรรทัด 1–703

## ความเชื่อมโยง

- [[samong-module-search]]
- [[samong-module-semantic]]
- [[samong-module-graph]]
- [[samong-module-provenance]]
- [[samong-module-mcp]]
- [[samong-module-server]]

## ส่วนที่ยังไม่ทราบและข้อจำกัด

เป็นการวิเคราะห์ source แบบ static; ไม่ได้ยืนยันทุก branch ขณะรัน และไม่ถือว่าการสรุปครบไฟล์พิสูจน์พฤติกรรมครบทุก environment

## Source evidence

```json
{
  "version": 1,
  "sources": [
    {
      "path": "src/ops.rs",
      "hash": "26c80bdab5b5e559bfeac7cdceea78c783be4498ec981135dbaf878c61532633",
      "start_line": 1,
      "end_line": 703
    }
  ]
}
```
