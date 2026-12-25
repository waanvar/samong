# P4 · ตรวจความพร้อมก่อนย้ายข้อมูลและออกเวอร์ชัน

ต่อจาก [[samong-p3-verification]] ใน codex/storage-handoff ไม่มีการย้ายข้อมูลจริง ติดตั้งทับโปรแกรมหลัก ส่งโค้ดขึ้น remote หรือออก release

## Dependency และเวอร์ชันขั้นต่ำ

- Tantivy 0.27.0 ใช้ lru 0.18.5 ตาม Cargo.lock แก้คำเตือน [RUSTSEC-2026-0253](https://rustsec.org/advisories/RUSTSEC-2026-0253.html)
- cargo audit ยังเตือน [paste 1.0.15](https://rustsec.org/advisories/RUSTSEC-2024-0436.html) ว่าหยุดดูแล เส้นทางคือ fastembed 5.17.4 → tokenizers 0.22.2 → paste เมื่อเปิด semantic เท่านั้น ไม่เพิ่ม ignore ทดลอง fastembed 8 แล้วพบว่า ort และ ort-sys rc.15 ต้องใช้ Rust 1.92 และ bitcannon กับ wide ต้องใช้ 1.89 และ 1.90 จึงคงรุ่นเดิมเพื่อรองรับ Rust 1.88
- npm audit fix ปรับ lockfile ของ semver 6.3.2, source-map-js 1.3.0 และ vite 6.4.6 ทั้ง npm audit และ npm audit --omit=dev ผ่านหลังติดตั้งใหม่ด้วย npm ci

## ผลตรวจ updater

ดาวน์โหลด release Windows เดิมสองรุ่น ตรวจ SHA-256 ก่อนทดลองในสำเนาแยก ตัวอัปเดต v0.6.1 รายงานสำเร็จเมื่ออัปเกรดเป็น v0.7.0 แต่ samong-app.exe และ Open Samong.exe ยังคงเป็นรุ่นเดิม

ทดสอบ src/update.rs ของ branch นี้ด้วยตัวเรียกชั่วคราวที่กำหนดเวอร์ชันต้นทางเป็น 0.6.1 เทียบกับไฟล์จาก archive v0.7.0 แล้ว SHA-256 ตรงทั้ง CLI, server, MCP, app และ Open Samong.exe ปรับให้หยุดเมื่อไฟล์ใดล้มเหลวและเปลี่ยน CLI ท้ายสุดเพื่อให้ลองซ้ำได้ ไฟล์ก่อนหน้าที่สำเร็จแล้วจะไม่ถูกย้อนกลับ ตัวอัปเดตไม่จัดการ macOS app bundle แยก

## Storage

สร้าง vault จำลองใหม่ ใช้ไบนารี v0.6.1 และ v0.7.0 ทำดัชนีและค้นหา ตรวจว่าโค้ดปัจจุบันยังอ่าน layout เก่าได้ ตรวจ dry-run โดยเทียบรายชื่อไฟล์และเนื้อหาก่อนและหลัง จากนั้นย้ายเฉพาะ fixture ตรวจเนื้อหา config, knowledge, โน้ตเดิม การค้นหา และรันซ้ำ พบ Windows error 5 ตอนเขียนดัชนีหนึ่งครั้ง กลไก retry ผ่านโดยไม่ต้องแก้ไฟล์เอง

## Packaging และ GitHub

- WinGet ตรวจ manifest 0.7.0 และตรวจซ้ำด้วย generator ผ่าน แต่ winget show หา Waanvar.Samong ไม่พบในแหล่ง winget ไม่ได้เปิดสิทธิ์ LocalManifestFiles หรือเปลี่ยนการติดตั้งเครื่องนี้
- ตรวจ archive Windows v0.7.0, metadata เว็บไซต์, ไอคอน, schema ของ server.json, generator ของ AUR และหัวข้อ release ใน CHANGELOG ผ่าน ไม่ได้รัน makepkg ใน Arch
- ตอนตรวจ origin/main ตรงกับ 1585d2f [CI](https://github.com/waanvar/samong/actions/runs/42252988954) และ [Audit](https://github.com/waanvar/samong/actions/runs/42252988901) ผ่านสำหรับ main ผลนี้ไม่ครอบคลุม branch ท้องถิ่น
- เพิ่ม matrix ทดสอบบน Ubuntu, Windows, macOS และ build UI ก่อนทดสอบ Rust บนแต่ละระบบ ยังไม่ได้รัน macOS จริง ห้ามสรุปว่าผ่านจนกว่าจะมีผล

## ผลทดสอบ P4

| ระบบ | cargo test --all --locked | cargo test --features semantic --locked |
|---|---:|---:|
| Windows x64 | 289 ผ่าน | 305 ผ่าน |
| Ubuntu 24.04 x64 ใน WSL | 292 ผ่าน | 308 ผ่าน |

ทั้งสองระบบใช้ Rust 1.88 ผ่าน Clippy ทุก target ทั้งสองโหมดและ cargo fmt ไม่มีเทสต์ที่ถูกข้ามในชุดที่รัน เว็บใช้ Node 22 บน Windows ผ่าน build และ npm test 2 รายการ ใช้ไฟล์เว็บชุดเดียวกันในการทดสอบ Linux

ทดสอบ retrieval_baseline บน Windows เพิ่มด้วย E5 ที่แคชไว้ ผลเหมือนชุดเล็กใน [[samong-p3-verification]] ที่เกณฑ์ 0.80 ถูกอันดับแรก 8 จาก 8 และไม่มีผลลวงในคำถามที่ไม่มีคำตอบ 1 ข้อ

ตรวจ cargo package ในสำเนา Linux ได้ 97 ไฟล์และคอมไพล์จากแพ็กเกจผ่าน ตรวจชุดไบนารีทดสอบ Linux และค้นหาใน vault จำลองผ่านหลังแก้ .gitattributes ให้ packaging/linux/samong.desktop ใช้ LF เสมอ เพราะ CRLF จาก Windows ทำให้ตัวตรวจ Icon=samong ล้มเหลว ตรวจ SHA-256 และโครงสร้าง archive v0.7.0 ของ Windows x64, Linux x64, macOS Intel และ Apple Silicon ผ่าน การตรวจ archive รุ่นเก่าไม่ได้ยืนยันการทำงานของ P4 บน macOS

## สถานะหลัง P4

PR #17 รวมเข้า main แล้ว CI และ Audit หลัง merge ผ่านรวมถึง macOS ดูผลตรวจ P5 และข้อจำกัดของโปรแกรมใน PATH ที่ [[samong-memory-entry]] ผลด้านบนเป็นบันทึกก่อนส่ง PR

## งานถัดไป ณ ตอนจบ P4

ตรวจผล CI ของ branch โดยเฉพาะ macOS เมื่อนำขึ้น remote ได้ ทบทวน paste เมื่อมีรุ่นที่รองรับ toolchain ปัจจุบัน ตรวจ fork และการส่ง WinGet แยกอีกครั้ง ก่อนย้ายข้อมูลจริงต้องสำรองและตรวจว่าสามารถกู้คืนข้อมูลก่อน ตาม README.md

## ไฟล์ที่เปลี่ยน

- .github/workflows/ci.yml — บรรทัด 1–466
- CHANGELOG.md — บรรทัด 1–844
- Cargo.lock — บรรทัด 1–4445
- Cargo.toml — บรรทัด 1–134
- README.md — บรรทัด 1–760
- THIRD-PARTY.md — บรรทัด 1–79
- notes/START.md — บรรทัด 1–77
- notes/handoff/open-prs.md — บรรทัด 1–70
- src/update.rs — บรรทัด 1–278
- web/package-lock.json — บรรทัด 1–1933
- .gitattributes — บรรทัด 1–44
- packaging/linux/samong.desktop — บรรทัด 1–16

## Source evidence

```json
{
  "version": 1,
  "sources": [
    {
      "path": ".github/workflows/ci.yml",
      "hash": "ecf2749eb656cd5fdafaae61df0262aabadb9fe059b48f402c887c57eaf6c636",
      "start_line": 1,
      "end_line": 466
    },
    {
      "path": "CHANGELOG.md",
      "hash": "6e724e5e4ef2b35716ddfaccfb6543401220977a13d24a0fc53f8fa3216cc3dc",
      "start_line": 1,
      "end_line": 844
    },
    {
      "path": "Cargo.lock",
      "hash": "843382d786b996d97bb71c1eb7315863ed24e710d46fd89b8c236b18c3ca9161",
      "start_line": 1,
      "end_line": 4445
    },
    {
      "path": "Cargo.toml",
      "hash": "45b292ed2aac70732bd83595f23fbc426715872d36f61ea90ed1961c0a9b5fce",
      "start_line": 1,
      "end_line": 134
    },
    {
      "path": "README.md",
      "hash": "8ad9efbcc4c58438c4ce7fe89e2b8218dddf2e5939e68f03f21830d1635f6360",
      "start_line": 1,
      "end_line": 760
    },
    {
      "path": "THIRD-PARTY.md",
      "hash": "b5427d268665bc006d7594c9ae359a41dec69a5dd669b480c9e339c8360130fa",
      "start_line": 1,
      "end_line": 79
    },
    {
      "path": "notes/START.md",
      "hash": "7e5b27cf2b1cf6016b2d5dfed889da3af417a4782e41708f064880e3c2d75e9b",
      "start_line": 1,
      "end_line": 77
    },
    {
      "path": "notes/handoff/open-prs.md",
      "hash": "7e99c4e9f291fb4f7d1e55e52e09a5ef1bdf2ceb5f751f3d191f534ed417f14c",
      "start_line": 1,
      "end_line": 70
    },
    {
      "path": "src/update.rs",
      "hash": "7dda26f096185bbbd98cd5d15543776a81184b65d6beb4245f6b80dae19b2645",
      "start_line": 1,
      "end_line": 278
    },
    {
      "path": "web/package-lock.json",
      "hash": "b9ca3dd61b53fbe16df00eea7e4fef8ebf2cbf13d511fb099dd07be11f36f763",
      "start_line": 1,
      "end_line": 1933
    },
    {
      "path": ".gitattributes",
      "hash": "7137ce9e6b0a98e5e466941e9229e2f27f301258962ad91a7b8950ac1303ed2d",
      "start_line": 1,
      "end_line": 44
    },
    {
      "path": "packaging/linux/samong.desktop",
      "hash": "98e4a81546f6c3a24a955e0b10a7f982ea187645f834ee67dde37af908708279",
      "start_line": 1,
      "end_line": 16
    }
  ]
}
```
