# การสำรวจโครงการและอ่านต่อข้าม session — project exploration

บันทึกนี้เป็นผลสำรวจหรือทดสอบช่วงแรก. สถานะครบโครงการล่าสุดวันที่28พ.ย.2026อยู่ [[samong-complete-project-map]] และ [[samong-coverage-report]]; เก็บเนื้อหาและหลักฐานเดิมด้านล่างไว้เป็นประวัติ.

สถานะการอ่าน source: สรุป src/exploration.rs ครบ 492 บรรทัด โดย session A บันทึก 1–100 แล้ว session B อ่านต่อจาก 101 หลังปิด process เดิม ข้อเท็จจริงขณะรันนี้ตรวจผ่าน installed samong-mcp.exe วันที่ 28 พ.ย. 2026 ไม่ใช่เพียง unit test

## วัตถุประสงค์

AI ที่เชื่อม MCP อ่านและวิเคราะห์โครงการ ส่วน Samong ให้เครื่องมือ เก็บ Markdown และคำนวณความคืบหน้าจากหลักฐาน ไม่ execute source หรือเรียกโมเดลเอง ภาพรวมโมดูลอยู่ใน [[samong-project-overview]]

## การค้นพบและอ่าน source

walker สำรวจจาก vault root เคารพ follow_gitignore กับ .samongignore ไม่ใช้ global/parent ignore และไม่ตาม symlink ตัด dependency/build บางโฟลเดอร์และ samong-knowledge โดยเทียบชื่อไม่สนตัวพิมพ์ ข้าม .env และ key/certificate บางนามสกุล; src/bin ยังสำรวจได้

ไม่จำกัดนามสกุลภาษา: language() ให้เพียง hint ส่วน read_text รับ UTF-8 ที่ไม่มี NUL ไม่เกิน 1 MiB การอ่านจำกัดสูงสุด 200 บรรทัดและ 32 KiB ต่อคำขอ พร้อม hash ทั้งไฟล์ load_source ตรวจ path, canonical containment, symlink, reference และ ignore rules

## ความคืบหน้าและเงื่อนไข

Evidence เก็บ path/hash/start_line/end_line ใน JSON code block หัวข้อ Source evidence ของโน้ตใต้ Scope.notes_root()/samong-knowledge Checkpoint version 1 อ่านได้ทั้ง LF และ CRLF

survey รวมช่วงหลักฐานที่ hash ยังตรง เรียงช่วงแล้วคำนวณ first_gap: pending = ยังไม่มีหลักฐาน, partial = ยังมีช่วงขาด, summarised = ครบทุกบรรทัด, changed = มีหลักฐานแต่ hash ไม่ตรง next_line คือช่องว่างแรกที่ยังไม่ได้สรุป การอ่านอย่างเดียวยังไม่เปลี่ยนสถานะ

ไฟล์ที่อ่านไม่ได้อยู่ใน unreadable พร้อมเหตุผลและ notes_requiring_review ส่วน source เดิมที่หายหรือถูก exclude อยู่ใน missing_or_excluded_sources; stale_notes ชี้โน้ตที่อิง hash เก่า รายการแบ่งหน้าด้วย after/next_after และเป็นข้อมูลสด ต้องเริ่มใหม่ถ้า tree เปลี่ยนระหว่างแบ่งหน้า

## การบันทึก

prepare_note รับสรุปไม่ว่างกับหลักฐาน 1–100 ช่วง ตรวจ destination ว่าอยู่ในโฟลเดอร์ความรู้และค้นพบได้ ไม่เป็น reference/symlink ตรวจ source hash และช่วงบรรทัด แล้วสร้าง metadata

ตัวเรียกใน src/mcp.rs ส่งผลต่อเข้า tool_save_note ซึ่งเขียนแบบ atomic และ reindex การแก้โน้ตเดิมต้อง read_note เพื่อรับ base_hash ก่อน หลักฐานกับเนื้อหาอยู่ในไฟล์เดียว จึงไม่ต้องอาศัย .brain เป็น checkpoint ถาวร

## ผลลองใช้งานจริงและส่วนที่ยังไม่ยืนยัน

session A เห็น next_line 101 หลังบันทึกช่วง 1–100; session B คนละ PID เห็น partial/101 ตรงกันแล้วอ่านช่วงที่เหลือสำเร็จ ความคืบหน้าหมายถึงช่วงที่ AI บันทึกคำอธิบาย ไม่ได้พิสูจน์ว่าคำอธิบายถูกหรือเข้าใจ runtime ครบ ยังไม่ได้ลองแก้ source จริงในรอบนี้เพื่อกระตุ้น changed และยังไม่ได้สำรวจ source ทั้ง repository

การค้นโน้ตที่บันทึกใช้เส้นทางใน [[samong-web-search-flow]]
## Source evidence

```json
{
  "version": 1,
  "sources": [
    {
      "path": "src/exploration.rs",
      "hash": "7245ca687e6574c66ee142795991d13e92a4935ad3ac6787c8e37b83f3fa8bd5",
      "start_line": 1,
      "end_line": 100
    },
    {
      "path": "src/exploration.rs",
      "hash": "7245ca687e6574c66ee142795991d13e92a4935ad3ac6787c8e37b83f3fa8bd5",
      "start_line": 101,
      "end_line": 300
    },
    {
      "path": "src/exploration.rs",
      "hash": "7245ca687e6574c66ee142795991d13e92a4935ad3ac6787c8e37b83f3fa8bd5",
      "start_line": 301,
      "end_line": 492
    },
    {
      "path": "src/mcp.rs",
      "hash": "3d4d0b74ff72ce29258ef9de0f9bb94d745c174bffd46c98b014b3d48b9fa4d7",
      "start_line": 340,
      "end_line": 449
    },
    {
      "path": "src/mcp.rs",
      "hash": "3d4d0b74ff72ce29258ef9de0f9bb94d745c174bffd46c98b014b3d48b9fa4d7",
      "start_line": 530,
      "end_line": 644
    }
  ]
}
```
