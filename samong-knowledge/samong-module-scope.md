# ขอบเขตโน้ตและ dependency reference — scope module

## ตรวจรับ PR #17

เมื่อ scope.include ชี้ไปที่ vault ที่ติดตั้ง ระบบจะอ่าน .samong/memory แยกจากการเดินโฟลเดอร์ปกติและจัดเป็น reference เหมือนโน้ตอื่นใน include

## Review PR #17

คำนวณ prefix ของ scope.include จากส่วนประกอบพาธเหมือน note key เพื่อให้ vendor//./tools/ ยังเป็น reference กฎเปิดโฟลเดอร์ซ่อนใน .samongignore จะไม่ทำให้ไฟล์สำรองหรือสำเนาระหว่างย้ายถูกนำไป pack

## 18 ธ.ค. 2026 · [[samong-p2-verification]]

อ่าน [search] words และตรวจชื่อโฟลเดอร์อ้างอิงแบบไม่แยกตัวพิมพ์ ASCII บน Windows และ macOS

## บันทึกก่อน P2

## ตรวจโค้ดวันที่ 17 ธ.ค. 2026

- Scope อ่าน .samong/config.toml หรือ samong.toml และเดิน .samong/memory แยกจาก notes_dir โดยให้ notes_root เป็นเป้าหมายแรกของ watcher

## บันทึกเดิมวันที่ 28 พ.ย. 2026

## Config และเงื่อนไข

samong.toml parse ด้วย deny_unknown_fields; ไม่พบใช้ defaults แต่ parse ผิดหรือ key ผิดเป็น error notes_dir default .; exclude เป็น blacklist และห้ามขึ้นต้น ! (ให้ใช้ .samongignore สำหรับ negation); include เป็น relative path ใน vault; follow_gitignore default true; max_depth 0 หมายถึงไม่จำกัด

Scope.notes เดิน main notes_root ตาม .gitignore/.samongignore, blacklist dependency, hidden directories, .brain, no symlink และ depth/exclude แล้วเดิน present include roots แยกโดยไม่ใช้ gitignore/dependency blacklist รวมผล sort/dedup ทุก key ยังคงเทียบ vault root ไม่ใช่ notes_root

## Reference และ watcher

is_reference ตรวจ prefix พร้อมขอบ separator ของ include ที่ประกาศ แม้ directory ยังไม่อยู่; missing_include_roots เป็นคำเตือน ไม่ใช่ error reference note อ่านได้แต่ผู้เรียกต้องห้ามเขียน

watch_targets รวม notes_root, โฟลเดอร์ชั้นแรกที่ไม่ถูก prune และ present include roots may_include เป็นเพียง prefilter: extension, root, hidden/dependency, depth และ override ไม่ตรวจ gitignore จึงต้องให้ notes() เป็นผู้ตัดสินจริง

audit เดิน tree อีกชุดนับ Markdown ที่ถูกข้าม แยก dependency/top directory และหยุดที่ 200000 entries พร้อม truncated; ไม่ใช่หลักฐานว่านับทั้ง disk ครบ

กฎ deterministic ไม่อ่าน global gitignore, git/info/exclude หรือกฎจาก parent ภายนอก vault Inline tests ครอบคลุม config errors, traversal, include ซ้ำ/หาย, root ชื่อ vendor และ scope/watch agreement

## ไฟล์ที่อ่าน

- src/scope.rs — บรรทัด 1–1163

## ความเชื่อมโยง

- [[samong-module-vault]]
- [[samong-module-indexer]]
- [[samong-module-provenance]]
- [[samong-module-watch]]
- [[samong-project-discovery]]

## ส่วนที่ยังไม่ทราบและข้อจำกัด

เป็นการวิเคราะห์ source แบบ static; ไม่ได้ยืนยันทุก branch ขณะรัน และไม่ถือว่าการสรุปครบไฟล์พิสูจน์พฤติกรรมครบทุก environment

## Source evidence

```json
{
  "version": 1,
  "sources": [
    {
      "path": "src/scope.rs",
      "hash": "f86a759d5f273aa884b2a6e223fce833ed1966baf2284ead2fa9965b83297af7",
      "start_line": 1,
      "end_line": 1163
    }
  ]
}
```
