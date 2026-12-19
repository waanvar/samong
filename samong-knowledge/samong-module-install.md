# ติดตั้งและอัปเดต reference vault — install module

## ตรวจโค้ดวันที่ 17 ธ.ค. 2026

- add_to_scope_include ใช้ manifest ตาม layout และหยุดเมื่ออ่านไฟล์เดิมไม่ได้ เพื่อป้องกันการเขียนทับ

## บันทึกเดิมวันที่ 28 พ.ย. 2026

## การติดตั้ง

name_from_url ดึงส่วนท้ายตัด .git ตรวจชื่อ directory; install สร้าง into/name, ปฏิเสธ directoryที่ไม่ว่าง แล้ว git clone (ไม่ใช่ sync protocol ใหม่) CLI เป็นผู้ประสานเรียก add_to_scope_include, add_to_gitignore และ verify แยกจากตัว clone

add_to_scope_include ใช้ toml_edit เพื่อรักษาคอมเมนต์ ตรวจ [scope] table/include array ไม่เติมค่าซ้ำ; add_to_gitignore เติม /relative/ พร้อมmarkerและคำอธิบาย โน้ตที่ได้มาจาก include จึงเป็น readonlyและไม่ถูกcommitต่อโดยไม่ตั้งใจ

## Update

installed() เลือก present include roots ที่มี .git; update อ่าน beforeHEAD, fetch, resolve @{u}, check_before_moving_to กับ pinnedsigner แล้ว merge --ff-only และอ่าน afterHEAD ถ้าไม่มีupstreamคืน before=afterโดยไม่มีmerge

ไฟล์ config/ignore และ clone เป็นหลายการเขียน ไม่ใช่ transaction atomic เดียวทั้งงาน ถ้าขั้นกลางล้มต้องตรวจสิ่งที่ถูกสร้างแล้ว Inline tests ตรวจ URLชื่อ, TOML preserving/idempotency และgitignore

ผลต่อ search: Scope.include → provenance → indexer → search ทั้งนี้ใช้git/เครือข่ายเมื่อผู้ใช้เรียกinstall/update ไม่ได้เรียกระหว่างอ่านโน้ตธรรมดา

## ไฟล์ที่อ่าน

- src/install.rs — บรรทัด 1–321

## ความเชื่อมโยง

- [[samong-module-git]]
- [[samong-module-verify]]
- [[samong-module-scope]]
- [[samong-module-provenance]]
- [[samong-module-cli]]

## ส่วนที่ยังไม่ทราบและข้อจำกัด

เป็นการวิเคราะห์ source แบบ static; ไม่ได้ยืนยันทุก branch ขณะรัน และไม่ถือว่าการสรุปครบไฟล์พิสูจน์พฤติกรรมครบทุก environment

## Source evidence

```json
{
  "version": 1,
  "sources": [
    {
      "path": "src/install.rs",
      "hash": "97edb37bfb4b51fe2a85ab89129eb688564e95c79a729d5d2c601762c6406c10",
      "start_line": 1,
      "end_line": 321
    }
  ]
}
```
