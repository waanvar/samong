# P3 · ความน่าเชื่อถือของความจำและการค้นหา

## 19 ธ.ค. 2026 · [[samong-p4-verification]]

บันทึกการเปลี่ยน updater และ dependency ใน Unreleased • เพิ่มบันทึก P4

## บันทึกก่อน P4

ตรวจบน Windows วันที่ 18 ธ.ค. 2026 ใน branch codex/storage-handoff ใช้ registry และ vault ชั่วคราว ไม่ย้ายข้อมูลจริงหรือออก release ดู [[samong-p2-verification]] สำหรับงานก่อนหน้านี้

## พฤติกรรมที่เปลี่ยน

1. CLI, MCP และเว็บเตือนเมื่อ frontmatter มี status เป็น superseded แสดง superseded_by ถ้ามี อ่านเฉพาะสองฟิลด์บรรทัดเดียว ไม่เปลี่ยนอันดับ
2. เมื่อผลค้นมี Source evidence ตรวจ hash เนื้อหาไฟล์ต้นทางซ้ำ โดยอ่านเฉพาะไฟล์ที่เกี่ยวข้องในการสำรวจหนึ่งรอบต่อ vault ต่อหน้าผลค้น ไฟล์ที่เปลี่ยน หาย ถูกละเว้น หรือยืนยันไม่ได้จะถูกเตือน โน้ตไม่มีหลักฐานยังต้องตรวจด้วยตนเอง
3. doctor และหน้าสภาพ vault แสดง path ใน backtick ที่หาไม่พบ ตรวจ path สัมพัทธ์ที่มีโฟลเดอร์และนามสกุล ข้าม fenced code, backtick ที่ไม่ปิด และ reference notes
4. save_note และ save_project_knowledge ปฏิเสธรูปแบบ credential ที่รู้จักพร้อมเลขบรรทัดโดยไม่สะท้อนค่า การตรวจอาจพลาดและอาจปฏิเสธตัวอย่าง ไม่ครอบคลุมเว็บกับการแก้ไฟล์โดยตรง
5. INDEX_VERSION 5 ทำให้ reindex รอบถัดไปสร้างดัชนีใหม่ ใช้ตำแหน่งอักขระสำหรับ Han, kana, ลาว เขมร และพม่า คงเครื่องหมายประกอบในคำ เช่น ฮินดี เป็นการค้นข้อความตามลำดับ ไม่ได้แยกคำตามพจนานุกรมภาษาเหล่านี้
6. กราฟรวมเชื่อมลิงก์ข้าม vault ไปยังไฟล์จริง ถ้าชื่อกำกวมเชื่อมทุกไฟล์ที่ชื่อตรงใน vault เป้าหมาย เว็บใช้ vault/path ตอนเลือกและไฮไลต์ CLI คงโฟลเดอร์ของโน้ตต้นทางในผล graph

## 7. วัดผลการค้นหา

ทดสอบ retrieval_baseline ใน tests/reliability.rs ด้วยโน้ตจำลอง 4 ไฟล์ ไทยและอังกฤษ คำถามตรงคำ 4 ข้อ ใช้คำอื่นหรือข้ามภาษา 4 ข้อ และไม่มีคำตอบอีก 1 ข้อ วัดด้วย intfloat/multilingual-e5-small revision 614241f622f53c4eeff9890bdc4f31cfecc418b3 ที่ดาวน์โหลดนอก sandbox ในแคชแยก

| วิธี | ถูกอันดับแรก / 8 | ถูกในสามอันดับ / 8 | MRR | คืนผลเมื่อไม่มีคำตอบ / 1 |
|---|---:|---:|---:|---:|
| ค้นด้วยคำ | 4 | 4 | 0.50 | 0 |
| ผสม ไม่ตั้งเกณฑ์ | 8 | 8 | 1.00 | 1 |
| ผสม 0.75 | 8 | 8 | 1.00 | 1 |
| ผสม 0.80 | 8 | 8 | 1.00 | 0 |
| ผสม 0.85 | 5 | 5 | 0.625 | 0 |
| ผสม 0.90 | 4 | 4 | 0.50 | 0 |

