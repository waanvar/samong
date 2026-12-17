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
      "hash": "6f780051a12887ce6e88ffde02ea02c6e80a1123308dff2dacbd2bfaf4c0542c",
      "start_line": 1,
      "end_line": 32
    },
    {
      "path": "web/src/ws.ts",
      "hash": "a507bb83991d6b0d1d4d9bda63bd1c32d5f387ed4338cd003ef956862293e0d9",
      "start_line": 1,
      "end_line": 38
    },
    {
      "path": "web/src/main.tsx",
      "hash": "caacf3e2073d2938f4bc76bb5443c6e3825a7d81e5cb1becbeeb43044364119e",
      "start_line": 1,
      "end_line": 20
    },
    {
      "path": "web/src/components/SourceBadge.tsx",
      "hash": "d795ab7602a4340c25e288a692705675c008833b81e9cd9dbd80fed16d1e7509",
      "start_line": 1,
      "end_line": 27
    },
    {
      "path": "web/src/components/SamongMark.tsx",
      "hash": "3d998cad5972dbc92acffee6ae2bf561caed14c3f3b1574dd0b6ac66cde1ae08",
      "start_line": 1,
      "end_line": 28
    },
    {
      "path": "web/src/components/SamongWordmark.tsx",
      "hash": "e5508d95102eef430d06c0d4252c593b5aaf589e7b0478377f43bd007f13b7b6",
      "start_line": 1,
      "end_line": 34
    }
  ]
}
```
