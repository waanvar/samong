# แผงอ่าน แก้ไข และ wikilink — Editor และ DetailPanel

สำรวจ source ปัจจุบันผ่าน MCP วันที่ 28 พ.ย. 2026

## Editor.tsx

โหมดedit/split/preview defaultsplit คำนวณrenderMarkdownเว้นedit textareaรับcontentผ่านpropsและonChangeขึ้นApp ไม่มีpersistenceเอง readOnlyปิดการแก้และdelete

suggestionตรวจข้อความก่อนcaretด้วยregex ของวงเล็บเหลี่ยมเปิดสองตัวตามด้วย query ที่ยังไม่ปิด กรองtitleแบบlowercase substring localก่อนcrossvault รวมสูงสุด12; ArrowUp/Downเลือก Enter/Tab เติม label และวงเล็บเหลี่ยมปิดสองตัว Escapeปิด เมื่อnoteKeyเปลี่ยนล้างsuggestion

previewคลิก closest a.wikilink อ่านdata-targetและonFollow title/pathไว้แยกกัน

## DetailPanel.tsx

ไม่มีnoteKeyแสดงempty;มีแล้วแสดงtitle,sourcebadge,path,readonlyflag,expand/delete ดึงforward/backlinksจากprops ชิปoutgoingแยกmissing(0keys)/ambiguous(>1) ถ้าexactหนึ่งkeyใช้onOpenKey มิฉะนั้นonFollow ส่วนincomingใช้keyและcrossvaultใช้targetstring

renderMarkdownผ่านdangerouslySetInnerHTML แต่sanitizationอยู่ในmarkdown.ts eventของDetailPanelตรวจclassบนtargetตรง ๆ ต่างจากEditorที่ใช้closest จึงควรตรวจการคลิกลิงก์ที่มีnestedmarkup

การบันทึกจริงอยู่App→REST ไม่มีINSERT/UPDATEtableธุรกิจ แสดงลิงก์เพียงความสัมพันธ์โน้ต ไม่ใช่การเรียกโค้ดอัตโนมัติ

## ไฟล์ที่อ่าน

- web/src/components/Editor.tsx — บรรทัด 1–204
- web/src/components/DetailPanel.tsx — บรรทัด 1–157

## ความเชื่อมโยง

- [[samong-ui-app]]
- [[samong-ui-support]]
- [[samong-module-server]]
- [[samong-module-vault]]

## ส่วนที่ยังไม่ทราบและข้อจำกัด

เป็นการวิเคราะห์ source แบบ static; ไม่ได้ยืนยันทุก branch ขณะรัน และไม่ถือว่าการสรุปครบไฟล์พิสูจน์พฤติกรรมครบทุก environment
## Source evidence

```json
{
  "version": 1,
  "sources": [
    {
      "path": "web/src/components/Editor.tsx",
      "hash": "d1d7f528d2946c78a5d893e4bb26611b941c1daf9aab5e62e5f9153537a06d29",
      "start_line": 1,
      "end_line": 204
    },
    {
      "path": "web/src/components/DetailPanel.tsx",
      "hash": "855d21c47ce9d1ec7a3e2ff23f5651938b5d5abddc702d88c921155740617bf9",
      "start_line": 1,
      "end_line": 157
    }
  ]
}
```
