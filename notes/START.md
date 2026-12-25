# START

Samong: knowledge base แบบ local-first สำหรับโน้ต Markdown ที่อยู่ใน repo
ไบนารีเดียว (Rust) ไม่มีบัญชี ไม่มีคลาวด์ ค้นภาษาไทยด้วยการตัดคำ และมี MCP server
ให้ AI agent ทุกค่ายใช้เป็นความจำร่วม

โฟลเดอร์ `notes/` คือความจำของการทำงานบนโปรเจกต์นี้ — สิ่งที่ตัดสินใจ งานที่ค้าง
และสิ่งที่วัดมาแล้ว อ่านไฟล์นี้ก่อน แล้วตามลิงก์ไปเฉพาะที่เกี่ยวกับงาน

## กฎและสัญญา (อ่านก่อนแก้โค้ด)

- `AGENTS.md` — คำสั่งสำหรับ agent ทุกค่าย: ชุดตรวจก่อน PR, กับดักที่เคยเจอ,
  สิ่งที่จะถูกปฏิเสธ (`CLAUDE.md` แค่ import ไฟล์นี้)
- `CONTRIBUTING.md` — สัญญาว่าอะไรถึงจะถูก merge
- `docs/DESIGN.md` — ระบบดีไซน์ของ web UI อ่านก่อนแตะหน้าจอทุกครั้ง
- `docs/AI-AGENT.md` — วิธีต่อ MCP, สำรวจ source หลายภาษาและทำต่อข้าม session,
  และ template โน้ต (decision / handoff / START)

## ประวัติและเหตุผล

- `PLAN.md` — บันทึกการตัดสินใจราย phase (ภาษาไทย) ทำไมถึงเป็นแบบนี้
- `CHANGELOG.md` — สิ่งที่ปล่อยแล้ว และหัวข้อ Unreleased
- `docs/RELEASE-LESSONS.md` — release ที่พังและสาเหตุ
- `docs/EVAL.md` — วิธีวัดคุณภาพการค้น และผลที่วัดจริง

## งานค้าง (handoff)

