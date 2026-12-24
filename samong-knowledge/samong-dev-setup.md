# สภาพแวดล้อมพัฒนาและสัญญาการทำงาน

## 19 ธ.ค. 2026 · [[samong-p4-verification]]

กำหนด samong.desktop เป็น LF แม้ checkout บน Windows

## บันทึกก่อน P4

## ตรวจโค้ดวันที่ 17 ธ.ค. 2026

- กันรายการไฟล์ packaging ชั่วคราวออกจาก Git

## บันทึกเดิมวันที่ 28 พ.ย. 2026

AGENTS เป็นกฎกลางและ CLAUDE import กฎเดียวกัน. .mcp.json เรียก samong-mcp ผ่าน PATH. Devcontainer Ubuntu 24.04 ใช้ Node 22/Rust สร้าง web ก่อน debug binaries และ register vault ใน container; session hook ทำเฉพาะ CLAUDE_CODE_REMOTE=true. ห้ามนำขั้น setup ที่แตะ registry ไปใช้ทดสอบเครื่องจริงโดยไม่มี isolation. gitignore กัน target/.brain/dist/node_modules และ state ส่วนตัว; gitattributes กำหนด LF เฉพาะไฟล์ shell/AUR และ binary assets. แบบฟอร์ม bug ขอ version/install/OS/expected/actual/fresh vault และแยก security; proposal ขอปัญหา ผลกระทบ ข้อจำกัด; PR ขอ regression test และสี่ checks. permissions ใน .claude เป็น config ของเครื่องมือนั้น ไม่ใช่คำสั่งให้เรียก publish.

## ไฟล์ที่อ่าน

- .claude/hooks/session-start.sh — บรรทัด 1–21
- .claude/settings.json — บรรทัด 1–43
- .devcontainer/devcontainer.json — บรรทัด 1–23
- .devcontainer/setup.sh — บรรทัด 1–62
- .gitattributes — บรรทัด 1–22
- .gitignore — บรรทัด 1–23
- .mcp.json — บรรทัด 1–7
- AGENTS.md — บรรทัด 1–86
- CLAUDE.md — บรรทัด 1–7
- .github/ISSUE_TEMPLATE/bug_report.yml — บรรทัด 1–101
- .github/ISSUE_TEMPLATE/change_proposal.yml — บรรทัด 1–80
- .github/ISSUE_TEMPLATE/config.yml — บรรทัด 1–15
- .github/PULL_REQUEST_TEMPLATE.md — บรรทัด 1–39

## ความเชื่อมโยง

- [[samong-delivery-ci]]
- [[samong-docs-history]]

## ส่วนที่ยังไม่ทราบและข้อจำกัด

เป็นการวิเคราะห์ source แบบ static; ไม่ได้ยืนยันทุก branch ขณะรัน และไม่ถือว่าการสรุปครบไฟล์พิสูจน์พฤติกรรมครบทุก environment

## Source evidence

```json
{
  "version": 1,
  "sources": [
    {
      "path": ".claude/hooks/session-start.sh",
      "hash": "8fc74f0cfd41b93380471699da2e86f206798e194599649ec53ab8b641130fa6",
      "start_line": 1,
      "end_line": 21
    },
    {
      "path": ".claude/settings.json",
      "hash": "231e7afff5aeac72f144bc65ef47f3d6ae92ca49d0751c0dd0585561f418f95d",
      "start_line": 1,
      "end_line": 43
    },
    {
      "path": ".devcontainer/devcontainer.json",
      "hash": "c7d7c748fb2786b07ea2f28792c736b645957d472ce1ef10dab90f8bb7f12bdb",
      "start_line": 1,
      "end_line": 23
    },
    {
      "path": ".devcontainer/setup.sh",
      "hash": "8c22e0cdedc5b91df44578586e85f095cca661f404e88b7d2409e8345ef94da5",
      "start_line": 1,
      "end_line": 62
    },
    {
      "path": ".gitattributes",
      "hash": "6698d6e908f4ca6d323a093e6bae29f0e8545eb6ea26c347898c78fdd069e1f0",
      "start_line": 1,
      "end_line": 22
    },
    {
      "path": ".gitignore",
      "hash": "2ffbc7d275495f0c7eca19e54e1673fdf290fd6c9f91568dddbee31afac8173f",
      "start_line": 1,
      "end_line": 23
    },
    {
      "path": ".mcp.json",
      "hash": "d6798220886704dd29ee9fc403ab2dad7a7ad7cc9ba3e61ab6ed17607362e45b",
      "start_line": 1,
      "end_line": 7
    },
    {
      "path": "AGENTS.md",
      "hash": "a0a2e216aa520fd310eeef32d061599e80e99ca465ecf07804701ae405bb7ffd",
      "start_line": 1,
      "end_line": 86
    },
    {
      "path": "CLAUDE.md",
      "hash": "0f993f44f016458af94f0d0df23cf7aa08c287e0e0d677569746b4ba3f43d71e",
      "start_line": 1,
      "end_line": 7
    },
    {
      "path": ".github/ISSUE_TEMPLATE/bug_report.yml",
      "hash": "2c86a0c2616b8578a2442672e1f9bbb111503b83e8e18de209f93f1fd5998340",
      "start_line": 1,
      "end_line": 101
    },
    {
      "path": ".github/ISSUE_TEMPLATE/change_proposal.yml",
      "hash": "d0b4c4a3dfac27f8cca8869035ff7a961ace8bedfaa3af51bc74897dc24042f0",
      "start_line": 1,
      "end_line": 80
    },
    {
      "path": ".github/ISSUE_TEMPLATE/config.yml",
      "hash": "9e5a5d84aadddc5723396cbef35c48d0fa36a98c9c4efda4000e24d8180ca10b",
      "start_line": 1,
      "end_line": 15
    },
    {
      "path": ".github/PULL_REQUEST_TEMPLATE.md",
      "hash": "0f73c30be0690c114c24ddecd0aa9561a56ad808b794f8b9902a7622a18c2340",
      "start_line": 1,
      "end_line": 39
    }
  ]
}
```
