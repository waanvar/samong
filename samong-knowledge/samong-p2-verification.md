# P2.1 และ P2.2 บน Windows · 18 ธ.ค. 2026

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

- .github/workflows/ci.yml — บรรทัด 1–445
- CHANGELOG.md — บรรทัด 1–808
- README.md — บรรทัด 1–743
- notes/START.md — บรรทัด 1–68
- notes/handoff/flaky-phase12.md — บรรทัด 1–44
- notes/handoff/next-features.md — บรรทัด 1–82
- notes/handoff/unmerged-branches.md — บรรทัด 1–65
- site/index.html — บรรทัด 1–1238
- src/graph.rs — บรรทัด 1–609
- src/indexer.rs — บรรทัด 1–418
- src/mcp.rs — บรรทัด 1–852
- src/ops.rs — บรรทัด 1–703
- src/registry.rs — บรรทัด 1–178
- src/scope.rs — บรรทัด 1–1143
- src/search.rs — บรรทัด 1–1038
- src/server.rs — บรรทัด 1–1220
- src/thai.rs — บรรทัด 1–493
- src/vault.rs — บรรทัด 1–592
- tests/phase12.rs — บรรทัด 1–192
- tests/phase4.rs — บรรทัด 1–370
- tests/read_section.rs — บรรทัด 1–202
- tests/vault_dictionary.rs — บรรทัด 1–133
- web/draft.test.mjs — บรรทัด 1–36
- web/package.json — บรรทัด 1–30
- web/src/App.tsx — บรรทัด 1–526
- web/src/api.ts — บรรทัด 1–192
- web/src/draft.ts — บรรทัด 1–36

## Source evidence

```json
{
  "version": 1,
  "sources": [
    {
      "path": ".github/workflows/ci.yml",
      "hash": "98f814e7deb210b18bedf41f3ec0d4631b55d1a66a8bf76e9c7bdaaeca1d3418",
      "start_line": 1,
      "end_line": 445
    },
    {
      "path": "CHANGELOG.md",
      "hash": "59f911f10843a6de7a199910b597c9733eed33ab87979e33fa49569e4a9482d1",
      "start_line": 1,
      "end_line": 808
    },
    {
      "path": "README.md",
      "hash": "29095a1a28b652cb759f1312354284717a3e9e4e60887e93a39fc122f695817e",
      "start_line": 1,
      "end_line": 743
    },
    {
      "path": "notes/START.md",
      "hash": "a238570726b872c821773a72fef094aa7896b0799f85c6142c4e674847290ec7",
      "start_line": 1,
      "end_line": 68
    },
    {
      "path": "notes/handoff/flaky-phase12.md",
      "hash": "b6841111acca2f308357a098d43dcbd795d98e2abc2f776479ca684190949af7",
      "start_line": 1,
      "end_line": 44
    },
    {
      "path": "notes/handoff/next-features.md",
      "hash": "6f4103ffeecffb95c87f2cad68885e954de6c8c1b3e04e8e90a28a3221acaa40",
      "start_line": 1,
      "end_line": 82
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
      "hash": "459193b6e8d005169a060466a7d3f9e146023e541dc6c4b018c997e8bece8932",
      "start_line": 1,
      "end_line": 418
    },
    {
      "path": "src/mcp.rs",
      "hash": "74fbac524cdf0fe2a2f54b0cfd483689647222e7138d275c031002d3b3570bb8",
      "start_line": 1,
      "end_line": 852
    },
    {
      "path": "src/ops.rs",
      "hash": "d402e4937b24d825940c130affa143b05c29245b7166deaa37ccf05a83749cae",
      "start_line": 1,
      "end_line": 703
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
      "hash": "d599fd42d26d66d9e824f9f51edadec726a7358c45ec0db7b1ba1860b67b03a5",
      "start_line": 1,
      "end_line": 1038
    },
    {
      "path": "src/server.rs",
      "hash": "ccbc8da062f50c58200481c701b2c106db1863d2a10bfba8d2d5ee7d573435b0",
      "start_line": 1,
      "end_line": 1220
    },
    {
      "path": "src/thai.rs",
      "hash": "7119e6451b19223809ce360cf7b7b1decdcf32735f5764873fd85268919ecde6",
      "start_line": 1,
      "end_line": 493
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
      "hash": "47ed03a99e3c407a62269c022b6a3c1a26fae6eb63507e85ddf19fe6ec587523",
      "start_line": 1,
      "end_line": 370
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
      "hash": "d958fcf93987aaa171e04a507d92a0bfe1b5ac2b28088ffbccdd7ef9add835e2",
      "start_line": 1,
      "end_line": 526
    },
    {
      "path": "web/src/api.ts",
      "hash": "f994afee95ea5c0ab700f29438538db0d79b749a20f731302cc11313d8c50107",
      "start_line": 1,
      "end_line": 192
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