- **25 ธ.ค. 2026 · P8–P9.1** — [PR #18](https://github.com/waanvar/samong/pull/18) เข้า main ที่ `16f9df9` แล้ว ย้าย vault ของโปรเจกต์นี้ไปใช้ `.samong/` แล้ว อ่านความรู้ที่ `.samong/memory/knowledge/` และใช้โปรแกรม 0.8.0 ทั้งชุด รวม MCP ยังไม่ได้ release
- ตรวจไฟล์ต้นทางด้วย LF ตาม `.gitattributes` เพราะ MCP คำนวณ hash จากไบต์จริง ดู [[samong-coverage-report]] ก่อนแก้หลักฐานที่เปลี่ยน

- **24 ธ.ค. 2026 · P6–P7** — ซ้อมย้ายและกู้คืนในสำเนาแยกแล้ว เนื้อหาโน้ต 87 รายการตรงกัน รวมโน้ตความรู้ที่ย้าย 62 รายการ รายการลิงก์ที่ไม่พบปลายทาง 27 รายการเท่าเดิม ดู [[samong-module-storage]] และ [คู่มือ](../MIGRATION.md) กำลังเตรียม 0.8.0 ยังไม่มี tag หรือ release ใหม่ ยังไม่ได้ย้ายข้อมูลจริง
- **24 ธ.ค. 2026 · P5** — [PR #17](https://github.com/waanvar/samong/pull/17) รวม P0–P4 เข้า main ที่ `a133fc0` แล้ว [CI](https://github.com/waanvar/samong/actions/runs/50470259093) และ [Audit](https://github.com/waanvar/samong/actions/runs/50470259013) หลัง merge ผ่านครบ 11 งาน รวม macOS
- อ่าน [[samong-memory-entry]] สำหรับผลตรวจเครื่องใหม่ ตรวจพาธโปรแกรมก่อนใช้ เพราะเลขรุ่น 0.7.0 อย่างเดียวระบุ commit ไม่ได้

- [[samong-module-storage]] — งานย้ายเครื่อง 17 ธ.ค. 2026 ตรวจ layout ใหม่ใน vault จำลองเท่านั้น ยังไม่ได้ย้ายข้อมูลจริงหรือปล่อยรุ่น

- [[open-prs]] — PR ชุด 5 พ.ย. ที่ merge แล้ว และสิ่งที่เจอระหว่างทาง (บันทึกการปล่อย v0.7.0 และงานค้างหลังปล่อย)
- [[samong-p2-verification]] — ผลตรวจการบันทึก การสร้างดัชนีและงานสาม branch วันที่ 18 ธ.ค. 2026
- [[unmerged-branches]] — รวมทั้งสาม branch ใน codex/storage-handoff แล้ว
- [[samong-p3-verification]] — สถานะโน้ต หลักฐาน doctor การค้นหลายภาษา กราฟ และผลทดสอบ P3
- [[samong-p4-verification]] — ตรวจ dependency, updater, package และการทดสอบข้ามระบบก่อนย้ายข้อมูลหรือออกเวอร์ชัน
- [[next-features]] — ข้อเสนอและสถานะการพัฒนา
- [[flaky-phase12]] — แยก registry แล้วและติดตามผล

## การตัดสินใจ (decisions)

- [[provider-neutral-memory]] — ทำไมความจำต้องไม่ขึ้นกับค่าย AI
  และบทวิเคราะห์ 10 เคสที่ทำให้งานเพี้ยน

## สิ่งที่วัดมาแล้ว (findings)

- [[tokenizer-beyond-thai]] — tokenizer กับภาษาอื่นนอกจากไทย
  (CJK, Hindi, Lao, Khmer, Burmese, Vietnamese) ผลวัดจริงและทางแก้ที่เสนอ

## ความรู้จากการสำรวจโครงการผ่าน MCP

- [[samong-complete-project-map]] — แผนที่ครบทุกไฟล์ที่ MCP อ่านได้: โมดูล เมนู เส้นทางข้อมูล และสิ่งที่ยังไม่ทราบ
- [[samong-coverage-report]] — ขอบเขตไฟล์ หลักฐาน และผลตรวจ checkpoint ล่าสุด

โน้ต overview และ live validation ด้านล่างเป็นผลสำรวจช่วงแรก; ใช้แผนที่และรายงาน coverage ล่าสุดสำหรับสถานะปัจจุบัน

- [[samong-project-overview]] — ภาพรวมภาษา โมดูล และขอบเขตที่ยังต้องอ่าน
- [[samong-project-discovery]] — การสำรวจ source และ checkpoint ข้าม session
- [[samong-web-search-flow]] — ช่องค้นหา TypeScript → REST/MCP → ชั้นค้นของ Rust
- [[samong-note-opening-responsive]] — bug เปิดโน้ตบนจอแคบที่พบและแก้ระหว่างทดสอบ
- [[samong-live-mcp-validation]] — ผลทดลอง installed binary, MCP และเว็บจริง 28 พ.ย. 2026

## ร่างที่รอเจ้าของนำไปใช้ (drafts)

- [[samong-context-skill-update]] — แก้ skill `samong-context` นอก repo ที่ยังอ้าง
  v0.3.6 และเคลมว่าตัดคำญี่ปุ่น/จีนได้ (ไม่จริง)

## วิธีเขียนโน้ตใหม่ในโฟลเดอร์นี้

ตาม template ใน `docs/AI-AGENT.md` ใส่ path ของไฟล์ที่เกี่ยวข้องไว้ในเนื้อโน้ตเสมอ
และใส่คำสำคัญทั้งไทยและอังกฤษ เพราะการค้นด้วยคำเป็นการค้นคำตามตัว
repo นี้เป็น public — ห้ามใส่ค่า secret และเรื่องภายในของบริษัท
