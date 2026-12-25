# START และทางเข้าองค์ความรู้ข้าม session

## 24 ธ.ค. 2026 · P5 หลังรวม PR #17

main และ origin/main ตรงกันที่ a133fc0 ผลหลัง merge ผ่าน 11 งาน รวม Windows 292, Ubuntu 295, macOS 294 และ semantic 311 เทสต์ ดู [CI](https://github.com/waanvar/samong/actions/runs/50470259093) และ [Audit](https://github.com/waanvar/samong/actions/runs/50470259013)

- เครื่อง Windows ใช้ Rust 1.88 และ Node 22 สำหรับการตรวจนี้ แยกจากค่าเริ่มต้นของเครื่อง สร้าง CLI, Server, MCP และ Desktop แบบ dev จาก main ใน target/p5-a133fc0 ชุดนี้เป็นไฟล์ชั่วคราว หากหายให้ build ใหม่จาก commit ที่ตรวจแล้ว โดย build เว็บก่อน
- ชุดใน PATH และชุดที่สร้างใหม่รายงาน 0.7.0 เหมือนกัน แต่เมื่อ pack ตัวอย่าง layout ใหม่ เฉพาะชุด main สร้าง .samong/.gitignore ให้สำเนา ใช้พาธเต็มของชุดที่ตรวจแล้วใน P6 ระวัง .mcp.json เรียก samong-mcp ตาม PATH และ client ที่เปิดอยู่เดิมอาจยังใช้รุ่นเก่า
- ทั้งสองชุดค้นโน้ตจำลองผ่าน CLI และ MCP ได้ Server และ Desktop แบบไม่เปิดเบราว์เซอร์ตอบ API รายชื่อ vault และโน้ต พร้อมให้หน้าเว็บที่ฝังมา ใช้ registry แยก ไม่ได้ตรวจหน้าจอแบบโต้ตอบหรือเชื่อม client กับข้อมูลจริง
- ก่อนปรับบันทึกรอบนี้ โครงการใช้ .brain และ samong-knowledge มี Markdown ความรู้ 62 ไฟล์ใน Git อ่านเป็น UTF-8 ได้ทั้งหมด ไม่มีชื่อชนกันเมื่อเทียบแบบไม่แยกตัวพิมพ์ ไม่พบ samong.toml หรือ .samong ที่ราก ไม่มีการเปิด registry จริง จึงยังไม่มีบัญชีรายชื่อ vault ครบทั้งเครื่อง
- P6 ให้หยุดโปรแกรมที่เขียนข้อมูล ตรวจขอบเขต vault และที่เก็บสำรองก่อน สำรองไฟล์รวมส่วนที่ Git ละเว้น ตรวจ checksum และกู้คืนในโฟลเดอร์แยกก่อนซ้อมตาม README ตรวจพาธที่เขียนตายตัวใน client และลิงก์ภายนอกอีกครั้ง ห้ามนำผลตรวจตัวอย่างไปแทนการกู้คืนจริง

## 19 ธ.ค. 2026 · [[samong-p4-verification]]

เพิ่มบันทึก P4

## บันทึกก่อน P4

## 18 ธ.ค. 2026 · [[samong-p3-verification]]

เพิ่มบันทึกตรวจสอบ P3

## บันทึกก่อน P3

## 18 ธ.ค. 2026 · [[samong-p2-verification]]

รวมสามสาขาใน codex/storage-handoff แล้ว ยังไม่ release หรือย้ายข้อมูลจริง

## บันทึกก่อน P2

## ตรวจโค้ดวันที่ 17 ธ.ค. 2026

- จุดเริ่มต้นเชื่อมไปยังบันทึก storage และการตรวจสอบรอบย้ายเครื่อง

## บันทึกเดิมวันที่ 28 พ.ย. 2026

notes/START.md เป็นจุดเริ่มสำหรับagentทุกค่าย เชื่อมกฎ repo, design, history, handoff, findings และแผนที่ครบโครงการฉบับ28พ.ย. พร้อมcoverage report. overview/live validationเป็นหลักฐานช่วงแรก ไม่ใช่coverageล่าสุด. open-prsบันทึกv0.7.0และงานค้างหลังปล่อย; ไม่ได้ตรวจremote branch/storeใหม่ในรอบนี้. ขั้นต่อไปของsessionใหม่: surveyก่อนเชื่อcoverage ตรวจstale/missing แล้วอ่านเฉพาะโมดูลที่เปลี่ยนและบันทึกหลักฐานใหม่. แก้STARTก่อนจับhashฉบับนี้เพื่อไม่ให้checkpointล้าสมัยจากการแก้ทางเข้าเอง.

## ไฟล์ที่อ่าน

- notes/START.md — บรรทัด 1–74

## ความเชื่อมโยง

- [[samong-complete-project-map]]
- [[samong-coverage-report]]
- [[samong-memory-status]]

## ส่วนที่ยังไม่ทราบและข้อจำกัด

เป็นการวิเคราะห์ source แบบ static; ไม่ได้ยืนยันทุก branch ขณะรัน และไม่ถือว่าการสรุปครบไฟล์พิสูจน์พฤติกรรมครบทุก environment

## Source evidence

```json
{
  "version": 1,
  "sources": [
    {
      "path": "notes/START.md",
      "hash": "eae9a26432a135fe23aa531f30ce0188737665b5fb903e0282c0d804fc0079fc",
      "start_line": 1,
      "end_line": 74
    }
  ]
}
```
