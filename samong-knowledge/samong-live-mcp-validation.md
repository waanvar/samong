# ผลทดสอบ Samong ผ่าน MCP และเว็บจริง — live validation

## 18 ธ.ค. 2026 · [[samong-p3-verification]]

ใช้ชื่อ vault ร่วมกับ path ในกราฟรวม • เพิ่มชนิดข้อมูลสถานะ แหล่งข้อมูลและไฟล์ที่หาย • แสดงสถานะ แยก vault และทิ้งคำตอบจากการค้นก่อนหน้า • MCP เตือนสถานะและหลักฐานในผลค้น พร้อมปฏิเสธการบันทึก credential ที่ตรวจพบ • REST ส่งคำเตือนและ missing_paths พร้อมเชื่อมกราฟข้าม vault ไปที่ไฟล์

## บันทึกก่อน P3

## 18 ธ.ค. 2026 · [[samong-p2-verification]]

เมื่อบันทึกล้มเหลวจะเก็บร่างและหยุดการเปลี่ยนโน้ตหรือ vault • ส่งเงื่อนไขการเขียนด้วย HTTP headers • read_note ตาม section ไม่ส่ง base_hash • รองรับ conditional PUT และเริ่ม watcher เมื่อเพิ่ม vault ผ่าน API

## บันทึกก่อน P2

## ตรวจโค้ดวันที่ 17 ธ.ค. 2026

- คำแนะนำตอน initialize ให้ค้นโน้ตแล้วเปิด source เพื่อตรวจคำตอบ อ้างบรรทัดสำหรับคำถามเทคนิค และแยกผลที่ทดสอบจริงออกจากข้อสันนิษฐาน

## บันทึกเดิมวันที่ 28 พ.ย. 2026

บันทึกนี้เป็นผลสำรวจหรือทดสอบช่วงแรก. สถานะครบโครงการล่าสุดวันที่28พ.ย.2026อยู่ [[samong-complete-project-map]] และ [[samong-coverage-report]]; เก็บเนื้อหาและหลักฐานเดิมด้านล่างไว้เป็นประวัติ.

วันที่ 28 พ.ย. 2026 บน Windows ใช้ release binary ที่ติดตั้งใน ~/.cargo/bin จาก working tree ของ Samong v0.7.0 มีงาน Unreleased; ไม่ใช่การยืนยันว่า feature ถูกปล่อย release แล้ว

## ติดตั้ง binary

ติดตั้งครบ samong.exe, samong-mcp.exe, samong-server.exe และ samong-app.exe ด้วย cargo install --path . --force --locked เปรียบเทียบ SHA-256 ของ installed samong-mcp/server กับ target/release แล้วตรงกัน

การติดตั้งครั้งแรกติด Access denied เพราะ MCP เก่ายังรัน จึงเปลี่ยนชื่อไฟล์เดิมเป็น samong-mcp.before-exploration-20261128.exe แล้วติดตั้งใหม่ ไม่หยุด session ของแชตอื่น ไฟล์สำรองยังเก็บไว้เพราะ process เดิมใช้อยู่

## สำรวจและบันทึกผ่าน MCP

ใช้ JSON-RPC initialize, notifications/initialized, tools/list และ tools/call ผ่าน stdin/stdout ของ binary ที่ติดตั้งจริง ไม่ได้เรียก Rust functions แทน MCP MCP ใหม่ประกาศ 9 tools และส่งคำแนะนำ survey_project ใน initialize

ตามกติกาโครงการใช้ SAMONG_CONFIG_DIR เป็น registry ชั่วคราวชื่อ samong-live-mcp-<id>/config แต่ลงทะเบียน vault samong ให้ชี้ source repository จริง โน้ตความรู้อยู่ใน samong-knowledge ของ repository ไม่ได้ใช้ข้อมูลตัวอย่างแทน source

survey แรกพบ 179 ไฟล์: 156 ไฟล์อ่านข้อความได้ และ unreadable 23 ไฟล์ (22 ไม่ใช่ UTF-8 ซึ่งรวมรูปภาพ/binary และ 1 เกิน 1 MiB) ตัวเลขเป็นผลจากขอบเขต ignore ของรอบนี้ ไม่ใช่จำนวนทุกไฟล์บน disk

อ่าน source ผ่าน read_project_file และบันทึกผ่าน save_project_knowledge: [[samong-project-overview]], [[samong-project-discovery]], [[samong-web-search-flow]] และข้อค้นพบ [[samong-note-opening-responsive]] ทุกโน้ตมี path/hash/ช่วงบรรทัด

## อ่านต่อข้าม session

Session A PID 27920 บันทึก src/exploration.rs บรรทัด 1–100 แล้ว survey คืน partial และ next_line 101 จากนั้นปิด process A

Session B PID 3768 เปิด process ใหม่และ initialize ใหม่ survey ยังคืน partial/101 เหมือนเดิม อ่านต่อ 101–300 และ 301–492 แล้ว read_note เพื่อรับ base_hash ก่อนอัปเดตสรุปครบ

