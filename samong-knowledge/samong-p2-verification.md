# P2.1 และ P2.2 บน Windows · 18 ธ.ค. 2026

## 19 ธ.ค. 2026 · [[samong-p4-verification]]

เพิ่ม Windows และ macOS ใน CI พร้อม build เว็บก่อนทดสอบ Rust • บันทึกการเปลี่ยน updater และ dependency ใน Unreleased • แก้ขอบเขต updater และ WinGet พร้อมขั้นตอนสำรองและกู้คืน vault • เพิ่มบันทึก P4

## บันทึกก่อน P4

## 18 ธ.ค. 2026 · [[samong-p3-verification]]

P3 อยู่ใน Unreleased • เพิ่มบันทึกตรวจสอบ P3 • ทำข้อเสนอ 1–3 แล้วใน branch งาน • INDEX_VERSION เป็น 5 เพื่อสร้างดัชนีใหม่สำหรับการค้นหลายภาษา • MCP เตือนสถานะและหลักฐานในผลค้น พร้อมปฏิเสธการบันทึก credential ที่ตรวจพบ • เพิ่มข้อมูลสถานะและหลักฐานหลังจัดอันดับ • SearchHit เพิ่ม superseded_by กับ stale_sources • REST ส่งคำเตือนและ missing_paths พร้อมเชื่อมกราฟข้าม vault ไปที่ไฟล์ • ใช้ตำแหน่งอักขระกับ Han, kana, ลาว เขมร พม่า และเก็บเครื่องหมายประกอบในคำ • ทดสอบกราฟข้าม vault และ doctor ผ่าน REST • ใช้ชื่อ vault ร่วมกับ path ในกราฟรวม • เพิ่มชนิดข้อมูลสถานะ แหล่งข้อมูลและไฟล์ที่หาย

## บันทึกก่อน P3

## งานใน codex/storage-handoff

- เว็บส่ง PUT ทีละคำขอ เก็บร่างเมื่อบันทึกล้มเหลวและหยุดการเปลี่ยนโน้ต สลับ vault หรือสั่งปิดเซิร์ฟเวอร์ หาก hash ไม่ตรงจะได้ 412 ผู้เรียก API ที่ละเงื่อนไขยังเขียนทับได้
- POST เพิ่ม vault ผ่านเว็บเริ่ม watcher ระหว่างทำงาน การเพิ่มผ่าน CLI แยก process ยังไม่ได้ทดสอบว่าเซิร์ฟเวอร์เดิมจะเห็นทันที
- ตรวจ path ก่อนอ่านและเขียน ใช้ไฟล์ชั่วคราวและตรวจเงื่อนไขขณะถือ registry การแก้ไขจากโปรแกรมอื่นไม่ได้ใช้ lock ร่วมกัน
- reindex อ่านเนื้อหาแม้เวลาแก้ไขคงเดิม หากงานค้างระหว่างอัปเดต graph กับ search รอบถัดไปจะสร้างดัชนีใหม่ จึงมีต้นทุนอ่านไฟล์เพิ่ม
- รวมคำแนะนำ Homebrew พจนานุกรม [search] words ราย vault และ MCP read_note ตาม section การอ่านบางส่วนไม่มี base_hash สำหรับเขียนทับทั้งไฟล์

## การตรวจในสำเนาและ vault ชั่วคราว

บน Windows ทดสอบ phase12 สิบรอบที่ 8 threads และจำลอง API ล้มเหลวใน jsdom แล้วบันทึกร่างซ้ำ ทดสอบ junction ทั้งอ่านและเขียน หลังเพิ่มการลองซ้ำเฉพาะ Windows error 5 ตอนเปิดไฟล์ดัชนีเพื่อเขียน ผ่าน 24 รอบเขียน อ่าน ค้นหา และสร้างใหม่ทั้งดัชนี 4 ครั้ง ยังระบุสาเหตุภายนอกของการล็อกไฟล์ไม่ได้