ข้อมูลชุดเล็กนี้ยังใช้เลือกค่ากลางสำหรับทุก vault ไม่ได้ คงค่าเดิมและยังปิด semantic โดยปริยาย เมื่อต้องการวัดซ้ำให้ใช้ SAMONG_CONFIG_DIR แยก ตั้ง SAMONG_EVAL_LOCAL_E5=1 เฉพาะคำสั่ง cargo test --features semantic --locked --test reliability retrieval_baseline -- --nocapture โมเดลอาจดาวน์โหลดเมื่อไม่มีแคช จึงต้องรันนอก sandbox อย่ารัน cargo test คนละ feature พร้อมกันใน target เดียวกันเพราะ CLI ที่ integration test เรียกอาจถูกสลับระหว่างทดสอบ

## ชุดตรวจเพิ่มเติม 30 คำถาม

ทดสอบแยกบน vault จำลองใหม่ด้วยคำสั่ง samong eval questions.toml --at 3 ก่อน embed และหลัง embed ใช้ --floors 0.75,0.80,0.85,0.90 ความถูกต้องอันดับแรกเพิ่มเพียง 1 ข้อเมื่อใช้เกณฑ์ 0.80 แม้คำตอบที่อยู่ในสามอันดับแรกเพิ่ม 8 ข้อ จึงควรดูทั้งสองตัวชี้วัด

| วิธี | ถูกอันดับแรก / 24 | ถูกในสามอันดับ / 24 | MRR | คืนผลเมื่อไม่มีคำตอบ / 6 |
|---|---:|---:|---:|---:|
| ค้นด้วยคำ | 11 | 11 | 0.458 | 0 |
| ผสม ไม่ตั้งเกณฑ์ | 12 | 20 | 0.639 | 6 |
| ผสม 0.75 | 12 | 20 | 0.639 | 5 |
| ผสม 0.80 | 12 | 19 | 0.632 | 2 |
| ผสม 0.85 | 11 | 11 | 0.458 | 0 |
| ผสม 0.90 | 11 | 11 | 0.458 | 0 |

แต่ละแถวใช้ไฟล์ UTF-8 ตามชื่อ โดยเนื้อหามีเพียงข้อความคอลัมน์สอง ไม่มีหัวเรื่อง คำถามทั้งสองคอลัมน์ให้ answers เป็นชื่อไฟล์ในแถวนั้นตามรูปแบบใน docs/EVAL.md

| ไฟล์ | เนื้อหา | คำถาม 1 | คำถาม 2 |
|---|---|---|---|
| restore.md | กู้ฐานข้อมูลจากสำเนาสำรองด้วยคำสั่ง pg_restore | pg_restore | How do I recover the database after a disk failure? |
| backup.md | Keep encrypted snapshots of project files every Friday | snapshots | ทำสำเนาแฟ้มงานวันไหน |
| access.md | Use a hardware security key as the second factor at login | hardware | เข้าระบบด้วยอุปกรณ์ยืนยันตัวตนอย่างไร |
| reset.md | ลืมรหัสผ่าน ให้กดลิงก์ในอีเมลเพื่อกำหนดรหัสใหม่ | รหัสผ่าน | I forgot my password |
| orders.md | Cancel an order before the parcel has shipped | parcel | ยกเลิกคำสั่งซื้อได้ถึงเมื่อไร |
| refund.md | คืนเงินผ่านบัตรเครดิตภายในเจ็ดวันหลังรับสินค้าคืน | เครดิต | When will a returned item be reimbursed? |
| bill.md | VAT invoices are available in the billing portal | invoices | ดาวน์โหลดใบกำกับภาษีที่ใด |
| rail.md | รถไฟเที่ยวแรกออกจากเชียงใหม่หกโมงเช้า | เชียงใหม่ | When is the first train? |
| airport.md | The airport shuttle departs from gate nine | shuttle | รถรับส่งสนามบินขึ้นตรงไหน |
| telemetry.md | Application logs are retained for fourteen days | retained | เก็บบันทึกการทำงานของโปรแกรมนานเท่าใด |
| reindex.md | คำสั่ง reindex สร้างดัชนีค้นหาใหม่ | reindex | How can I rebuild the search index? |
| support.md | Contact the help desk by telephone during office hours | telephone | แจ้งปัญหาทางไหนได้บ้าง |

