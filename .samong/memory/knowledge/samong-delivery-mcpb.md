# MCP bundle และ registry metadata

## 24 ธ.ค. 2026 · เตรียม 0.8.0

server.json ระบุ 0.8.0 และ URL เป้าหมายของ bundle ยังไม่ได้เผยแพร่หรือกรอก digest จากไฟล์จริง

สำรวจ source ปัจจุบันผ่าน MCP วันที่ 28 พ.ย. 2026

build.sh รับ released archives ของ Linux x86_64, Windows และ Mac สองสถาปัตยกรรม แล้วรวม Mac ด้วย lipo; local arm-only ต้องระบุเอง. manifest ประกาศ 9 tools รวม survey/read/save project พร้อม platform overrides. pack.py สร้าง ZIP เรียงไฟล์ timestamp คงที่ กำหนด executable mode และตรวจ required binaries/manifest. server.json เก็บ namespace/version/stdio bundle URL; point-server-json ตรวจ hash 64 hex และ version URL ก่อนแก้ metadata. validator ดึง schema และตรวจ subset แบบ hand-written พร้อม HEAD เมื่อ require-published; ไม่ใช่การดาวน์โหลด bundle มาตรวจ digest และไม่ใช่ full JSON Schema engine. Bundle Linux ที่ประกาศเป็น x86_64 แม้ release มี ARM Linux ด้วย.

## ไฟล์ที่อ่าน

- packaging/mcpb/build.sh — บรรทัด 1–94
- packaging/mcpb/manifest.json — บรรทัด 1–89
- packaging/mcpb/pack.py — บรรทัด 1–92
- packaging/mcpb/point-server-json.py — บรรทัด 1–57
- packaging/mcpb/validate-server-json.py — บรรทัด 1–163
- server.json — บรรทัด 1–22

## ความเชื่อมโยง

- [[samong-module-mcp]]
- [[samong-delivery-ci]]

## ส่วนที่ยังไม่ทราบและข้อจำกัด

เป็นการวิเคราะห์ source แบบ static; ไม่ได้ยืนยันทุก branch ขณะรัน และไม่ถือว่าการสรุปครบไฟล์พิสูจน์พฤติกรรมครบทุก environment
## Source evidence

```json
{
  "version": 1,
  "sources": [
    {
      "path": "packaging/mcpb/build.sh",
      "hash": "52c29d0d03d159d7874733f33ee26223340a68e2709654f49042646cebed4915",
      "start_line": 1,
      "end_line": 94
    },
    {
      "path": "packaging/mcpb/manifest.json",
      "hash": "4c961320b81595ec36a78aeb6459a5cd28519a3873e51aa229a8bdbbec871a84",
      "start_line": 1,
      "end_line": 89
    },
    {
      "path": "packaging/mcpb/pack.py",
      "hash": "bf3b0c32fa167ac93960a3641548e8edf2326729293c7dd89b53d89c127a0877",
      "start_line": 1,
      "end_line": 92
    },
    {
      "path": "packaging/mcpb/point-server-json.py",
      "hash": "da0f98d2ac2398ba063a974ce01417820d66fe9275b052ab359d7b839a21ab87",
      "start_line": 1,
      "end_line": 57
    },
    {
      "path": "packaging/mcpb/validate-server-json.py",
      "hash": "9e56785180c7f8e5c1ee9db6bbaa69845f03cb5d06db4a51b3c42d76dc6768a7",
      "start_line": 1,
      "end_line": 163
    },
    {
      "path": "server.json",
      "hash": "11f8352fed4088645160918939d034efc4a4b9e0c74e3b942a02ca1791a84cf3",
      "start_line": 1,
      "end_line": 22
    }
  ]
}
```
