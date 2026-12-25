# ภาษา ธีม token และการ build เว็บ — UI foundations

## 18 ธ.ค. 2026 · [[samong-p3-verification]]

เพิ่มข้อความเตือนในสองภาษา

## บันทึกก่อน P3

## 18 ธ.ค. 2026 · [[samong-p2-verification]]

เพิ่ม npm test สำหรับ Draft

## บันทึกก่อน P2

สำรวจ source ปัจจุบันผ่าน MCP วันที่ 28 พ.ย. 2026

## i18n

enเป็นsourceของMessageKeyและthถูกtypecheckครบทุกkey Messageเป็นstringหรือpluralone/other pickเลือกoneเมื่อcount=1 fillแทน{params} ค่าdetectเลือกลำดับ?lang,localStorage samong-lang,navigator.languages แล้วen setLocalepersistและแจ้งlistenersผ่านuseSyncExternalStore

เมนูแปลครอบคลุมvault/search/graph/reader/editor/source/tree/health/quit ไม่มีlibraryi18nภายนอก

## CSS และbootก่อนReact

styles.cssมีtokensdarkและlightตามความหมายfound/accent/link/status/vaultidentity,fontsdisplay/UI/mono componentclassesframe/search/tree/graph/detail/reader/editor/sheet อยู่ไฟล์เดียว motionguardreducedmotion และresponsiveท้ายไฟล์1180/900/640

web/index.htmlตั้งthemeจากURL→saved→OSและlangก่อนmountเพื่อไม่flashธีมผิด ส่วนi18n.tsdetectภาษาอีกครั้ง logicnavigator.languageกับnavigator.languagesต่างกันเล็กน้อยระหว่างboot/React

## Build

package.json ใช้tsc-b +vitebuildแล้วสร้างdist/.gitkeep tsconfigstrict/noEmit/bundler/ES2022 ViteReactproxy /apiและ/wsไป127.0.0.1:3117ระหว่างdev rust-embedฝังdistตอนcompile จึงต้องbuildwebก่อนRust

การอ่านCSSรอบนี้ตรวจtokens,selectorsections,breakpointsและmotionเป็นข้อมูลdefinition ไม่ได้วัดcontrastหรือpixelทุกpropertyใหม่ ใช้DESIGN.mdและdesign_systemtestsสำหรับความสอดคล้อง

## ไฟล์ที่อ่าน

- web/src/i18n.ts — บรรทัด 1–420
- web/src/styles.css — บรรทัด 1–1467
- web/index.html — บรรทัด 1–32
- web/package.json — บรรทัด 1–30
- web/tsconfig.json — บรรทัด 1–20
- web/vite.config.ts — บรรทัด 1–13

## ความเชื่อมโยง

- [[samong-ui-app]]
- [[samong-ui-editor]]
- [[samong-ui-graph]]
- [[samong-tests-design]]
- [[samong-delivery-ci]]

## ส่วนที่ยังไม่ทราบและข้อจำกัด

เป็นการวิเคราะห์ source แบบ static; ไม่ได้ยืนยันทุก branch ขณะรัน และไม่ถือว่าการสรุปครบไฟล์พิสูจน์พฤติกรรมครบทุก environment

## Source evidence

```json
{
  "version": 1,
  "sources": [
    {
      "path": "web/src/i18n.ts",
      "hash": "8889a6f1a3ecbdf7079e916b94268925860dcb9ea316262897f8972a32c68840",
      "start_line": 1,
      "end_line": 420
    },
    {
      "path": "web/src/styles.css",
      "hash": "b35cd36e1b4ed6ccf1d0f50304f1be36eca52922c9b484e23471be6cbbc4a50c",
      "start_line": 1,
      "end_line": 1467
    },
    {
      "path": "web/index.html",
      "hash": "1b92ae84780fef88381467240c932a7a8628d5a3658768a199b9091735ffb84b",
      "start_line": 1,
      "end_line": 32
    },
    {
      "path": "web/package.json",
      "hash": "23829bab9a543d5baa8b4dca6f7386b73f48795f2519e1f9efbd14b4e091ff9b",
      "start_line": 1,
      "end_line": 30
    },
    {
      "path": "web/tsconfig.json",
      "hash": "da799df5b5c04370bf5b1f2db0e9f522779492db323540be8e1c33ca6fcf060a",
      "start_line": 1,
      "end_line": 20
    },
    {
      "path": "web/vite.config.ts",
      "hash": "58fc2128f572e181cca40d70701b66536759deb23f97ff93add656fc6f571897",
      "start_line": 1,
      "end_line": 13
    }
  ]
}
```
