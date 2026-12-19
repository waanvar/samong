# การย้ายข้อมูลและการกู้คืน vault

## ตรวจรับ PR #17

ใช้กฎ .gitignore ชุดเดียวกันทั้งตอนสร้าง .samong และตอน pack เพื่อกัน index, backup, cache และสถานะการย้ายติดไปกับ Git

## Review PR #17

tests/storage.rs ตรวจว่า pack ไม่รวม backup หรือโฟลเดอร์ staging แม้เปิดด้วย .samongignore และ migrate ปฏิเสธ scope.include ที่ชี้เข้า .brain ตั้งแต่ขั้น preview

ตรวจในสำเนาแยกบน Windows วันที่ 17 ธ.ค. 2026 งานนี้ยังอยู่ใน Unreleased โครงการต้นทางยังใช้ layout เดิม

## การเลือกตำแหน่ง

- src/storage.rs ใช้ .samong/config.toml เป็นตัวเลือก layout ใหม่ ถ้ามี samong.toml ซ้ำกันจะหยุด ยกเว้นตอนย้ายยังไม่เสร็จ
- Vault ใหม่เก็บโน้ตความรู้ที่ .samong/memory/knowledge แยกจาก scope.notes_dir ดัชนีอยู่ใน .samong/index ดู [[samong-module-scope]] และ [[samong-module-graph]]
- ถ้าพบ .brain, samong.toml หรือ samong-knowledge ที่ root ระบบคง layout เดิม ให้ดู knowledge_directory จาก survey_project ก่อนบันทึกเสมอ

## ก่อนย้ายและเมื่อต้องลองใหม่

หยุด writer และ watcher ก่อนใช้ migrate --dry-run ใน vault ที่ต้องการ ตรวจผลก่อนย้ายจริง คำสั่ง migrate เตรียมสำเนาบน volume เดียวกัน ตรวจ hash และ checkpoint จากนั้นเปลี่ยนชื่อโฟลเดอร์พักเป็น .samong ย้ายต้นฉบับเข้า backup และสร้าง search กับ graph ใหม่ เมื่อสำเร็จจึงลบไฟล์ migrating

หากพบ migrating ให้ตรวจต้นฉบับ สำเนา และ backup ก่อนลองซ้ำ เมื่อข้อมูลต่างกันต้องเก็บทั้งสองฉบับไว้เพื่อตรวจสอบ การย้ายไม่แก้ลิงก์ที่ระบุ path ตรง ๆ และไม่คำนวณ embedding ใหม่ให้กับ key ที่ย้าย ดู [[samong-module-vectors]]

## หลักฐานการตรวจ

tests/storage.rs ครอบคลุม dry-run การเก็บไฟล์แนบและ CRLF การเปิดซ้ำหลังขัดจังหวะ การชนกันของชื่อ ความคืบหน้าข้ามการสร้าง index สิทธิ์ reference และการ pack ส่วน semantic ใช้เวกเตอร์จำลอง การทดสอบไม่ได้เรียกโมเดลจริง

สำเนาโครงการทดสอบด้วย registry ชั่วคราว เทียบไบต์โน้ตกับทั้ง memory และ backup ตรวจสถานะ survey ก่อนย้าย หลังย้าย และหลัง reindex --full รวมทั้งค้น survey_project และตรวจลิงก์จาก START ดู [[samong-coverage-report]]

อีกหนึ่ง fixture เปิด samong watch หลังย้าย แล้วแก้ไฟล์ .samong/memory/knowledge/Check.md จากภายนอก watcher รายงานว่าทำดัชนีใหม่ 1 โน้ต ตรวจพบเนื้อหาใหม่ผ่าน search บน Windows ยังไม่ได้ทดสอบเหตุการณ์เดียวกันบน macOS หรือ Linux

## Source evidence

```json
{
  "version": 1,
  "sources": [
    {
      "path": "src/storage.rs",
      "hash": "1f3d0a7894cfa0d302d8fe81ffb4fe9c2a2bbe1bd09715704cc0030f326c2540",
      "start_line": 1,
      "end_line": 283
    },
    {
      "path": "tests/storage.rs",
      "hash": "059ff992f4e9f3f5d88138cae04e0cdfc5e846ef0c5e045ebe836a0fc7006853",
      "start_line": 1,
      "end_line": 251
    }
  ]
}
```
