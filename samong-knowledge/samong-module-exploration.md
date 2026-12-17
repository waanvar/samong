# สำรวจ source และ checkpoint แบบ Markdown

## ตรวจโค้ดวันที่ 17 ธ.ค. 2026

- survey_project คืน knowledge_directory ตาม layout รองรับ UTF-8 และ TIS-620/Windows-874 ในไฟล์ข้อความบางนามสกุลที่ไม่เกิน 1 MiB ใช้ hash ของไบต์ต้นฉบับ ข้าม .samong และโฟลเดอร์พักระหว่างย้าย

## บันทึกเดิมวันที่ 28 พ.ย. 2026

survey เดินrootแยกจากnotes_dir เคารพgitignore/.samongignoreแต่ไม่global/parentignore; includehidden config แต่ prune dependencies/build/knowledge/env/privatekey, ไม่ตามsymlink, จำกัด100000entriesและUTF8<=1MiB. ไม่allowlistextension จึงอ่านภาษาไม่รู้จักได้; languagehintไม่ใช่parser. readตรวจrelativepath/canonicalcontainment/symlinkทุกcomponent/reference/ignore, อ่าน1–200lines ข้อความ<=32KiBและคืนblake3hash/nextline; ไม่markprogressเอง. saveรับ1–100ranges ตรวจsourcehash/linecountก่อนเขียนเฉพาะsearchable samong-knowledgeใต้notesroot ผ่านsave_note concurrency/atomicwrite/reindex. metadata version1อยู่ Source evidence JSONในMarkdown, CRLFnormalizeเฉพาะการอ่านmetadata. surveyรวมช่วงhashปัจจุบันหาfirstgap; hashเปลี่ยนเริ่มpendingและแสดงstalenotes, sourceหาย/excludedรายงานแยก. เก็บความคืบหน้าที่agentรับรอง ไม่ตรวจความถูกต้องของบทสรุป และgeneral searchยังไม่ติดfreshnesslabel. filesystemไม่ใช่snapshotทั้งrepo.

## ไฟล์ที่อ่าน

- src/exploration.rs — บรรทัด 1–581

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
      "hash": "e07ac2a172c9aa6bf356f3a7f644d02a531965e370331ea043486b861d38bd97",
      "start_line": 1,
      "end_line": 581
    }
  ]
}
```
