---
status: active
date: 2026-11-05
branch:
---
# ส่งต่อการพัฒนาฟีเจอร์

## 1–3. สถานะโน้ต ตรวจ path และป้องกัน secret — ทำแล้วใน P3

ดู [[samong-p3-verification]] กับ docs/AI-AGENT.md การตรวจสถานะกับหลักฐานเกิดตอนค้น
ไม่ลดอันดับผลค้น ตรวจ secret เฉพาะการบันทึกผ่าน MCP ข้อเสนอเดิมมาจาก [[provider-neutral-memory]]

## 4. พจนานุกรมของ vault — รวมใน branch งานแล้ว 18 ธ.ค. 2026

ดู [[unmerged-branches]]

## 5. SessionStart hook สำหรับ cloud session — ทำแล้ว (#13)

`.claude/hooks/session-start.sh` รัน `.devcontainer/setup.sh` ใน cloud session
ที่ยังไม่รู้: Claude Code เริ่ม MCP server ก่อนหรือหลัง hook เสร็จ ถ้าก่อน session
แรกบน container ว่างจะยังต่อ `samong` ไม่ติด session ถัดไปควรได้ เพราะ container
ถูก cache หลัง hook เสร็จ — ยืนยันได้จาก session ถัดไปที่เปิดหลัง merge

## งานเพิ่ม 28 พ.ย. 2026: สำรวจโครงการผ่าน MCP (ยังไม่ปล่อย release)

เจ้าของอนุมัติให้ AI ที่เชื่อม MCP สำรวจ source หลายภาษา บันทึกความรู้ลง vault
และทำงานต่อข้าม session ได้ เพิ่ม `survey_project`, `read_project_file`,
`save_project_knowledge` ใน `src/mcp.rs`; กลไกอยู่ใน `src/exploration.rs`
วิธีใช้ เหตุผล และข้อจำกัดอยู่ในหัวข้อสำรวจโครงการของ `docs/AI-AGENT.md`

ความรู้และ checkpoint เป็น Markdown ไฟล์เดียวใต้ `<notes_dir>/samong-knowledge`
มีหลักฐาน path/hash/ช่วงบรรทัด ไม่ใช้ `.brain` เป็นสถานะถาวร ไม่รัน AI ใน server
และไม่เริ่ม agent อัตโนมัติตอนเพิ่ม vault การเปลี่ยน source ทำให้หลักฐานเดิม
ไม่นับเป็น coverage; ผลค้นเตือนเมื่อ hash ไม่ตรงหรือยืนยันไม่ได้ เรียก survey เพื่อดู coverage ทั้งโครงการ
ไม่มี SQL parser หรือ typed impact graph: agent เป็นผู้วิเคราะห์และเชื่อมโน้ต

เทสต์ `tests/project_exploration.rs` ตรวจหลายภาษา การอ่านต่อคนละ MCP process
การสร้าง index ใหม่ การเปลี่ยน/ลบ source การป้องกันเขียนทับ และการค้นโน้ต
จาก MCP กับ REST route ที่ search bar ใช้ ไม่แตะ registry จริง

ตรวจผ่าน: `cd web && npm run build`, `cargo test --all --locked`,
`cargo clippy --all --all-targets --locked -- -D warnings`,
`cargo fmt --all -- --check` บน Windows ด้วย Rust 1.98.1 และ Node 22.19.0
ยังไม่ได้ตรวจ compile ด้วย Rust 1.88
ติดตั้ง release binary และทดสอบ MCP/เว็บจริงแล้ว 28 พ.ย. 2026 ดู [[samong-live-mcp-validation]]
ระหว่างทดสอบพบและแก้การเปิดโน้ตบนจอแคบใน web/src/App.tsx ดู [[samong-note-opening-responsive]]

## ข้อที่จงใจไม่เสนอ

sync ข้ามเครื่อง, delete tool บน MCP, reference note ที่แก้ได้ — `AGENTS.md`
บอกว่าจะถูกปฏิเสธ "AI features" ใน Roadmap เป็น open-core ภายหลัง และเป็นการ
ตัดสินใจของเจ้าของโปรเจกต์
