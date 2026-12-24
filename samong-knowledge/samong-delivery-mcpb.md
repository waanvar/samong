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
      "hash": "05577d4a871f570a10913af1201ef8f183336f2e774123a0a22ee4b21b83677a",
      "start_line": 1,
      "end_line": 89
    },
    {
      "path": "packaging/mcpb/pack.py",
      "hash": "44bb527351c15940bb9f6d9d201b9bd0821f11d1f054d7eba18e6e391966f7f3",
      "start_line": 1,
      "end_line": 92
    },
    {
      "path": "packaging/mcpb/point-server-json.py",
      "hash": "7136942394e4aedb44f8e6ad59ca04aa669abe619e22be344f1ecc2eae110fec",
      "start_line": 1,
      "end_line": 57
    },
    {
      "path": "packaging/mcpb/validate-server-json.py",
      "hash": "e90ea8d4abb90b52eb78697c45ad9c8b3a3712a300461c3565b47f2e7b572a20",
      "start_line": 1,
      "end_line": 163
    },
    {
      "path": "server.json",
      "hash": "28317b68334248bf70241e63213b9e71fc55b041c116cd4ee74a45774b10887c",
      "start_line": 1,
      "end_line": 22
    }
  ]
}
```
