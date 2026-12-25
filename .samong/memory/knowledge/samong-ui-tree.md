# รายการโน้ตและโฟลเดอร์ — NoteTree

สำรวจ source ปัจจุบันผ่าน MCP วันที่ 28 พ.ย. 2026

## การจัดกลุ่ม

buildTreeแยกkeyด้วย/ สะสมfolder.total จัดโน้ตตามpathจากAPI compressBranchยุบchainที่มีchildfolderเดียวและไม่มีnoteเป็นชื่อa/b/c โดยไม่เปลี่ยนkeyจริง rootไม่ถูกยุบ

แยกown/referenceก่อนสร้างสองtree รายการreferenceมีlockและaria label ปุ่มnoteส่งonOpen(note.key) ไม่ใช้titleเป็นidentity

collapsedเป็นSetของfolder.path ค่าเริ่มต้นinitialCollapsedเลือกfolder>25notesแต่คำนวณในuseStateinitializerครั้งแรก จึงไม่ควรสมมติว่าข้อมูลโหลดภายหลังทำให้folderใหญ่ยุบใหม่ทุกครั้ง สามารถtoggleด้วยปุ่มaria-expanded

ตัวcomponentไม่อ่านfilesystemและไม่บันทึกข้อมูล stateการยุบอยู่memory ไม่persistlocalStorageในsourceนี้

## ไฟล์ที่อ่าน

- web/src/components/NoteTree.tsx — บรรทัด 1–187

## ความเชื่อมโยง

- [[samong-ui-app]]
- [[samong-module-vault]]
- [[samong-module-scope]]

## ส่วนที่ยังไม่ทราบและข้อจำกัด

เป็นการวิเคราะห์ source แบบ static; ไม่ได้ยืนยันทุก branch ขณะรัน และไม่ถือว่าการสรุปครบไฟล์พิสูจน์พฤติกรรมครบทุก environment
## Source evidence

```json
{
  "version": 1,
  "sources": [
    {
      "path": "web/src/components/NoteTree.tsx",
      "hash": "b564b375672d781b524bbfbb916a139defd26abad7fe16e5bd0a2d455e94a863",
      "start_line": 1,
      "end_line": 187
    }
  ]
}
```
