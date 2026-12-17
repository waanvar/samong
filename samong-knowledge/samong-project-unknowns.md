# สิ่งที่ยังไม่ทราบและพฤติกรรมที่ต้องยืนยัน

สำรวจ source ปัจจุบันผ่าน MCP วันที่ 28 พ.ย. 2026

ขอบเขต: อ่าน source ทุกไฟล์ที่ survey อนุญาตครบ ไม่ได้พิสูจน์ความถูกต้องของทุก branch. ข้อด้านล่างเป็นผลวิเคราะห์ static หรือข้อมูลประวัติที่ยังต้องยืนยัน; ไม่ได้แก้โค้ดในรอบสำรวจนี้.

| สิ่งที่ยังไม่ทราบ/ควรยืนยัน | หลักฐานและผลที่อาจเกิด | วิธีตรวจต่อ |
|---|---|---|
| autosave ล้มเหลวแล้วเปลี่ยนโน้ต | App.saveNow catch แล้วไม่ rethrow; openNote await แล้วอาจไปต่อ; switchVault/quit ไม่ได้ flush ตรงจุดนั้นชัดเจน | จำลอง PUT error/delay แล้ว navigate/quit ตรวจไฟล์จริง |
| watcher หลังเพิ่ม vault และ config change | server จับรายการ vault ตอนเริ่ม; config ไม่ใช่ .md อาจไม่กระตุ้น refresh | เพิ่ม vault หลัง start แก้ไฟล์นอก UI และแก้ scope config |
| read-only ผ่าน CLI edit | สัญญาห้ามแก้ reference ทุกช่องทาง แต่ CLI editor path ไม่เห็น guard ตรงก่อนเปิด editor | regression test ด้วย reference fixture/isolated registry ก่อนใช้แก้ reference จริง |
| symlink และ filesystem race | ops resolve_key ตรวจ ancestor แต่ final target ต้องทบทวน; project reader ตรวจทุกcomponentแต่ไม่เป็นsnapshot | ทดสอบ fixture symlink/เปลี่ยนไฟล์แข่งกัน แยก OS |
| incremental skip | mtime เท่ากันอาจไม่ hash; graph/Tantivy/file แยก writes | fixture เนื้อหาเปลี่ยนแต่ mtime เดิม และ failure injection ระหว่าง stores |
| graph identity/สี/พิกัด | crossvault path/title ซ้ำ; legend ใช้รายชื่อ subset; เงื่อนไข !x ข้ามพิกัด0 | fixture หลายvaultชื่อ/pathซ้ำ ตรวจ canvas และ selected/matched state |
| Tree/links/health | initialCollapsed อาจสร้างก่อน notes มา; TS wikilink regex รับ newline ต่าง Rust; nested target click ต่าง closest; audit.truncated ไม่เห็นแจ้งชัด | UI fixtures async load/nested link/large doctor report |
| updater ไม่รวม app | update BINARIES3 แต่ releases มี4 | ตัดสินว่าควรอัปเดต launcher ด้วย แล้ว regression test |
| search international | Thai newmm แต่ไม่แยก CJK/camelCase และ combining marks/NFD มีข้อจำกัด; multi-language source reading ไม่ได้แปลว่า lexical search ทุกภาษาดีเท่ากัน | ชุดคำถามของโปรเจกต์จริงและ tokenizer tests |
| semantic branch runtime | off default, ไม่ได้โหลด model; chunk900/max200อาจตัดโน้ตยาว, vector record/meta corruption paths | optional-feature tests + fixture corruption; model runtime ทำเมื่อมีข้อกำหนดชัด |
| portable artifacts/แพลตฟอร์ม | CI source ไม่ใช่ผลrunล่าสุด; bundleLinuxx86; ICOsmallไม่ใช้smallmasterแบบPNG; binary23ไฟล์ไม่อ่านผ่านtextMCP | artifact inspection บนOSที่เกี่ยวข้อง ไม่อาศัยCIสีเขียวอย่างเดียว |
| branch/store/release/clientภายนอก | handoffวันที่5–6พ.ย.และคู่มือบางส่วนเก่า; ไม่ตรวจremoteวันนี้ | ตรวจที่ปลายทางเมื่อทำงานrelease/clientนั้นจริง |
| coverage ไม่เท่ากับความเข้าใจครบ | หลักฐานhash/rangeยืนยันversionและขอบเขตที่บันทึก; ไม่มีparserพิสูจน์บทสรุปหรือtypedimpactgraph | ให้เจ้าของทบทวนdomainและใช้behavior testsก่อนแก้โค้ดจากโน้ต |

ไม่ทราบ production configuration, OS อื่นทุกกรณี, dependency source ทั้งหมด, สถานะ advisory ปัจจุบัน และคำอธิบาย business rules จากเจ้าของที่ไม่อยู่ในrepo. ไม่มี SQL/procedure/trigger ใน Samong ที่วิเคราะห์นี้. โปรเจกต์เก่าที่มีเมนูค้นหา+บันทึกและ schema/SQL จะช่วยทดสอบการถอด field→parameter→WHERE และ INSERT/UPDATE ครั้งต่อไป.

## ลำดับตรวจต่อที่แนะนำ

