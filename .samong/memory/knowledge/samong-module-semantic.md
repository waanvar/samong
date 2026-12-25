# Embedding แบบเลือกเปิด — semantic module

สำรวจ source ปัจจุบันผ่าน MCP วันที่ 28 พ.ย. 2026

## เงื่อนไขและโมเดล

compileเฉพาะfeaturesemantic defaultbinaryไม่มีส่วนนี้ MODEL_NAME intfloat/multilingual-e5-small,384มิติ; fastembedโหลดจากconfig_dir/models และอาจดาวน์โหลดครั้งแรก การสำรวจนี้อ่านsourceเท่านั้น ไม่โหลดmodel

## เส้นทางข้อมูล

chunkตัดไม่overlap900characters เลือกparagraph/newlineในครึ่งท้าย ถ้าไม่มีตัดhardlimit; capped200chunks จึงอาจไม่เก็บท้ายเอกสารใหญ่มาก embed_noteพ่วงtitleกับchunkแรกและเติม passage: ส่วนqueryเติม query: batch32

embed_vaultอาศัยhashจากGraph.stored_files เทียบStore.stored_hashes ข้าม unchanged และreferenceเว้นinclude_reference; referenceที่เคยembedไม่ถูกลบเพราะflagปิด removalsคือต้นทางออกscope/หาย ทำupserts/removalsเมื่อครบชุด แยกจากreindexเพื่อไม่ให้ทุกsaveต้องจ่ายเวลาembedding

rank_by_similarityโหลดallentries,query_vectorใช้Mutex singletonmodelและcachequeryล่าสุดหนึ่งรายการ แล้วใช้cosineของchunkที่ดีที่สุดต่อโน้ต sortscore/keyและtruncate ไม่ใช่ANNindex

## ยังไม่ยืนยัน

ไม่ได้รันsemanticหรือดาวน์โหลดmodel ค่า900เป็นcharacterbudgetไม่ใช่การรับประกัน512modeltokensทุกภาษา;200chunkcapเป็นขอบเขตจริงและfreshnessของvectorถูกตรวจตอนembed ไม่ได้invalidateทุกsaveโดยอัตโนมัติ

## ไฟล์ที่อ่าน

- src/semantic.rs — บรรทัด 1–523

## ความเชื่อมโยง

- [[samong-module-vectors]]
- [[samong-module-ops]]
- [[samong-module-indexer]]
- [[samong-module-eval]]

## ส่วนที่ยังไม่ทราบและข้อจำกัด

เป็นการวิเคราะห์ source แบบ static; ไม่ได้ยืนยันทุก branch ขณะรัน และไม่ถือว่าการสรุปครบไฟล์พิสูจน์พฤติกรรมครบทุก environment
## Source evidence

```json
{
  "version": 1,
  "sources": [
    {
      "path": "src/semantic.rs",
      "hash": "a02db8b72ce8efd757379bdff83212475169bf15677b9f2e87558c5d13cd0ff7",
      "start_line": 1,
      "end_line": 523
    }
  ]
}
```
