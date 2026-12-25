# การตัดสินใจ งานส่งต่อ และข้อมูลที่อาจล้าสมัย

## 19 ธ.ค. 2026 · [[samong-p4-verification]]

ตรวจสถานะงานเดิมด้วยสำเนาไบนารีสองรุ่นแล้ว

## บันทึกก่อน P4

## 18 ธ.ค. 2026 · [[samong-p3-verification]]

ทำข้อเสนอ 1–3 แล้วใน branch งาน

## บันทึกก่อน P3

## 18 ธ.ค. 2026 · [[samong-p2-verification]]

phase12 แยก registry ต่อกรณีทดสอบ • พจนานุกรมเฉพาะ vault และการอ่านตามหัวข้อรวมเข้า branch แล้ว • รวมสามสาขาที่ค้างในเครื่องแล้ว

## บันทึกก่อน P2

สำรวจ source ปัจจุบันผ่าน MCP วันที่ 28 พ.ย. 2026

provider-neutral-memory active อธิบายAGENTSสำเนาเดียว+MCPinstructions+dateddecision/handoff และความขัดแย้งที่base_hashแก้ไม่ได้. tokenizer findingsวัดบนad7e98b: Thai newmmได้, CJKทั้งประโยค, combining marks/NFDแตก, accent/stemming/camelCaseไม่ทำ; NFC/combining marks/CJKbigram เป็นข้อเสนอ. unmerged-branches ณ5พ.ย. แนะนำbrew docs→user-dictionary→read-section; ยังไม่ได้ตรวจ git remoteสถานะวันนี้. read-section proposalต้องไม่คืนbase_hashเมื่ออ่านบางส่วน. open-prs statusdone รายงาน0.7.0 released6พ.ย. โดย START เดิมมีคำว่าไม่ปล่อยในลิงก์ (แก้ทางเข้าในรอบนี้แล้ว): ใช้โน้ตละเอียดเป็นประวัติ ไม่ถือSTARTเป็นrelease statusสด. Draft skillupdateอยู่นอกrepo ยังไม่ยืนยันเจ้าของนำไปใช้และมีคำว่าUnreleasedที่เก่ากว่า0.7.0. flaky-phase12 มีenvraceสมมติฐานและTantivy watcher raceที่แก้แล้ว แต่ยังไม่พิสูจน์สาเหตุเดียวกัน. next-features: superseded labels, stalepathdoctor, secretpattern rejection, dictionary ยังเสนอ; hookทำแล้วแต่startuporderไม่ทราบ. Project exploration28พ.ย.เป็นlocalunreleased. บันทึกนี้ไม่ merge branch ไม่ปิดงานค้างโดยอนุมาน.

## ไฟล์ที่อ่าน

- notes/decisions/provider-neutral-memory.md — บรรทัด 1–71
- notes/drafts/samong-context-skill-update.md — บรรทัด 1–86
- notes/findings/tokenizer-beyond-thai.md — บรรทัด 1–71
- notes/handoff/flaky-phase12.md — บรรทัด 1–44
- notes/handoff/next-features.md — บรรทัด 1–52
- notes/handoff/open-prs.md — บรรทัด 1–70
- notes/handoff/unmerged-branches.md — บรรทัด 1–65

## ความเชื่อมโยง

- [[samong-docs-history]]
- [[samong-module-thai]]
- [[samong-module-mcp]]
- [[samong-tests-search]]

## ส่วนที่ยังไม่ทราบและข้อจำกัด

เป็นการวิเคราะห์ source แบบ static; ไม่ได้ยืนยันทุก branch ขณะรัน และไม่ถือว่าการสรุปครบไฟล์พิสูจน์พฤติกรรมครบทุก environment

## Source evidence

```json
{
  "version": 1,
  "sources": [
    {
      "path": "notes/decisions/provider-neutral-memory.md",
      "hash": "336d1512d9ecc1b55067c4b9a273f01800d093ed67747027dec09d897e5574be",
      "start_line": 1,
      "end_line": 71
    },
    {
      "path": "notes/drafts/samong-context-skill-update.md",
      "hash": "afd13ff616db706ec644c1e1e801558714d1f476302ce837ce21951c0eb9f1a2",
      "start_line": 1,
      "end_line": 86
    },
    {
      "path": "notes/findings/tokenizer-beyond-thai.md",
      "hash": "f5823f17e06b506e397ccbd50349a3be1392fe2a7e32f82035dd4662eb1037aa",
      "start_line": 1,
      "end_line": 71
    },
    {
      "path": "notes/handoff/flaky-phase12.md",
      "hash": "b6841111acca2f308357a098d43dcbd795d98e2abc2f776479ca684190949af7",
      "start_line": 1,
      "end_line": 44
    },
    {
      "path": "notes/handoff/next-features.md",
      "hash": "0286d4b025a791ff9ba2aafaf2cb014d98260b2c23f9ef93598d55cbe80f46e5",
      "start_line": 1,
      "end_line": 52
    },
    {
      "path": "notes/handoff/open-prs.md",
      "hash": "7e99c4e9f291fb4f7d1e55e52e09a5ef1bdf2ceb5f751f3d191f534ed417f14c",
      "start_line": 1,
      "end_line": 70
    },
    {
      "path": "notes/handoff/unmerged-branches.md",
      "hash": "60870167c010a39bf27a786451983a737e6c545f35156deb7e7519297f150a6c",
      "start_line": 1,
      "end_line": 65
    }
  ]
}
```
