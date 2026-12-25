# เปิดโน้ตจากผลค้นบนจอแคบ — responsive reader

## 18 ธ.ค. 2026 · [[samong-p3-verification]]

ใช้ชื่อ vault ร่วมกับ path ในกราฟรวม

## บันทึกก่อน P3

## 18 ธ.ค. 2026 · [[samong-p2-verification]]

เมื่อบันทึกล้มเหลวจะเก็บร่างและหยุดการเปลี่ยนโน้ตหรือ vault

## บันทึกก่อน P2

บันทึกนี้เป็นผลสำรวจหรือทดสอบช่วงแรก. สถานะครบโครงการล่าสุดวันที่28พ.ย.2026อยู่ [[samong-complete-project-map]] และ [[samong-coverage-report]]; เก็บเนื้อหาและหลักฐานเดิมด้านล่างไว้เป็นประวัติ.

## ปัญหาที่พบจริง 28 พ.ย. 2026

บนหน้าจอเริ่มต้นประมาณ 623 CSS px ค้นหา ช่องค้นหา และ searchflow เจอโน้ต samong-web-search-flow แล้ว แต่ทั้งการคลิกผลค้นและกด Enter ไม่แสดงเนื้อหา ขณะที่ GET /api/notes/samong/samong-knowledge/samong-web-search-flow.md คืน 200 และเนื้อหาครบ Console ไม่มี error

## สาเหตุจากโค้ดและดีไซน์

styles.css ซ่อน .detail ที่ max-width: 900px และ docs/DESIGN.md กำหนดให้โน้ตที่เลือกเปิด reader แทน แต่ openNote เดิมใน App.tsx โหลดข้อมูลและเปลี่ยน noteKey โดยไม่เปลี่ยน reading เป็น true

## การแก้

หลัง api.note สำเร็จและตั้งเนื้อหาแล้ว openNote ตรวจ window.matchMedia("(max-width: 900px)").matches และ setReading(true) เมื่อเข้า breakpoint นี้ การแก้ใช้ reader ที่มีอยู่ ไม่เพิ่ม layout หรือสีใหม่ และอยู่ในฟังก์ชันร่วมที่ search, tree, graph และ links เรียก

## ผลทดสอบจาก binary ที่ติดตั้งจริง

ผ่าน cargo install --path . --force --locked หลัง build web/dist ใหม่ แล้ว restart server และ reload หน้าเว็บ ตรวจ CSS viewport จริงด้วย window.innerWidth เนื่องจาก browser zoom ทำให้ขนาด override ต่างจาก CSS width

| CSS width | ธีม | ภาษา UI | ผลเลือก searchflow |
|---|---|---|---|
| 900 | dark | en | เปิด reader และเห็น Source evidence |
| 640 | light | th | เปิด reader และเห็น Source evidence |
| 375 | dark | th | เปิด reader และเห็น Source evidence |
| 1180 | light | en | เห็นเนื้อหาใน detail panel; ไม่เปิด reader อัตโนมัติ |

ก่อนแก้การเปิดผลค้นไม่ผ่านบนจอแคบ หลังแก้ทั้งเนื้อหาและหลักฐานปรากฏใน UI ทดสอบจริงด้วย browser automation; ไม่ได้เพิ่ม source-text assertion ที่เพียงเทียบ implementation การเปลี่ยนขนาดจอขณะเปิดโน้ตอยู่ไม่ได้ถูกทดสอบเป็น workflow แยก

เกี่ยวข้อง: [[samong-web-search-flow]], [[samong-live-mcp-validation]]

## Source evidence

```json
{
  "version": 1,
  "sources": [
    {
      "path": "web/src/App.tsx",
      "hash": "acd0fc444a250efb120bb1023ba74bd723be5c70259a77d2820c7168b2d3d1e8",
      "start_line": 119,
      "end_line": 165
    },
    {
      "path": "web/src/styles.css",
      "hash": "b35cd36e1b4ed6ccf1d0f50304f1be36eca52922c9b484e23471be6cbbc4a50c",
      "start_line": 1416,
      "end_line": 1460
    },
    {
      "path": "docs/DESIGN.md",
      "hash": "e165bec56df47b71767e14120ccc7cf353cd7d3e38bb5b1e4cf5179cb9cdb677",
      "start_line": 163,
      "end_line": 180
    }
  ]
}
```