คำถามที่ตั้งใจให้ไม่มีคำตอบใช้ answers ว่าง

- volcanology
- ดวงจันทร์อยู่ไกลแค่ไหน
- sourdough recipe
- ประวัติศาสตร์อียิปต์
- vaccination appointment
- พันธุ์กล้วยไม้

## ตรวจฐานความรู้

MCP survey_project ในสำเนาโครงการตรวจ 186 ไฟล์ สรุป 164 ไฟล์ อ่านไม่ได้ 22 ไฟล์ ไม่มีรายการค้าง ไม่มีหลักฐานล้าสมัยหรือไฟล์อ้างอิงที่หายไป การตรวจนี้บอกความสอดคล้องของ hash ไม่สามารถรับรองความถูกต้องของการวิเคราะห์ทุกข้อได้

## ไฟล์ที่เปลี่ยน

- CHANGELOG.md — บรรทัด 1–822
- docs/AI-AGENT.md — บรรทัด 1–383
- notes/START.md — บรรทัด 1–70
- notes/handoff/next-features.md — บรรทัด 1–52
- src/cli.rs — บรรทัด 1–1613
- src/exploration.rs — บรรทัด 1–656
- src/guidance.rs — บรรทัด 1–181
- src/indexer.rs — บรรทัด 1–419
- src/lib.rs — บรรทัด 1–34
- src/mcp.rs — บรรทัด 1–856
- src/ops.rs — บรรทัด 1–703
- src/search.rs — บรรทัด 1–1068
- src/server.rs — บรรทัด 1–1259
- src/thai.rs — บรรทัด 1–526
- tests/phase2.rs — บรรทัด 1–185
- tests/phase4.rs — บรรทัด 1–387
- tests/project_exploration.rs — บรรทัด 1–445
- tests/reliability.rs — บรรทัด 1–127
- tests/save_note_preconditions.rs — บรรทัด 1–216
- web/src/App.tsx — บรรทัด 1–526
- web/src/api.ts — บรรทัด 1–195
- web/src/components/GraphCanvas.tsx — บรรทัด 1–688
- web/src/components/SearchPanel.tsx — บรรทัด 1–196
- web/src/components/VaultHealth.tsx — บรรทัด 1–232
- web/src/i18n.ts — บรรทัด 1–420

## Source evidence

