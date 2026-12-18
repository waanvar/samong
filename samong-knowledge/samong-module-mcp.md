# เครื่องมือ AI ผ่าน stdio — MCP module

## 18 ธ.ค. 2026 · [[samong-p3-verification]]

MCP เตือนสถานะและหลักฐานในผลค้น พร้อมปฏิเสธการบันทึก credential ที่ตรวจพบ

## บันทึกก่อน P3

## 18 ธ.ค. 2026 · [[samong-p2-verification]]

read_note ตาม section ไม่ส่ง base_hash

## บันทึกก่อน P2

## ตรวจโค้ดวันที่ 17 ธ.ค. 2026

- คำแนะนำตอน initialize ให้ค้นโน้ตแล้วเปิด source เพื่อตรวจคำตอบ อ้างบรรทัดสำหรับคำถามเทคนิค และแยกผลที่ทดสอบจริงออกจากข้อสันนิษฐาน

## บันทึกเดิมวันที่ 28 พ.ย. 2026

## Protocol และ tools

handle_line รับ JSON-RPC หนึ่งบรรทัดต่อข้อความ รองรับ initialize,ping,tools/list,tools/call; notificationsไม่มีidไม่ตอบ malformedJSONข้าม unknownmethodคืน -32601 toolerrorคืนcontentและisErrorแทนprotocolerror initialize echo protocolversionและส่งINSTRUCTIONSกลางข้ามprovider

เครื่องมือจริง9ตัวคือ list_vaults,list_notes,read_note,save_note,search_notes,get_links,survey_project,read_project_file,save_project_knowledge ไม่มีdelete (ข้อความ erase_everything ในท้ายไฟล์เป็น negative test ไม่ใช่tool)

## การอ่านเขียน

read_note ตรวจpathและไฟล์ อ่านMarkdown เตรียมprovenance; editableคืนbase_hash ส่วนreferenceคืนป้ายreadonlyโดยไม่ให้hash save_noteห้ามreferenceและhashheaderที่เผลอecho ต้องมีbase_hashตรงbytesปัจจุบันเมื่อแก้เดิม; ถ้าส่งhashแต่ไฟล์หายก็ปฏิเสธ สร้างparent,atomicwrite,reindex แล้วรายงาน

save_project_knowledge parseevidence → exploration.prepare_note → tool_save_note จึงใช้guardและindexingเดียวกัน ส่วน survey/readsource เป็นlocalfilesystem ไม่มีbackgroundagent

## Query และลิงก์

search_notes default8 limitclamp1–100 ค้นvaultเดียวหรือทั้งหมด,reindex,ops.search_vault,เรียงscoreรวมและtruncateรวม แปลงsnippetHTMLboldเป็นMarkdownbold get_linksอ้างkeyฝั่งoutgoing แต่incomingตามtitle ตัดselflinkและรวมcrossvaultbacklinks

ข้อจำกัด: hashcheckและwriteเป็นคนละขั้น (optimistic concurrency ไม่ใช่CASfilesystemทุกprocess); existing save_note ไม่รับประกันปลายทางอยู่scopeผลค้น ต่างจาก save_project_knowledge ที่preflightเพิ่ม

## ไฟล์ที่อ่าน

- src/mcp.rs — บรรทัด 1–856

## ความเชื่อมโยง

- [[samong-project-discovery]]
- [[samong-module-ops]]
- [[samong-module-registry]]
- [[samong-module-vault]]
- [[samong-module-search]]

## ส่วนที่ยังไม่ทราบและข้อจำกัด

เป็นการวิเคราะห์ source แบบ static; ไม่ได้ยืนยันทุก branch ขณะรัน และไม่ถือว่าการสรุปครบไฟล์พิสูจน์พฤติกรรมครบทุก environment

## Source evidence

```json
{
  "version": 1,
  "sources": [
    {
      "path": "src/mcp.rs",
      "hash": "bb8aebcfdb65e7deaef653526ead4d7bcbfffee5834a5660a5cf7cb46ff35fea",
      "start_line": 1,
      "end_line": 856
    }
  ]
}
```
