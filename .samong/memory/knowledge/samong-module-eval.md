# วัดคุณภาพการค้นและคำถามที่ไม่มีคำตอบ — eval module

สำรวจ source ปัจจุบันผ่าน MCP วันที่ 28 พ.ย. 2026

## Inputและvalidation

QuestionSetโหลดTOML แบบ array-of-tables ชื่อ question ask/answers โดยanswersว่างหรือไม่ใส่หมายถึงไม่มีคำตอบในvault ห้ามชุดว่าง check_againstเทียบanswersกับnote keysในscopeจริง ถ้าtypoเป็นerror ไม่คิดเป็นrankingmiss

runตั้งSearchOptions.with_limit(at)พร้อมsemanticfloor แล้วเรียกops.search_vault_explainedทุกคำถาม เก็บreturnedkeys,bestcosine,answercosine ไม่สร้างคำตอบด้วยLLM

## Metrics

rankเป็น1-basedของคำตอบแรกที่อยู่expected reciprocal_rank=1/rankหรือ0 hits_at(k)นับเฉพาะanswerableที่rank<=k MRRเฉลี่ยเฉพาะanswerableเพื่อไม่ลงโทษความรู้ที่ยอมรับว่าไม่มีคำตอบ noiseนับunanswerableที่ยังคืนผลอย่างน้อยหนึ่งรายการ

CosineSpreadแยกanswercosines,answers_missingและclosestcosineของunanswerable; gapมีเมื่อmaxnoise<minanswerและมีทั้งสองชุด sweepรันNonebaselineก่อนแล้วลองแต่ละfloor ไม่เลือกthresholdให้อัตโนมัติ และfloorsemanticไม่ลบlexicalnoise

Inline testsตรวจMRR,hit@k,noanswer,invalidkeys,emptysetและgapoverlap ผลวัดในdocsเป็นประวัติ ไม่ใช่ผลวัดใหม่บนknowledgeที่เพิ่งเพิ่ม

## ไฟล์ที่อ่าน

- src/eval.rs — บรรทัด 1–501

## ความเชื่อมโยง

- [[samong-module-cli]]
- [[samong-module-ops]]
- [[samong-docs-history]]
- [[samong-tests-search]]

## ส่วนที่ยังไม่ทราบและข้อจำกัด

เป็นการวิเคราะห์ source แบบ static; ไม่ได้ยืนยันทุก branch ขณะรัน และไม่ถือว่าการสรุปครบไฟล์พิสูจน์พฤติกรรมครบทุก environment
## Source evidence

```json
{
  "version": 1,
  "sources": [
    {
      "path": "src/eval.rs",
      "hash": "9603222928717048c689a6ae6c1be925eff087ddce7108a5784aaaa9817c4889",
      "start_line": 1,
      "end_line": 501
    }
  ]
}
```
