# สำรวจ source และ checkpoint แบบ Markdown

สำรวจ source ปัจจุบันผ่าน MCP วันที่ 28 พ.ย. 2026

survey เดินrootแยกจากnotes_dir เคารพgitignore/.samongignoreแต่ไม่global/parentignore; includehidden config แต่ prune dependencies/build/knowledge/env/privatekey, ไม่ตามsymlink, จำกัด100000entriesและUTF8<=1MiB. ไม่allowlistextension จึงอ่านภาษาไม่รู้จักได้; languagehintไม่ใช่parser. readตรวจrelativepath/canonicalcontainment/symlinkทุกcomponent/reference/ignore, อ่าน1–200lines ข้อความ<=32KiBและคืนblake3hash/nextline; ไม่markprogressเอง. saveรับ1–100ranges ตรวจsourcehash/linecountก่อนเขียนเฉพาะsearchable samong-knowledgeใต้notesroot ผ่านsave_note concurrency/atomicwrite/reindex. metadata version1อยู่ Source evidence JSONในMarkdown, CRLFnormalizeเฉพาะการอ่านmetadata. surveyรวมช่วงhashปัจจุบันหาfirstgap; hashเปลี่ยนเริ่มpendingและแสดงstalenotes, sourceหาย/excludedรายงานแยก. เก็บความคืบหน้าที่agentรับรอง ไม่ตรวจความถูกต้องของบทสรุป และgeneral searchยังไม่ติดfreshnesslabel. filesystemไม่ใช่snapshotทั้งrepo.

## ไฟล์ที่อ่าน

- src/exploration.rs — บรรทัด 1–492

## ความเชื่อมโยง

- [[samong-module-mcp]]
- [[samong-module-ops]]
- [[samong-module-scope]]
- [[samong-tests-mcp]]
- [[samong-coverage-report]]

## ส่วนที่ยังไม่ทราบและข้อจำกัด

เป็นการวิเคราะห์ source แบบ static; ไม่ได้ยืนยันทุก branch ขณะรัน และไม่ถือว่าการสรุปครบไฟล์พิสูจน์พฤติกรรมครบทุก environment
## Source evidence

```json
{
  "version": 1,
  "sources": [
    {
      "path": "src/exploration.rs",
      "hash": "7245ca687e6574c66ee142795991d13e92a4935ad3ac6787c8e37b83f3fa8bd5",
      "start_line": 1,
      "end_line": 492
    }
  ]
}
```
