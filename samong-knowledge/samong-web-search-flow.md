# วงจรค้นโน้ตจากช่องค้นหาและ AI — searchflow

## ตรวจโค้ดวันที่ 17 ธ.ค. 2026

- คำแนะนำตอน initialize ให้ค้นโน้ตแล้วเปิด source เพื่อตรวจคำตอบ อ้างบรรทัดสำหรับคำถามเทคนิค และแยกผลที่ทดสอบจริงออกจากข้อสันนิษฐาน

## บันทึกเดิมวันที่ 28 พ.ย. 2026

บันทึกนี้เป็นผลสำรวจหรือทดสอบช่วงแรก. สถานะครบโครงการล่าสุดวันที่28พ.ย.2026อยู่ [[samong-complete-project-map]] และ [[samong-coverage-report]]; เก็บเนื้อหาและหลักฐานเดิมด้านล่างไว้เป็นประวัติ.

## วัตถุประสงค์และจุดเข้า

ช่องค้นหาบนเว็บให้คนค้น Markdown และเปิดโน้ตจากผลลัพธ์ ส่วน AI ใช้ search_notes ผ่าน MCP ทั้งสองทางเรียก ops::search_vault และ reindex ก่อนค้น ภาพรวมโครงการอยู่ใน [[samong-project-overview]] และวิธีสร้างความรู้ใน [[samong-project-discovery]]

## หน้าจอ SearchPanel และข้อมูลที่ผู้ใช้คีย์

SearchPanel.tsx เก็บ query/hits/open/selected/busy เมื่อ query ว่างจะล้างผล ปิดรายการและส่ง onMatches(null) เมื่อมีข้อความจะ trim แล้ว debounce 220 ms ก่อน api.search(text, allVaults ? undefined : vault, 30) หากค้นสำเร็จจะแสดงผลและส่งชุด hit.path ให้ graph; หากผิดพลาดจะล้าง hits และหยุด busy

Ctrl/Cmd+K โฟกัสช่องค้นหา ArrowUp/ArrowDown เลือกผล Enter เรียก onOpen(hit.vault, hit.path) Escape ล้างข้อความหรือ blur ปุ่มสร้างโน้ตจะปรากฏเมื่อมีข้อความและยังไม่มี hit.title ตรงกับ query ที่ trim

## Parameter mapping และ backend

web/src/api.ts แปลงข้อความเป็น q, vault เป็นตัวเลือก และ limit เป็นตัวเลือก ผ่าน encodeURIComponent ไป GET /api/search ใน server.rs SearchParams รับ q/vault/limit ถ้ามี vault จะ resolve เพียง vault นั้น ถ้าไม่มีจะอ่านรายชื่อ vault ทั้งหมด

server ตั้ง SearchOptions จาก limit หรือค่าเริ่มต้น แล้ววนแต่ละ vault เรียก indexer::reindex(root,false) และ ops::search_vault(root,q,options) ผลตอบกลับคือ vault/title/path/snippet/source โดย path มาจาก hit.key

## เปรียบเทียบกับ MCP

MCP tool_search_notes รับ query/vault/limit แล้วเรียก reindex กับ ops::search_vault เช่นเดียวกัน แต่รวมผลทุก vault เรียงคะแนนและ truncate limit รวม ส่วน REST handler ที่อ่านรอบนี้คืนผลสะสมจากแต่ละ vault ดังนั้นไม่ควรอ้างว่า limit ข้าม vault ของทั้งสองทางเหมือนกัน

MCP แปลง `<b>` ใน snippet เป็น `**` และระบุ vault/path; เว็บแสดง snippet และ path พร้อม SourceBadge การเปิดโน้ตอ้าง path ไม่ใช่ title เพราะชื่อไฟล์ซ้ำกันได้

## การอ่านและการเขียนข้อมูล

เส้นทางค้นที่ตรวจนี้ไม่ได้ execute SQL SELECT/INSERT/UPDATE ใน source ช่วงที่อ่าน แต่เรียกชั้น index/search ภายใน จึงต้องตาม ops.rs/search.rs/graph.rs เพิ่มก่อนสรุป schema หรือเงื่อนไขการจัดอันดับทั้งหมด การค้นอาจเขียน derived index ผ่าน reindex แต่ handler นี้ไม่ได้บันทึกเนื้อหา Markdown ของผู้ใช้

## ส่วนที่ยังไม่ยืนยัน

ยังไม่ได้วิเคราะห์ทุก branch ของ App.tsx, รายละเอียด ranking/tokenizer, การ sanitize snippet หรือการยกเลิก request เก่าระหว่างพิมพ์เร็ว ๆ และไม่ได้เปิด semantic feature ผลค้นปกติยังไม่ยืนยัน freshness ของหลักฐาน ต้องดู survey ก่อนใช้ความรู้แก้โค้ด

## Source evidence

```json
{
  "version": 1,
  "sources": [
    {
      "path": "web/src/api.ts",
      "hash": "3d6e290b82d46f270c32581cca0e092c333c1b7d3e0c0881162797552ac5e398",
      "start_line": 1,
      "end_line": 189
    },
    {
      "path": "web/src/components/SearchPanel.tsx",
      "hash": "fdf04dd725774b41618eff93384502b274462cd92c79644e92c9cec711805040",
      "start_line": 1,
      "end_line": 183
    },
    {
      "path": "src/server.rs",
      "hash": "277a276f4c2b2b09ba41ffa43ad75eb754f1bf59c959f216929f2b0693a2cca0",
      "start_line": 620,
      "end_line": 714
    },
    {
      "path": "src/mcp.rs",
      "hash": "04dd82bc86eb43c28ec58141bba100447e520b18fb7b3b0b204db32b525882a0",
      "start_line": 535,
      "end_line": 649
    }
  ]
}
```
