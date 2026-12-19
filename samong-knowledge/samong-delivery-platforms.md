# แพ็กเกจ Windows Linux และ macOS

## 19 ธ.ค. 2026 · [[samong-p4-verification]]

ยืนยันว่า Icon=samong ผ่าน verify-stage เมื่อคง LF

## บันทึกก่อน P4

สำรวจ source ปัจจุบันผ่าน MCP วันที่ 28 พ.ย. 2026

AUR generator ดึง tag/digest แล้วแก้ pkgver/archive/checksum พร้อม reset pkgrel=1; --check เปรียบเทียบ LF-normalized แต่ .SRCINFO ต้องสร้างบน Arch. PKGBUILD x86_64 ลง 4 binaries, desktop, hicolor 8 sizes, license/notices/docs และไม่ strip/debug. Winget generator สร้าง 3 YAML ตาม version, digest uppercase, release date จาก tag พร้อม fallback วันที่ committed; checksum ยังต้อง fetch แม้ date fallback. Manifest 0.7.0 เป็น Windows x64 ZIP portable aliases 4 ตัว. GH token ส่งเฉพาะ api.github.com. macOS make-app คัด launcher เข้า bundle, plist version/icon/minOS11/LSUIElement; Linux desktop ใช้ PATH และ theme icon. README ระบุ unsigned binaries และสถานะ publishing แบบมีเงื่อนไข; ไม่ใช้เอกสารเก่ายืนยันสถานะ store ปัจจุบัน.

## ไฟล์ที่อ่าน

- packaging/aur/generate.py — บรรทัด 1–116
- packaging/aur/PKGBUILD — บรรทัด 1–63
- packaging/aur/.SRCINFO — บรรทัด 1–18
- packaging/winget/generate.py — บรรทัด 1–223
- packaging/winget/manifests/Waanvar.Samong.installer.yaml — บรรทัด 1–26
- packaging/winget/manifests/Waanvar.Samong.locale.en-US.yaml — บรรทัด 1–35
- packaging/winget/manifests/Waanvar.Samong.yaml — บรรทัด 1–6
- packaging/README.md — บรรทัด 1–101
- packaging/aur/README.md — บรรทัด 1–78
- packaging/winget/README.md — บรรทัด 1–74
- packaging/macos/make-app.sh — บรรทัด 1–56
- packaging/linux/samong.desktop — บรรทัด 1–16
- packaging/mcpb/README.md — บรรทัด 1–66

## ความเชื่อมโยง

- [[samong-delivery-ci]]
- [[samong-delivery-mcpb]]
- [[samong-module-update]]

## ส่วนที่ยังไม่ทราบและข้อจำกัด

เป็นการวิเคราะห์ source แบบ static; ไม่ได้ยืนยันทุก branch ขณะรัน และไม่ถือว่าการสรุปครบไฟล์พิสูจน์พฤติกรรมครบทุก environment

## Source evidence

```json
{
  "version": 1,
  "sources": [
    {
      "path": "packaging/aur/generate.py",
      "hash": "17f2a2e613f2fbc0e5a5b871027a8ab2ce75f1e4d9e5476240ab4807494b610f",
      "start_line": 1,
      "end_line": 116
    },
    {
      "path": "packaging/aur/PKGBUILD",
      "hash": "3bc071d29d55e04e6ab725101bbacb8f001d0c2937c3ab426dac70c136af89a0",
      "start_line": 1,
      "end_line": 63
    },
    {
      "path": "packaging/aur/.SRCINFO",
      "hash": "cecdfc936be8d6547a5d1ad152604be200faeeb3a750cfa477f9a7b8db52de2c",
      "start_line": 1,
      "end_line": 18
    },
    {
      "path": "packaging/winget/generate.py",
      "hash": "22138bbc673a822ec0a9544875735d44958147ae11be2738c71a73d14b8047ea",
      "start_line": 1,
      "end_line": 223
    },
    {
      "path": "packaging/winget/manifests/Waanvar.Samong.installer.yaml",
      "hash": "f4f17f4a3240859f3cabfee4161c8d7a30a69b3dfb331e6c3c2d13cb401d832c",
      "start_line": 1,
      "end_line": 26
    },
    {
      "path": "packaging/winget/manifests/Waanvar.Samong.locale.en-US.yaml",
      "hash": "a7f5d9195bd0415dc5db4018bd0de5f959cf4605c08b3fdd7e5c3c96aa554738",
      "start_line": 1,
      "end_line": 35
    },
    {
      "path": "packaging/winget/manifests/Waanvar.Samong.yaml",
      "hash": "12aeb450df72896ed2fc70f233ec37fd99fcd735f535eb493c018a030913bc17",
      "start_line": 1,
      "end_line": 6
    },
    {
      "path": "packaging/README.md",
      "hash": "7b843bbfa238b97b8b943e603c5edcedadafcda43cd677e156de5c9239d297a7",
      "start_line": 1,
      "end_line": 101
    },
    {
      "path": "packaging/aur/README.md",
      "hash": "4cfaaa6cbcae05084fde1a46fbea69102c063db03ec1fe8ebcd07cd2398c145d",
      "start_line": 1,
      "end_line": 78
    },
    {
      "path": "packaging/winget/README.md",
      "hash": "8a179cce5a0ff98c837e9d6980bdb7b4b771d45f17038089a9dc3c872c521a4f",
      "start_line": 1,
      "end_line": 74
    },
    {
      "path": "packaging/macos/make-app.sh",
      "hash": "9192de1bcfd8af83ad60414b3afed64c3f59ed1863eca93ee1b0d353246a75a5",
      "start_line": 1,
      "end_line": 56
    },
    {
      "path": "packaging/linux/samong.desktop",
      "hash": "98e4a81546f6c3a24a955e0b10a7f982ea187645f834ee67dde37af908708279",
      "start_line": 1,
      "end_line": 16
    },
    {
      "path": "packaging/mcpb/README.md",
      "hash": "4e47675a79dda29f02c864e4414412c76cef85736a00b16524b7f30f73a0bcc7",
      "start_line": 1,
      "end_line": 66
    }
  ]
}
```
