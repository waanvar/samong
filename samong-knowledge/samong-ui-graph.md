# แผนที่ความรู้และการเลือกโน้ต — GraphCanvas

สำรวจ source ปัจจุบันผ่าน MCP วันที่ 28 พ.ย. 2026

## Input และ layout

api.graph(vaultหรือundefinedเมื่อallVaults) → nodes/edges คำนวณdegree จากedges nodeidอาจqualifiedvault/path แยกกลับvault/keyสำหรับonSelect จัดgroupด้วยfolderหรือvault เลือก10groupที่ใหญ่เป็นanchorsแล้วใช้d3 force charge/link/center/collide/groupX/Y

referencehiddenเป็นค่าเริ่มต้นแต่คงownnotesและone-hopneighborsของownnotes ไม่ใช่ลบreferenceทุกจุด ปุ่มlegendแสดงreferenceเพิ่ม ไม่มีการเปลี่ยนขอบเขตsearch/indexจากปุ่มนี้

## Render และ interaction

วาดCanvas2DตามDPR สีvault4สีfixedห้ามcycleเกิน4ใช้neutral missingเป็นเส้นประ,referenceวงกลวง degreeเพิ่มradiusถึงcap12; matchedทำnodeอื่นdim0.1;selectedแสดงเพื่อนบ้านและlabel

fitToNodesอัตโนมัติขณะsimulationtickก่อนผู้ใช้pan/zoom/drag ครั้งแรก หลังจากนั้นกล้องเป็นของผู้ใช้ schedulePaintใช้RAF และpaintNowใช้ตรงสำหรับresize/visibilitychange แยกเพื่อไม่ให้backgroundtabค้างว่าง

คลิกnodeที่ไม่missing → onSelect(vault,key); pointerdragตรึงfx/fyชั่วคราว พื้นว่างpan wheelzoomclamp0.25–4 flyToเลื่อนselection420msหรือทันทีเมื่อreducedmotion

## สิ่งที่ต้องตรวจเพิ่ม

selected/matchedเทียบkeyที่ไม่qualifiedในหลายจุด จึงควรทดสอบข้ามvaultเมื่อมีpathชื่อเดียวกัน GraphlegendindexของusedVaultsกับcolorOfที่ใช้vaultsทั้งหมดอาจต่างเมื่อบางvaultไม่อยู่ในภาพ; sourceบางเงื่อนไข !node.x ข้ามค่าพิกัด0 ต้องตรวจruntimeผลจริง ไม่กล่าวเป็นการวัดperformance

Canvasมีroleimgและaria-label ทางเปิดโน้ตด้วยkeyboardหลักคือsearch/tree ไม่ได้มีtabindexต่อnode

## ไฟล์ที่อ่าน

- web/src/components/GraphCanvas.tsx — บรรทัด 1–688

## ความเชื่อมโยง

- [[samong-module-server]]
- [[samong-module-graph]]
- [[samong-ui-app]]
- [[samong-ui-tree]]
- [[samong-web-search-flow]]

## ส่วนที่ยังไม่ทราบและข้อจำกัด

เป็นการวิเคราะห์ source แบบ static; ไม่ได้ยืนยันทุก branch ขณะรัน และไม่ถือว่าการสรุปครบไฟล์พิสูจน์พฤติกรรมครบทุก environment
## Source evidence

```json
{
  "version": 1,
  "sources": [
    {
      "path": "web/src/components/GraphCanvas.tsx",
      "hash": "693014201bec845f34105b28be31852dfa0385e1600981e3acd504ae276100aa",
      "start_line": 1,
      "end_line": 688
    }
  ]
}
```