สำเนาที่สำรวจด้วย MCP มี 184 ไฟล์ อ่านได้ 162 ไฟล์ รวม 41,330 บรรทัด อีก 22 ไฟล์อ่านไม่ได้ ดู [[samong-coverage-files-1]] และ [[samong-coverage-files-2]] สำหรับรายการครบ

ยังไม่ได้ทดสอบบน macOS หรือ Linux ไม่ได้ย้ายข้อมูลจริงหรือออก release

## ไฟล์ที่เปลี่ยน

- .github/workflows/ci.yml — บรรทัด 1–460
- CHANGELOG.md — บรรทัด 1–822
- README.md — บรรทัด 1–755
- notes/START.md — บรรทัด 1–70
- notes/handoff/flaky-phase12.md — บรรทัด 1–44
- notes/handoff/next-features.md — บรรทัด 1–52
- notes/handoff/unmerged-branches.md — บรรทัด 1–65
- site/index.html — บรรทัด 1–1238
- src/graph.rs — บรรทัด 1–609
- src/indexer.rs — บรรทัด 1–419
- src/mcp.rs — บรรทัด 1–856
- src/ops.rs — บรรทัด 1–704
- src/registry.rs — บรรทัด 1–178
- src/scope.rs — บรรทัด 1–1143
- src/search.rs — บรรทัด 1–1068
- src/server.rs — บรรทัด 1–1259
- src/thai.rs — บรรทัด 1–526
- src/vault.rs — บรรทัด 1–592
- tests/phase12.rs — บรรทัด 1–192
- tests/phase4.rs — บรรทัด 1–387
- tests/read_section.rs — บรรทัด 1–202
- tests/vault_dictionary.rs — บรรทัด 1–133
- web/draft.test.mjs — บรรทัด 1–36
- web/package.json — บรรทัด 1–30
- web/src/App.tsx — บรรทัด 1–526
- web/src/api.ts — บรรทัด 1–195
- web/src/draft.ts — บรรทัด 1–36

## Source evidence

