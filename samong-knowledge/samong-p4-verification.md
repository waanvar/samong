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

## งานถัดไป

ตรวจผล CI ของ branch โดยเฉพาะ macOS เมื่อนำขึ้น remote ได้ ทบทวน paste เมื่อมีรุ่นที่รองรับ toolchain ปัจจุบัน ตรวจ fork และการส่ง WinGet แยกอีกครั้ง ก่อนย้ายข้อมูลจริงต้องสำรองและตรวจว่าสามารถกู้คืนข้อมูลก่อน ตาม README.md

## ไฟล์ที่เปลี่ยน

- .github/workflows/ci.yml — บรรทัด 1–460
- CHANGELOG.md — บรรทัด 1–822
- Cargo.lock — บรรทัด 1–4445
- Cargo.toml — บรรทัด 1–133
- README.md — บรรทัด 1–755
- THIRD-PARTY.md — บรรทัด 1–79
- notes/START.md — บรรทัด 1–70
- notes/handoff/open-prs.md — บรรทัด 1–70
- src/update.rs — บรรทัด 1–278
- web/package-lock.json — บรรทัด 1–1933
- .gitattributes — บรรทัด 1–22
- packaging/linux/samong.desktop — บรรทัด 1–16

## Source evidence

```json
{
  "version": 1,
  "sources": [
    {
      "path": ".github/workflows/ci.yml",
      "hash": "e1850b87fc029b2427bf969b243c0dc1470ffff07ac423425d7d8fa6301162da",
      "start_line": 1,
      "end_line": 460
    },
    {
      "path": "CHANGELOG.md",
      "hash": "2cda5b032c3d6dc090ffcf82466d9d52365557a515a9231c5d72d3a08352689e",
      "start_line": 1,
      "end_line": 822
    },
    {
      "path": "Cargo.lock",
      "hash": "e58a19b721e16f1c64fb28aaa2c60ebf139085620109dcba208e9eca6dabf850",
      "start_line": 1,
      "end_line": 4445
    },
    {
      "path": "Cargo.toml",
      "hash": "f964e848b7be8193fbaf7df1fdfb45173da19850c23c79b6a21a8fcd3aaeefde",
      "start_line": 1,
      "end_line": 133
    },
    {
      "path": "README.md",
      "hash": "7a928826791b3bf2bc2ab066dc32ccc48e2fc4360bf38d542aa4d3d55e3294ac",
      "start_line": 1,
      "end_line": 755
    },
    {
      "path": "THIRD-PARTY.md",
      "hash": "b5427d268665bc006d7594c9ae359a41dec69a5dd669b480c9e339c8360130fa",
      "start_line": 1,
      "end_line": 79
    },
    {
      "path": "notes/START.md",
      "hash": "d75df43d1fd3e1785ab7071f234ee5ace7ed8daae1e96898ba5a5fb05dff93ee",
      "start_line": 1,
      "end_line": 70
    },
    {
      "path": "notes/handoff/open-prs.md",
      "hash": "c968e6bd2f9feb99d8a721960cfeba5133a6f564f03906635675ec8614946464",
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
      "hash": "a812059679f794ab40fa55251af21f0c294eb9c64286864dff4f5a4cdb257182",
      "start_line": 1,
      "end_line": 1933
    },
    {
      "path": ".gitattributes",
      "hash": "6698d6e908f4ca6d323a093e6bae29f0e8545eb6ea26c347898c78fdd069e1f0",
      "start_line": 1,
      "end_line": 22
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
