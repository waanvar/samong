# เมนูสภาพ vault — VaultHealth

สำรวจ source ปัจจุบันผ่าน MCP วันที่ 28 พ.ย. 2026

## Requestและหน้าจอ

เมื่อvaultเปลี่ยนเรียกapi.doctor → GET/api/vaults/{vault}/doctor ใช้cancelledflagกันผลของcomponentที่unmount;แสดงloading/errorก่อนreport เป็นsheetrole=dialog ปิดด้วยbackdrop,CloseหรือEscape

สรุปproject/reference/skipped,manifestdescription/version/license/source,notes_dir,follow_gitignore และ include_roots present/missing แสดงกราฟแท่ง6directoriesแรกของskipped_by_dirเทียบกับค่าสูงสุด

ถ้าreport.embeddings=nullจะไม่แสดงsemanticเพื่อไม่โฆษณาฟีเจอร์ที่binaryไม่มี ถ้ามีรายงานcount/model/missing project/reference ชื่อโน้ตกำกวมแสดงkeysเป็นปุ่มonOpen;reference-onlycollisionsแยกคำอธิบาย

ไม่มีการแก้configหรือสร้างembeddingจากsheetนี้ รายงานอาจtruncatedตามscope.auditแต่componentที่อ่านนี้ไม่มีบรรทัดเฉพาะบอกtruncated จึงควรอ่านAPIflagประกอบเมื่อvaultใหญ่มาก

## ไฟล์ที่อ่าน

- web/src/components/VaultHealth.tsx — บรรทัด 1–225

## ความเชื่อมโยง

- [[samong-module-server]]
- [[samong-module-scope]]
- [[samong-module-graph]]
- [[samong-module-semantic]]
- [[samong-ui-app]]

## ส่วนที่ยังไม่ทราบและข้อจำกัด

เป็นการวิเคราะห์ source แบบ static; ไม่ได้ยืนยันทุก branch ขณะรัน และไม่ถือว่าการสรุปครบไฟล์พิสูจน์พฤติกรรมครบทุก environment
## Source evidence

```json
{
  "version": 1,
  "sources": [
    {
      "path": "web/src/components/VaultHealth.tsx",
      "hash": "aa99e70466158d24d7acb104607476764f2fd9fda443221fc9521475b9c115e5",
      "start_line": 1,
      "end_line": 225
    }
  ]
}
```