```json
{
  "version": 1,
  "sources": [
    {
      "path": ".github/workflows/ci.yml",
      "hash": "e1850b87fc029b2427bf969b243c0dc1470ffff07ac423425d7d8fa6301162da",
      "start_line": 1,
      "end_line": 460
    },
    {
      "path": "CHANGELOG.md",
      "hash": "2cda5b032c3d6dc090ffcf82466d9d52365557a515a9231c5d72d3a08352689e",
      "start_line": 1,
      "end_line": 822
    },
    {
      "path": "README.md",
      "hash": "7a928826791b3bf2bc2ab066dc32ccc48e2fc4360bf38d542aa4d3d55e3294ac",
      "start_line": 1,
      "end_line": 755
    },
    {
      "path": "notes/START.md",
      "hash": "d75df43d1fd3e1785ab7071f234ee5ace7ed8daae1e96898ba5a5fb05dff93ee",
      "start_line": 1,
      "end_line": 70
    },
    {
      "path": "notes/handoff/flaky-phase12.md",
      "hash": "b6841111acca2f308357a098d43dcbd795d98e2abc2f776479ca684190949af7",
      "start_line": 1,
      "end_line": 44
    },
    {
      "path": "notes/handoff/next-features.md",
      "hash": "0286d4b025a791ff9ba2aafaf2cb014d98260b2c23f9ef93598d55cbe80f46e5",
      "start_line": 1,
      "end_line": 52
    },
    {
      "path": "notes/handoff/unmerged-branches.md",
      "hash": "60870167c010a39bf27a786451983a737e6c545f35156deb7e7519297f150a6c",
      "start_line": 1,
      "end_line": 65
    },
    {
      "path": "site/index.html",
      "hash": "36a4afd8dd1391d49f5691fc8e055ba8b6a1d63cff2035867e04bc5fc1c70d07",
      "start_line": 1,
      "end_line": 1238
    },
    {
      "path": "src/graph.rs",
      "hash": "c028d47e99e9f87f18334e7c741c522ec942a627d9f73b50661ab3e81cae5e65",
      "start_line": 1,
      "end_line": 609
    },
    {
      "path": "src/indexer.rs",
      "hash": "96db2856bb17c25c3b7e7896273cabf6a643514ace998e2bad9adc5360e99f72",
      "start_line": 1,
      "end_line": 419
    },
    {
      "path": "src/mcp.rs",
      "hash": "bb8aebcfdb65e7deaef653526ead4d7bcbfffee5834a5660a5cf7cb46ff35fea",
      "start_line": 1,
      "end_line": 856
    },
    {
      "path": "src/ops.rs",
      "hash": "dfa602c6b1cdacf48472418f5ba603aec78fa2df2c5686c4455c160dfea1ab3c",
      "start_line": 1,
      "end_line": 704
    },
    {
      "path": "src/registry.rs",
      "hash": "9e22cac5101df1107ab1d7d3b34fb3aa896f23e256e738f931ace6ee50564721",
      "start_line": 1,
      "end_line": 178
    },
    {
      "path": "src/scope.rs",
      "hash": "8def69b4420a19121c7440cc670f43259a6f6a0d9862374bb2cac73a81d1e4f4",
      "start_line": 1,
      "end_line": 1143
    },
    {
      "path": "src/search.rs",
      "hash": "f09221e3fa2720c01a19541ff6ef37bb9dea5cb3b1586429a6cf99a7da7537a8",
      "start_line": 1,
      "end_line": 1068
    },
    {
      "path": "src/server.rs",
      "hash": "a302c5e257ceb3e73b3451e379f351bd987c8e5398cce083d396a8f5d160c761",
      "start_line": 1,
      "end_line": 1259
    },
    {
      "path": "src/thai.rs",
      "hash": "ee28e983a3ba65a696974d7eeff5ed3e9deac584520c4dd02e986963d5e39751",
      "start_line": 1,
      "end_line": 526
    },
    {
      "path": "src/vault.rs",
      "hash": "779c183c259556d4cee8cf96f8346f484d0cc6d34ca88f1c66831ce167b329b1",
      "start_line": 1,
      "end_line": 592
    },
    {
      "path": "tests/phase12.rs",
      "hash": "572715df32d2d9729222145e3546fbee88c8d9cd98ba44ef1b79deeb9323ecba",
      "start_line": 1,
      "end_line": 192
    },
    {
      "path": "tests/phase4.rs",
      "hash": "8764b08a3e44264ae4c8743926afb3951318fc252714ee71a0a45156d6b8923a",
      "start_line": 1,
      "end_line": 387
    },
    {
      "path": "tests/read_section.rs",
      "hash": "18cfa86ff740bf64ec44f9b1b43dd1737765906263a0c55102db67638bf3c101",
      "start_line": 1,
      "end_line": 202
    },
    {
      "path": "tests/vault_dictionary.rs",
      "hash": "42f3eee2d297c74d09838d31ee620da3d454d7a3e41d4d4b90e8043ade0523d0",
      "start_line": 1,
      "end_line": 133
    },
    {
      "path": "web/draft.test.mjs",
      "hash": "2973334f346ba063217fe7190a6a8770403434a2df4050ab4e6df2aa0c2a20ea",
      "start_line": 1,
      "end_line": 36
    },
    {
      "path": "web/package.json",
      "hash": "606ab517a28f1bf271cf99c2d43d20ef60ac65052da8875d8ebd7fd6298b3384",
      "start_line": 1,
      "end_line": 30
    },
    {
      "path": "web/src/App.tsx",
      "hash": "acd0fc444a250efb120bb1023ba74bd723be5c70259a77d2820c7168b2d3d1e8",
      "start_line": 1,
      "end_line": 526
    },
    {
      "path": "web/src/api.ts",
      "hash": "0fb94d37c88a7a913ffdfaa49fedf70076efc69d0b3fbe9716425e14f9563d71",
      "start_line": 1,
      "end_line": 195
    },
    {
      "path": "web/src/draft.ts",
      "hash": "60f29258f30e89aa910212a3e9b67bed4ca9e46fb911920adf7f0e197d70db79",
      "start_line": 1,
      "end_line": 36
    }
  ]
}
```
