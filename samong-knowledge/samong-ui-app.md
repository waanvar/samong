# เมนูหลักและสถานะหน้าจอ — App.tsx

## 18 ธ.ค. 2026 · [[samong-p3-verification]]

ใช้ชื่อ vault ร่วมกับ path ในกราฟรวม

## บันทึกก่อน P3

## 18 ธ.ค. 2026 · [[samong-p2-verification]]

เมื่อบันทึกล้มเหลวจะเก็บร่างและหยุดการเปลี่ยนโน้ตหรือ vault

## บันทึกก่อน P2

สำรวจ source ปัจจุบันผ่าน MCP วันที่ 28 พ.ย. 2026

## เมนูและการไหลของข้อมูล

bootเรียก api.vaults แล้วโหลด notes ของแต่ละvault เลือกตัวแรก เมนูเลือกvaultใช้ switchVault ล้างnote/content/links/reader แล้ว refreshnotes; เพิ่มvaultใช้promptpath/name → POST/api/vaults → เพิ่มรายการและswitch

SearchPanel,NoteTree,GraphCanvas และlinks ใช้ openNote ร่วมกัน: clearautosavetimer,พยายามsaveโน้ตเก่าที่dirty,GETnote,ตั้งkey/reference/source/content,dirtyfalse,refreshlinks และเปิดreaderเมื่อmax900px

## บันทึก สร้าง ลบ และปิด

scheduleSaveเปลี่ยนcontent/dirtyและตั้งtimer900msผูกvault/keyเดิม saveNow PUTbodyMarkdown,อ่านsaved/indexed,refreshnotes/links/revision ถ้าreadonlyจะreturn Ctrl/Cmd+Sเรียกทันที

createNoteใช้keyForTitle → PUTหัวข้อMarkdown → refresh/open → reader; deleteNoteใช้confirm → DELETE → refresh → เตือนdangling → clearselection

Quitใช้confirm → POSTshutdown แล้วแสดงstopped ไม่ได้เป็นแค่ปิดbrowser Themeเปลี่ยนDOMdatasetและlocalStorage; languageใช้i18nsetLocale; Allvaultsแสดงเมื่อมีมากกว่าหนึ่งvault; Healthเป็นsheet; readerเปิดWrite/Both/ReadและEscกลับmap

## Link และ realtime

followWikilinkresolve titleหรือkeyในnotesByVault ถ้าprefixเป็นregisteredvaultให้เปิดtargetvault ไม่พบlocaltargetจะcreateNote WebSocketeventรีเฟรชnotes/graphlinks และreloadcontentเมื่อไม่dirty

## จุดต้องยืนยันเพิ่ม

saveNowจับerrorโดยไม่throw ดังนั้น openNoteอาจดำเนินต่อหลังsaveล้ม; switchVault/quitไม่ได้awaitflushในfunctionนั้น ต้องทดสอบdata-loss/การสลับเร็วอย่างระมัดระวัง ไม่ได้จำลองการสูญข้อมูลในรอบสำรวจ

ชื่อซ้ำfollowWikilinkใช้findตัวแรก และปุ่มcreateผ่านPUTอาจทับpathที่มีอยู่ถ้าการค้นไม่แสดงชื่อเดิม ต้องพิจารณาguardในงานแก้ถัดไป

## ไฟล์ที่อ่าน

- web/src/App.tsx — บรรทัด 1–526

## ความเชื่อมโยง

- [[samong-ui-editor]]
- [[samong-ui-tree]]
- [[samong-ui-graph]]
- [[samong-ui-health]]
- [[samong-web-search-flow]]
- [[samong-module-server]]
- [[samong-ui-support]]

## ส่วนที่ยังไม่ทราบและข้อจำกัด

เป็นการวิเคราะห์ source แบบ static; ไม่ได้ยืนยันทุก branch ขณะรัน และไม่ถือว่าการสรุปครบไฟล์พิสูจน์พฤติกรรมครบทุก environment

## Source evidence

```json
{
  "version": 1,
  "sources": [
    {
      "path": "web/src/App.tsx",
      "hash": "acd0fc444a250efb120bb1023ba74bd723be5c70259a77d2820c7168b2d3d1e8",
      "start_line": 1,
      "end_line": 526
    }
  ]
}
```
