# สิ่งที่ยังไม่ทราบและพฤติกรรมที่ต้องยืนยัน

## 19 ธ.ค. 2026 · [[samong-p4-verification]]

อัปเดต launcher ด้วย หยุดเมื่อเกิดข้อผิดพลาดและเปลี่ยน CLI ท้ายสุดเพื่อให้ลองซ้ำได้

## บันทึกก่อน P4

## 18 ธ.ค. 2026 · [[samong-p3-verification]]

ใช้ชื่อ vault ร่วมกับ path ในกราฟรวม • ใช้ node ID แยกการเลือก ไฮไลต์ และจัดกล้องในกราฟรวม • แสดงรายการ path ที่หาไม่พบ • REST ส่งคำเตือนและ missing_paths พร้อมเชื่อมกราฟข้าม vault ไปที่ไฟล์ • CLI แสดงสถานะโน้ตและไฟล์ที่หาไม่พบ กราฟคงโฟลเดอร์ต้นทาง • เพิ่มข้อมูลสถานะและหลักฐานหลังจัดอันดับ • INDEX_VERSION เป็น 5 เพื่อสร้างดัชนีใหม่สำหรับการค้นหลายภาษา • ใช้ตำแหน่งอักขระกับ Han, kana, ลาว เขมร พม่า และเก็บเครื่องหมายประกอบในคำ • ตรวจหลักฐานในผลค้นโดยสำรวจหนึ่งรอบและอ่านไฟล์ต้นทางที่อ้างถึง

## บันทึกก่อน P3

## 18 ธ.ค. 2026 · [[samong-p2-verification]]

เมื่อบันทึกล้มเหลวจะเก็บร่างและหยุดการเปลี่ยนโน้ตหรือ vault • รองรับ conditional PUT และเริ่ม watcher เมื่อเพิ่ม vault ผ่าน API • ถือ registry ระหว่างตรวจเงื่อนไขและเขียนโน้ต • ตรวจ hash แม้ mtime เท่าเดิม และสร้างดัชนีใหม่เมื่อรอบก่อนค้าง • ใช้คำเพิ่มราย vault และแยกส่วนชื่อผสมตัวเลข

## บันทึกก่อน P2

## ตรวจโค้ดวันที่ 17 ธ.ค. 2026

- CLI มี migrate และ --dry-run ส่วน pack ใช้ manifest ตาม layout และคัดเฉพาะโน้ตตาม scope โดยปกติจะข้าม reference ส่วน edit ตรวจสิทธิ์ก่อนเปิด editor
- resolve_key จำกัดการเข้าถึงใต้ .samong เฉพาะ memory จึงไม่เปิด backup หรือ index เป็นโน้ต
- Store เปิด vectors.redb จาก index ตาม layout ฟีเจอร์ semantic ยังปิดโดยค่าเริ่มต้น หลังย้ายต้อง embed ใหม่สำหรับ key ที่เปลี่ยน
- survey_project คืน knowledge_directory ตาม layout รองรับ UTF-8 และ TIS-620/Windows-874 ในไฟล์ข้อความบางนามสกุลที่ไม่เกิน 1 MiB ใช้ hash ของไบต์ต้นฉบับ ข้าม .samong และโฟลเดอร์พักระหว่างย้าย

## บันทึกเดิมวันที่ 28 พ.ย. 2026

ขอบเขต: อ่าน source ทุกไฟล์ที่ survey อนุญาตครบ ไม่ได้พิสูจน์ความถูกต้องของทุก branch. ข้อด้านล่างเป็นผลวิเคราะห์ static หรือข้อมูลประวัติที่ยังต้องยืนยัน; ไม่ได้แก้โค้ดในรอบสำรวจนี้.

| สิ่งที่ยังไม่ทราบ/ควรยืนยัน | หลักฐานและผลที่อาจเกิด | วิธีตรวจต่อ |
|---|---|---|
| autosave ล้มเหลวแล้วเปลี่ยนโน้ต | App.saveNow catch แล้วไม่ rethrow; openNote await แล้วอาจไปต่อ; switchVault/quit ไม่ได้ flush ตรงจุดนั้นชัดเจน | จำลอง PUT error/delay แล้ว navigate/quit ตรวจไฟล์จริง |
| watcher หลังเพิ่ม vault และ config change | server จับรายการ vault ตอนเริ่ม; config ไม่ใช่ .md อาจไม่กระตุ้น refresh | เพิ่ม vault หลัง start แก้ไฟล์นอก UI และแก้ scope config |
| สิทธิ์ผ่าน CLI edit | เพิ่ม guard ก่อนเปิด editor แล้ว | ดู regression test หลัง migration ใน tests/storage.rs |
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

