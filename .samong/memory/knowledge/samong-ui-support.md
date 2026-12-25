# Markdown ภาษา สัญลักษณ์ และ WebSocket — UI support

สำรวจ source ปัจจุบันผ่าน MCP วันที่ 28 พ.ย. 2026

## Renderingและการแจ้งเปลี่ยน

markdown.tsแทนwikilinkด้วยa.wikilinkและdata-target → marked.parse(gfm,breaks) → DOMPurify.sanitize(ADD_ATTR:data-target) outlineคืนheadinglevel,text,line แยกจากrender แพตเทิร์นwikilinkฝั่งTSยังไม่มีข้อห้ามnewlineตรงกับRust จึงเป็นจุดที่ต้องตรวจความสอดคล้อง

ws.tsเลือกws/wssตามlocation,รับJSONChangeEventหรือข้ามframeผิดรูปแบบ,reconnectเริ่ม2sแล้วทวีสูงสุด15s resetretryเมื่อopen;cleanupตั้งclosedและclose ไม่ส่งเนื้อหาโน้ตผ่านchannelนี้

## Componentsและboot

main.tsxโหลดfontweightsที่กำหนดกับstylesและmountAppในReact.StrictMode SourceBadgeไม่แสดงเมื่อsource=null ไม่ตัดlicenseและใช้licenceUnstatedเมื่อว่าง

SamongMarkเป็นSVGgeometry4nodesใช้CSSvariables;SamongWordmarkเป็นoutlinedpathsจากBaiJamjureeและcapheight ไม่มีการโหลดฟอนต์เพื่อrenderชื่อแบรนด์เอง อยู่ภายใต้ข้อกำหนดแบรนด์แยกจากApachecode

ไม่มีการrequestLLMหรือaccountจากโมดูลเล็กเหล่านี้

## ไฟล์ที่อ่าน

- web/src/markdown.ts — บรรทัด 1–32
- web/src/ws.ts — บรรทัด 1–38
- web/src/main.tsx — บรรทัด 1–20
- web/src/components/SourceBadge.tsx — บรรทัด 1–27
- web/src/components/SamongMark.tsx — บรรทัด 1–28
- web/src/components/SamongWordmark.tsx — บรรทัด 1–34

## ความเชื่อมโยง

- [[samong-ui-app]]
- [[samong-ui-editor]]
- [[samong-module-provenance]]
- [[samong-module-server]]
- [[samong-site-brand]]

## ส่วนที่ยังไม่ทราบและข้อจำกัด

เป็นการวิเคราะห์ source แบบ static; ไม่ได้ยืนยันทุก branch ขณะรัน และไม่ถือว่าการสรุปครบไฟล์พิสูจน์พฤติกรรมครบทุก environment
## Source evidence

```json
{
  "version": 1,
  "sources": [
    {
      "path": "web/src/markdown.ts",
      "hash": "0180cb7a3302ee3aeec428afedb9105455de35c2e2c05f97fce719a56a9b0ddb",
      "start_line": 1,
      "end_line": 32
    },
    {
      "path": "web/src/ws.ts",
      "hash": "925a3339e0cbfa2337b9aa51f054b938efcfd3179d0454e888d0c5255077beab",
      "start_line": 1,
      "end_line": 38
    },
    {
      "path": "web/src/main.tsx",
      "hash": "2a74bc95fc517d1a614cb90e0c99d9eebdc2caafe83e6a9b0c3a973e97377e32",
      "start_line": 1,
      "end_line": 20
    },
    {
      "path": "web/src/components/SourceBadge.tsx",
      "hash": "06fb1d9317687028f03a9bea0c91b2be39557b426c8ba0a9b3a222e82d1244ac",
      "start_line": 1,
      "end_line": 27
    },
    {
      "path": "web/src/components/SamongMark.tsx",
      "hash": "ec7b7c598ee4049797c35eb13894ab539e6c176987b09738fc6a2cf7dc3c884f",
      "start_line": 1,
      "end_line": 28
    },
    {
      "path": "web/src/components/SamongWordmark.tsx",
      "hash": "5eb4f3574ae48b33cb8cb0cbc7acc1e8bd455dd22fbda0685346ba9965982cad",
      "start_line": 1,
      "end_line": 34
    }
  ]
}
```
