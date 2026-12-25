# ตัวเรียก git ภายนอก — git module

สำรวจ source ปัจจุบันผ่าน MCP วันที่ 28 พ.ย. 2026

## API

git.run ส่ง args เป็นรายการให้ Command ไม่ประกอบ shellstring ตั้ง current_dir และ GIT_TERMINAL_PROMPT=0 แล้วคืน trimmed stdout หรือ error พร้อม stderr git.optional ยอมรับ exitไม่สำเร็จเป็นNone เช่นยังไม่มี configหรือupstream

## เหตุผลและผู้เรียก

ใช้ git ที่ผู้ใช้ตั้ง authentication, credentialhelper และ signature/keyring ไว้แล้ว แทนการฝัง git library ให้ install/verify ใช้ SSH/GPG/SSOตามเครื่องผู้ใช้ ไม่ใส่ค่ารหัสผ่านลงโน้ต

เป็นขอบเขตที่อาจทำเครือข่ายผ่าน clone/fetch ตามคำสั่งของผู้ใช้ จึงแยกจากการค้นโน้ตในเครื่อง การสำรวจครั้งนี้ไม่ได้ clone/fetch repositoryภายนอกจริง

## ไฟล์ที่อ่าน

- src/git.rs — บรรทัด 1–65

## ความเชื่อมโยง

- [[samong-module-install]]
- [[samong-module-verify]]

## ส่วนที่ยังไม่ทราบและข้อจำกัด

เป็นการวิเคราะห์ source แบบ static; ไม่ได้ยืนยันทุก branch ขณะรัน และไม่ถือว่าการสรุปครบไฟล์พิสูจน์พฤติกรรมครบทุก environment
## Source evidence

```json
{
  "version": 1,
  "sources": [
    {
      "path": "src/git.rs",
      "hash": "462fafca3b1e77b4c79f16bb7440dcc61b52de7ba3e5770aee4b0f6122af7cc6",
      "start_line": 1,
      "end_line": 65
    }
  ]
}
```