1. autosave failure/navigation และ reference CLI edit เพราะเกี่ยวกับข้อมูลที่ผู้ใช้เขียน.
2. watcher/register-vault และ storage consistency ด้วย fixture isolation.
3. graph identity/search tokenizer ตาม use case จริง.
4. optional semantic และ artifact หลาย OS ตามขอบเขต deployment.

## ไฟล์ที่อ่าน

- web/src/App.tsx — บรรทัด 1–495
- web/src/components/GraphCanvas.tsx — บรรทัด 1–688
- web/src/components/NoteTree.tsx — บรรทัด 1–187
- web/src/components/DetailPanel.tsx — บรรทัด 1–157
- web/src/components/VaultHealth.tsx — บรรทัด 1–225
- web/src/markdown.ts — บรรทัด 1–32
- src/server.rs — บรรทัด 1–1149
- src/cli.rs — บรรทัด 1–1593
- src/ops.rs — บรรทัด 1–638
- src/indexer.rs — บรรทัด 1–339
- src/update.rs — บรรทัด 1–262
- src/thai.rs — บรรทัด 1–212
- src/semantic.rs — บรรทัด 1–523
- src/vectors.rs — บรรทัด 1–445
- src/exploration.rs — บรรทัด 1–492

## ความเชื่อมโยง

- [[samong-data-flow-map]]
- [[samong-ui-app]]
- [[samong-module-watch]]
- [[samong-module-install]]
- [[samong-module-semantic]]
- [[samong-memory-status]]
- [[samong-coverage-report]]

## ส่วนที่ยังไม่ทราบและข้อจำกัด

เป็นการวิเคราะห์ source แบบ static; ไม่ได้ยืนยันทุก branch ขณะรัน และไม่ถือว่าการสรุปครบไฟล์พิสูจน์พฤติกรรมครบทุก environment
## Source evidence

```json
{
  "version": 1,
  "sources": [
    {
      "path": "web/src/App.tsx",
      "hash": "69a57807a131f10e1a8ad6d0f7a54603e8c566d2b5446adadaab80351c40fc53",
      "start_line": 1,
      "end_line": 495
    },
    {
      "path": "web/src/components/GraphCanvas.tsx",
      "hash": "693014201bec845f34105b28be31852dfa0385e1600981e3acd504ae276100aa",
      "start_line": 1,
      "end_line": 688
    },
    {
      "path": "web/src/components/NoteTree.tsx",
      "hash": "614337ede5e733475f019444152ce9a54454b91494bdbf5a44760566a8f5d04f",
      "start_line": 1,
      "end_line": 187
    },
    {
      "path": "web/src/components/DetailPanel.tsx",
      "hash": "855d21c47ce9d1ec7a3e2ff23f5651938b5d5abddc702d88c921155740617bf9",
      "start_line": 1,
      "end_line": 157
    },
    {
      "path": "web/src/components/VaultHealth.tsx",
      "hash": "aa99e70466158d24d7acb104607476764f2fd9fda443221fc9521475b9c115e5",
      "start_line": 1,
      "end_line": 225
    },
    {
      "path": "web/src/markdown.ts",
      "hash": "6f780051a12887ce6e88ffde02ea02c6e80a1123308dff2dacbd2bfaf4c0542c",
      "start_line": 1,
      "end_line": 32
    },
    {
      "path": "src/server.rs",
      "hash": "277a276f4c2b2b09ba41ffa43ad75eb754f1bf59c959f216929f2b0693a2cca0",
      "start_line": 1,
      "end_line": 1149
    },
    {
      "path": "src/cli.rs",
      "hash": "9feaaad94e26b675e5980443749d92b1c16791d17160167ece87787aac503a67",
      "start_line": 1,
      "end_line": 1593
    },
    {
      "path": "src/ops.rs",
      "hash": "48fd1324565e48e3d596393fac5f3ce45a9067cf15d82788a45a0272f93e5d2d",
      "start_line": 1,
      "end_line": 638
    },
    {
      "path": "src/indexer.rs",
      "hash": "8d65791838118dc2b1579f65f17c2e8c42628819291233816dfc15eb02a54410",
      "start_line": 1,
      "end_line": 339
    },
    {
      "path": "src/update.rs",
      "hash": "3ac9a0319a66cc827aafcfc3060421c7afcb705c880cd6010039464b0daceb4f",
      "start_line": 1,
      "end_line": 262
    },
    {
      "path": "src/thai.rs",
      "hash": "748107ec0f360f5e7656b6ea5a303bcd2014dfe94ac490f23e152a11ba55329b",
      "start_line": 1,
      "end_line": 212
    },
    {
      "path": "src/semantic.rs",
      "hash": "1159272bf16ba34e377ff5de61f8d53f852af45e6888b2cfb8b507f34cbd9db4",
      "start_line": 1,
      "end_line": 523
    },
    {
      "path": "src/vectors.rs",
      "hash": "ac83217cacb8d7d6e29a671604ff622271887d080b2508666e9261404e6c2af4",
      "start_line": 1,
      "end_line": 445
    },
    {
      "path": "src/exploration.rs",
      "hash": "7245ca687e6574c66ee142795991d13e92a4935ad3ac6787c8e37b83f3fa8bd5",
      "start_line": 1,
      "end_line": 492
    }
  ]
}
```