1. autosave failure/navigation เพราะเกี่ยวกับข้อมูลที่ผู้ใช้เขียน.
2. watcher/register-vault และ storage consistency ด้วย fixture isolation.
3. graph identity/search tokenizer ตาม use case จริง.
4. optional semantic และ artifact หลาย OS ตามขอบเขต deployment.

## ไฟล์ที่อ่าน

- web/src/App.tsx — บรรทัด 1–526
- web/src/components/GraphCanvas.tsx — บรรทัด 1–688
- web/src/components/NoteTree.tsx — บรรทัด 1–187
- web/src/components/DetailPanel.tsx — บรรทัด 1–157
- web/src/components/VaultHealth.tsx — บรรทัด 1–232
- web/src/markdown.ts — บรรทัด 1–32
- src/server.rs — บรรทัด 1–1259
- src/cli.rs — บรรทัด 1–1618
- src/ops.rs — บรรทัด 1–703
- src/indexer.rs — บรรทัด 1–419
- src/update.rs — บรรทัด 1–278
- src/thai.rs — บรรทัด 1–526
- src/semantic.rs — บรรทัด 1–523
- src/vectors.rs — บรรทัด 1–447
- src/exploration.rs — บรรทัด 1–656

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
      "hash": "acd0fc444a250efb120bb1023ba74bd723be5c70259a77d2820c7168b2d3d1e8",
      "start_line": 1,
      "end_line": 526
    },
    {
      "path": "web/src/components/GraphCanvas.tsx",
      "hash": "6c40e6c7876a61e9b04feab004f85ac4b9030f803b9edc5308b36d25f7e4bf87",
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
      "hash": "1eee271cf42489e5e2b6fe894ca38473d4daa4edfbc7cde06e9064054380a6fb",
      "start_line": 1,
      "end_line": 232
    },
    {
      "path": "web/src/markdown.ts",
      "hash": "6f780051a12887ce6e88ffde02ea02c6e80a1123308dff2dacbd2bfaf4c0542c",
      "start_line": 1,
      "end_line": 32
    },
    {
      "path": "src/server.rs",
      "hash": "a302c5e257ceb3e73b3451e379f351bd987c8e5398cce083d396a8f5d160c761",
      "start_line": 1,
      "end_line": 1259
    },
    {
      "path": "src/cli.rs",
      "hash": "431387d2ef61593c63660c0827aca84bc7458cdf7c51527e83ea311e5e53a3d9",
      "start_line": 1,
      "end_line": 1618
    },
    {
      "path": "src/ops.rs",
      "hash": "26c80bdab5b5e559bfeac7cdceea78c783be4498ec981135dbaf878c61532633",
      "start_line": 1,
      "end_line": 703
    },
    {
      "path": "src/indexer.rs",
      "hash": "96db2856bb17c25c3b7e7896273cabf6a643514ace998e2bad9adc5360e99f72",
      "start_line": 1,
      "end_line": 419
    },
    {
      "path": "src/update.rs",
      "hash": "7dda26f096185bbbd98cd5d15543776a81184b65d6beb4245f6b80dae19b2645",
      "start_line": 1,
      "end_line": 278
    },
    {
      "path": "src/thai.rs",
      "hash": "ee28e983a3ba65a696974d7eeff5ed3e9deac584520c4dd02e986963d5e39751",
      "start_line": 1,
      "end_line": 526
    },
    {
      "path": "src/semantic.rs",
      "hash": "1159272bf16ba34e377ff5de61f8d53f852af45e6888b2cfb8b507f34cbd9db4",
      "start_line": 1,
      "end_line": 523
    },
    {
      "path": "src/vectors.rs",
      "hash": "4238aea5536556e5ec39de07af818650e57830e05517427cc09a857f6ab54014",
      "start_line": 1,
      "end_line": 447
    },
    {
      "path": "src/exploration.rs",
      "hash": "cb31ecf56dae2d419091d42e73d94067b2a516f38e8e25da8eb674e299acf851",
      "start_line": 1,
      "end_line": 656
    }
  ]
}
```