```json
{
  "version": 1,
  "sources": [
    {
      "path": "CHANGELOG.md",
      "hash": "2cda5b032c3d6dc090ffcf82466d9d52365557a515a9231c5d72d3a08352689e",
      "start_line": 1,
      "end_line": 822
    },
    {
      "path": "docs/AI-AGENT.md",
      "hash": "3ac105eab6ccde0daf5717fdd7c13d8e925882b90262e9e81d53d0ab7b449e14",
      "start_line": 1,
      "end_line": 383
    },
    {
      "path": "notes/START.md",
      "hash": "d75df43d1fd3e1785ab7071f234ee5ace7ed8daae1e96898ba5a5fb05dff93ee",
      "start_line": 1,
      "end_line": 70
    },
    {
      "path": "notes/handoff/next-features.md",
      "hash": "0286d4b025a791ff9ba2aafaf2cb014d98260b2c23f9ef93598d55cbe80f46e5",
      "start_line": 1,
      "end_line": 52
    },
    {
      "path": "src/cli.rs",
      "hash": "bfcfb863feb1861749ca6fe251e2e9bc55eff423a383f493028af59d89fbc38d",
      "start_line": 1,
      "end_line": 1613
    },
    {
      "path": "src/exploration.rs",
      "hash": "cb31ecf56dae2d419091d42e73d94067b2a516f38e8e25da8eb674e299acf851",
      "start_line": 1,
      "end_line": 656
    },
    {
      "path": "src/guidance.rs",
      "hash": "8c4cd129d801972323956866686fda736343dc21f9e2c3cda5bd9f0dc688e6a4",
      "start_line": 1,
      "end_line": 181
    },
    {
      "path": "src/indexer.rs",
      "hash": "96db2856bb17c25c3b7e7896273cabf6a643514ace998e2bad9adc5360e99f72",
      "start_line": 1,
      "end_line": 419
    },
    {
      "path": "src/lib.rs",
      "hash": "a7a5c7572e45ad0694912cf440cc41c1a0d9b426d60c30412ed71278c6c78e16",
      "start_line": 1,
      "end_line": 34
    },
    {
      "path": "src/mcp.rs",
      "hash": "bb8aebcfdb65e7deaef653526ead4d7bcbfffee5834a5660a5cf7cb46ff35fea",
      "start_line": 1,
      "end_line": 856
    },
    {
      "path": "src/ops.rs",
      "hash": "26c80bdab5b5e559bfeac7cdceea78c783be4498ec981135dbaf878c61532633",
      "start_line": 1,
      "end_line": 703
    },
    {
      "path": "src/search.rs",
      "hash": "f09221e3fa2720c01a19541ff6ef37bb9dea5cb3b1586429a6cf99a7da7537a8",
      "start_line": 1,
      "end_line": 1068
    },
    {
      "path": "src/server.rs",
      "hash": "a302c5e257ceb3e73b3451e379f351bd987c8e5398cce083d396a8f5d160c761",
      "start_line": 1,
      "end_line": 1259
    },
    {
      "path": "src/thai.rs",
      "hash": "ee28e983a3ba65a696974d7eeff5ed3e9deac584520c4dd02e986963d5e39751",
      "start_line": 1,
      "end_line": 526
    },
    {
      "path": "tests/phase2.rs",
      "hash": "f6101932647b0abde2cf1276582a10af111215ddf6d49a9fd2b069b194774bbc",
      "start_line": 1,
      "end_line": 185
    },
    {
      "path": "tests/phase4.rs",
      "hash": "8764b08a3e44264ae4c8743926afb3951318fc252714ee71a0a45156d6b8923a",
      "start_line": 1,
      "end_line": 387
    },
    {
      "path": "tests/project_exploration.rs",
      "hash": "4f3eb36a0820b98b82b8dae774c703e167181c21a7b173ca6d67224853c85742",
      "start_line": 1,
      "end_line": 445
    },
    {
      "path": "tests/reliability.rs",
      "hash": "290b475bb8dd1c14dd09b2daaa53ccd6c8b07801420604878cc396a3f89d3648",
      "start_line": 1,
      "end_line": 127
    },
    {
      "path": "tests/save_note_preconditions.rs",
      "hash": "99e25b069548081e381c2dc5957546117ede5efe7713e60d155e188b6107968a",
      "start_line": 1,
      "end_line": 216
    },
    {
      "path": "web/src/App.tsx",
      "hash": "acd0fc444a250efb120bb1023ba74bd723be5c70259a77d2820c7168b2d3d1e8",
      "start_line": 1,
      "end_line": 526
    },
    {
      "path": "web/src/api.ts",
      "hash": "0fb94d37c88a7a913ffdfaa49fedf70076efc69d0b3fbe9716425e14f9563d71",
      "start_line": 1,
      "end_line": 195
    },
    {
      "path": "web/src/components/GraphCanvas.tsx",
      "hash": "6c40e6c7876a61e9b04feab004f85ac4b9030f803b9edc5308b36d25f7e4bf87",
      "start_line": 1,
      "end_line": 688
    },
    {
      "path": "web/src/components/SearchPanel.tsx",
      "hash": "a2cda4da17bd4631570693fcb0dc8e7a72b9c1246175e05682575ec69e72da9f",
      "start_line": 1,
      "end_line": 196
    },
    {
      "path": "web/src/components/VaultHealth.tsx",
      "hash": "1eee271cf42489e5e2b6fe894ca38473d4daa4edfbc7cde06e9064054380a6fb",
      "start_line": 1,
      "end_line": 232
    },
    {
      "path": "web/src/i18n.ts",
      "hash": "8889a6f1a3ecbdf7079e916b94268925860dcb9ea316262897f8972a32c68840",
      "start_line": 1,
      "end_line": 420
    }
  ]
}
```