หลังติดตั้ง binary อีกรอบ Session C PID 15196 ยังเห็น src/exploration.rs เป็น summarised และ next_line null จึงยืนยัน checkpoint ข้ามทั้ง process และการติดตั้งใหม่

## ค้นผ่าน AI

AI เรียก search_notes ด้วย ช่องค้นหา และ searchflow แล้วพบ samong-knowledge/samong-web-search-flow.md และเรียก read_note ได้ทั้งเนื้อหาและหลักฐาน

ตัวอย่างคำตอบที่สรุปได้จากความรู้: ช่องค้นหา trim ข้อความและ debounce 220 ms ก่อนส่ง q/vault/limit ไป GET /api/search; backend reindex แล้วเรียก ops::search_vault ส่วน MCP ใช้ชั้นค้นเดียวกันแต่จำกัดจำนวนผลรวมข้าม vault ต่างจาก REST handler ที่ตรวจรอบนี้

## ค้นและเปิดอ่านจากเว็บ

รัน installed samong-server.exe บน http://127.0.0.1:51867 ด้วย registry แยกข้างต้น ยืนยันทั้ง /api/search และช่องค้นหาจริงผ่าน browser ว่าค้นไทยและอังกฤษพบโน้ตเดียวกัน เปิดดูเนื้อหาและ Source evidence ได้

พบและแก้ bug เปิดโน้ตบนจอแคบ รายละเอียดและตารางผล 900/640/375/1180 CSS px ใน [[samong-note-opening-responsive]] ผ่านทั้งธีม dark/light และภาษา en/th ตามกรณีในตาราง รีเซ็ต viewport override หลังทดสอบ

## ชุดตรวจและหลักฐานเพิ่มเติม

หลังแก้ UI ผ่าน npm run build, cargo test --all --locked, cargo clippy --all --all-targets --locked -- -D warnings และ cargo fmt --all -- --check แล้วติดตั้งใหม่ บน Rust 1.98.1 และ Node 22.19.0 ไม่ได้ทดสอบ compile บน Rust 1.88

MCP transcript, cargo-test.log และ server.log อยู่ในโฟลเดอร์ %TEMP%/samong-live-mcp-<id> สำหรับตรวจรายละเอียดของรอบนี้ เป็นหลักฐานชั่วคราว ไม่ใช่ state ถาวรของ knowledge base

## ขอบเขตที่ยังเหลือ

เป็นการทดลองสำรวจจริงแบบเลือกส่วน ไม่ได้อ่านทั้ง repository: Cargo.toml, src/lib.rs, src/exploration.rs, web/src/api.ts และ SearchPanel.tsx ถูกสรุปครบไฟล์; mcp.rs, server.rs, App.tsx, styles.css และ DESIGN.md สรุปเฉพาะช่วงที่เกี่ยวข้อง ใช้ survey_project เพื่อรับงานต่อ ไม่มีการเปิด semantic feature หรือโหลด embedding model และไม่ได้แก้ source เพื่อกระตุ้น stale hash ในการทดสอบสดรอบนี้

MCP session เก่าที่เปิดค้างยังมีชุด tools เดิม ต้องเปิด connection ใหม่จึงเห็น 9 tools การค้นทั่วไปยังไม่ติดป้าย freshness ต้องใช้ survey ตรวจ hash ก่อนนำความรู้ไปแก้โค้ด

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
      "hash": "4155d4964760926c4cd973bbf7a2f96e46e24c172945d86d3816b2e70539935b",
      "start_line": 1416,
      "end_line": 1460
    },
    {
      "path": "docs/DESIGN.md",
      "hash": "ddf9598d805bbf89b434ebd5af578a2b458bde95ff91d90773c651d25f154926",
      "start_line": 163,
      "end_line": 180
    },
    {
      "path": "web/src/api.ts",
      "hash": "0fb94d37c88a7a913ffdfaa49fedf70076efc69d0b3fbe9716425e14f9563d71",
      "start_line": 1,
      "end_line": 195
    },
    {
      "path": "web/src/components/SearchPanel.tsx",
      "hash": "a2cda4da17bd4631570693fcb0dc8e7a72b9c1246175e05682575ec69e72da9f",
      "start_line": 1,
      "end_line": 196
    },
    {
      "path": "src/mcp.rs",
      "hash": "bb8aebcfdb65e7deaef653526ead4d7bcbfffee5834a5660a5cf7cb46ff35fea",
      "start_line": 356,
      "end_line": 472
    },
    {
      "path": "src/mcp.rs",
      "hash": "bb8aebcfdb65e7deaef653526ead4d7bcbfffee5834a5660a5cf7cb46ff35fea",
      "start_line": 612,
      "end_line": 729
    },
    {
      "path": "src/server.rs",
      "hash": "a302c5e257ceb3e73b3451e379f351bd987c8e5398cce083d396a8f5d160c761",
      "start_line": 697,
      "end_line": 798
    }
  ]
}
```
