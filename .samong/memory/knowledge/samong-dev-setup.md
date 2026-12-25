# สภาพแวดล้อมพัฒนาและสัญญาการทำงาน

## 19 ธ.ค. 2026 · [[samong-p4-verification]]

กำหนด samong.desktop เป็น LF แม้ checkout บน Windows

## บันทึกก่อน P4

## ตรวจโค้ดวันที่ 17 ธ.ค. 2026

- กันรายการไฟล์ packaging ชั่วคราวออกจาก Git

## บันทึกเดิมวันที่ 28 พ.ย. 2026

AGENTS เป็นกฎกลางและ CLAUDE import กฎเดียวกัน. .mcp.json เรียก samong-mcp ผ่าน PATH. Devcontainer Ubuntu 24.04 ใช้ Node 22/Rust สร้าง web ก่อน debug binaries และ register vault ใน container; session hook ทำเฉพาะ CLAUDE_CODE_REMOTE=true. ห้ามนำขั้น setup ที่แตะ registry ไปใช้ทดสอบเครื่องจริงโดยไม่มี isolation. gitignore กัน target/.brain/dist/node_modules และ state ส่วนตัว; gitattributes กำหนด LF สำหรับต้นทางที่สำรวจข้ามระบบและแยก binary assets. แบบฟอร์ม bug ขอ version/install/OS/expected/actual/fresh vault และแยก security; proposal ขอปัญหา ผลกระทบ ข้อจำกัด; PR ขอ regression test และสี่ checks. permissions ใน .claude เป็น config ของเครื่องมือนั้น ไม่ใช่คำสั่งให้เรียก publish.

## ไฟล์ที่อ่าน

- .claude/hooks/session-start.sh — บรรทัด 1–21
- .claude/settings.json — บรรทัด 1–43
- .devcontainer/devcontainer.json — บรรทัด 1–23
- .devcontainer/setup.sh — บรรทัด 1–62
- .gitattributes — บรรทัด 1–44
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
      "hash": "20f0e860f796bb6c1663aec0c21cc5c934118fb8056beb0e0a8521d51aa19571",
      "start_line": 1,
      "end_line": 43
    },
    {
      "path": ".devcontainer/devcontainer.json",
      "hash": "e27444b5638dfba6cf1b62406c2179185013a14cbd3ca634e4219656b6062ff9",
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
      "hash": "7137ce9e6b0a98e5e466941e9229e2f27f301258962ad91a7b8950ac1303ed2d",
      "start_line": 1,
      "end_line": 44
    },
    {
      "path": ".gitignore",
      "hash": "81d667ead0a285760d3255fee44518a92b271bb3c42c15029dbfa69a3b419441",
      "start_line": 1,
      "end_line": 23
    },
    {
      "path": ".mcp.json",
      "hash": "75cdeada8bbb68565f4b56a42f0c9aa7661721cda3e48551869cca215d05bfc6",
      "start_line": 1,
      "end_line": 7
    },
    {
      "path": "AGENTS.md",
      "hash": "f5aea84883c8bfb3fa9c326b5b95c4f760dfbf600662868d0030aa74bb6b1147",
      "start_line": 1,
      "end_line": 86
    },
    {
      "path": "CLAUDE.md",
      "hash": "2b31727502261fb1078622fe9ce56df13fb07ce8818eda31d97a3b1dfc5d328b",
      "start_line": 1,
      "end_line": 7
    },
    {
      "path": ".github/ISSUE_TEMPLATE/bug_report.yml",
      "hash": "afe8548b0c1e4c4d82f5f5ce238d9707a1fcf9dfd8dca2448195a9a4a2d7ae37",
      "start_line": 1,
      "end_line": 101
    },
    {
      "path": ".github/ISSUE_TEMPLATE/change_proposal.yml",
      "hash": "dc74fd2c09198de6f35c3c1c04bdb3e011265c859372004f3fd0bada4e575b3e",
      "start_line": 1,
      "end_line": 80
    },
    {
      "path": ".github/ISSUE_TEMPLATE/config.yml",
      "hash": "6d8f498306671ff166d6794ac756f1ddbf6eecc095eb6d9a26ba10e1807882a2",
      "start_line": 1,
      "end_line": 15
    },
    {
      "path": ".github/PULL_REQUEST_TEMPLATE.md",
      "hash": "e4858253a9c275eca7dccf1c84adcfdb6145036cce6527884cd4fa47f8bca714",
      "start_line": 1,
      "end_line": 39
    }
  ]
}
```
