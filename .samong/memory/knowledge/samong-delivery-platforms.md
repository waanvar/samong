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
      "hash": "c9e87e321c081cd06e7d65370a0d9d9aa26e6578e80bd40c1723a79cf26dae66",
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
      "hash": "5d42958d656ba90f714017e1eff85816c8016a20860ca99d835f762a0f769f05",
      "start_line": 1,
      "end_line": 223
    },
    {
      "path": "packaging/winget/manifests/Waanvar.Samong.installer.yaml",
      "hash": "5857056f24dea2d87b3fe9b375898f3a9a57cff6a2c2a8aa818096722739def4",
      "start_line": 1,
      "end_line": 26
    },
    {
      "path": "packaging/winget/manifests/Waanvar.Samong.locale.en-US.yaml",
      "hash": "d7642e5cf1657fd6593a138e8b9b77ef20a9c47917f4478b596038b725cb7a5c",
      "start_line": 1,
      "end_line": 35
    },
    {
      "path": "packaging/winget/manifests/Waanvar.Samong.yaml",
      "hash": "fd2b7437e3fd43cc42c59b87dc01297e4595d0cfb95b6b0f8cc6c8bfa91d2cea",
      "start_line": 1,
      "end_line": 6
    },
    {
      "path": "packaging/README.md",
      "hash": "96abbbc97a01fe62fc679d0a7349e2c5ee27ca015c7098a99c5bd355e98ff1e3",
      "start_line": 1,
      "end_line": 101
    },
    {
      "path": "packaging/aur/README.md",
      "hash": "2f1ec940e63986a7e61527c10fd81701ed246a527bdf18a89f13f6e6e53f36a3",
      "start_line": 1,
      "end_line": 78
    },
    {
      "path": "packaging/winget/README.md",
      "hash": "3cb1a1a4d4bf02bb418d47b6623e72fa5b43a478f6ea01dbbeacbd38073418eb",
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
      "hash": "556acb95e484d02975a4ceb932b701614a76885800fb02bc508c0404e9d13ab5",
      "start_line": 1,
      "end_line": 66
    }
  ]
}
```
