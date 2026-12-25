# เว็บไซต์ public กับแบรนด์และ assets

## 18 ธ.ค. 2026 · [[samong-p2-verification]]

เพิ่มขั้นตอน trust สำหรับ Homebrew

## บันทึกก่อน P2

สำรวจ source ปัจจุบันผ่าน MCP วันที่ 28 พ.ย. 2026

site/index.html เป็น landing static แยกจาก web React/REST: เมนูYour files/AI tools/Download, canvas demo ใช้ NOTES/LINKSในไฟล์และlowercase substring label/key; ไม่ query vaultจริงหรือเรียก Tantivy. Thai segmentation demo ใช้ TOKENS/QUERIESกำหนดไว้ ไม่รันnewmmในbrowser. Ambient canvas คุมreducedmotion/visibility/resize; socialmetaชี้PNGv2 1280x640. Download5targets ใช้latest unversioned assets. ข้อความSix toolsอ้างreleaseเดิม ไม่ใช่9toolsในlocalsource. brand.html เสนอ6SVG download, clearspaceสูงเท่าmark, lockupขั้นต่ำ96px/25mm, exactlyone litnode, mono=currentColor. Mark32x32 วง4/เส้น4; wordmarkoutlined6pathsไม่ต้องfont runtime; lockupรวมmark+wordmark. IconSVG1024และsmall512เป็นmasterสำหรับgenerator ส่วนsocialpreviewมีlivefonttextจึงต้องloadfontก่อนrasterize. vercel outputsite/cleanURLs, CSP connect-src none +inline script/style, securityheadersและimmutablefonts; ไม่ได้ตรวจdeployedheadersจริง. เว็บไซต์มีfontbundled ไม่มีbackendformหรือaccountในsource.

## ไฟล์ที่อ่าน

- assets/icon/samong-icon-small.svg — บรรทัด 1–34
- assets/icon/samong-icon.svg — บรรทัด 1–70
- site/brand.html — บรรทัด 1–290
- site/brand/samong-lockup-mono.svg — บรรทัด 1–33
- site/brand/samong-lockup.svg — บรรทัด 1–33
- site/brand/samong-mark-mono.svg — บรรทัด 1–23
- site/brand/samong-mark.svg — บรรทัด 1–24
- site/brand/samong-wordmark-mono.svg — บรรทัด 1–28
- site/brand/samong-wordmark.svg — บรรทัด 1–28
- site/brand/social-preview.svg — บรรทัด 1–153
- site/index.html — บรรทัด 1–1238
- vercel.json — บรรทัด 1–34

## ความเชื่อมโยง

- [[samong-ui-app]]
- [[samong-ui-design-build]]
- [[samong-delivery-verification]]
- [[samong-governance-licenses]]

## ส่วนที่ยังไม่ทราบและข้อจำกัด

เป็นการวิเคราะห์ source แบบ static; ไม่ได้ยืนยันทุก branch ขณะรัน และไม่ถือว่าการสรุปครบไฟล์พิสูจน์พฤติกรรมครบทุก environment

## Source evidence

```json
{
  "version": 1,
  "sources": [
    {
      "path": "assets/icon/samong-icon-small.svg",
      "hash": "bba4fb61c5ed66d33cf6c58bcefe7e037eb1dc144c8e08b407e00f210b9b679d",
      "start_line": 1,
      "end_line": 34
    },
    {
      "path": "assets/icon/samong-icon.svg",
      "hash": "db32a07445a833f7a7fda15e598ce60bd20adf16d862a11c42ed7b9cc6688351",
      "start_line": 1,
      "end_line": 70
    },
    {
      "path": "site/brand.html",
      "hash": "ae7366757349e78b348354f7c4f36a7b9af5652cca56cb7e92f44fe189147cfa",
      "start_line": 1,
      "end_line": 290
    },
    {
      "path": "site/brand/samong-lockup-mono.svg",
      "hash": "88900f8152e4f46581ec3bb0a011012e78c5b3f1cf2f11963cb2454422688f1b",
      "start_line": 1,
      "end_line": 33
    },
    {
      "path": "site/brand/samong-lockup.svg",
      "hash": "959798c5db40e0666dd31c33afdf315ba81d5c33a77e103c3cb06719d395e548",
      "start_line": 1,
      "end_line": 33
    },
    {
      "path": "site/brand/samong-mark-mono.svg",
      "hash": "3f4bcc81e729af9110bc72a44842752c123621a737d10cf0e5dfdfa62f4e578d",
      "start_line": 1,
      "end_line": 23
    },
    {
      "path": "site/brand/samong-mark.svg",
      "hash": "f5f2623adf0c4df70afbd96d9e6ad390e4bfeae8d2daad3c785f71a2207226e9",
      "start_line": 1,
      "end_line": 24
    },
    {
      "path": "site/brand/samong-wordmark-mono.svg",
      "hash": "318596b9a80ad4c9dffa6d5582a4723bf453f4ae476a3a657d87b19e02b2ca11",
      "start_line": 1,
      "end_line": 28
    },
    {
      "path": "site/brand/samong-wordmark.svg",
      "hash": "d4bdba8ef5a4593fbbe13d2bcd09173f36f8c14af0d7a0a6d297eb1a879b9f2a",
      "start_line": 1,
      "end_line": 28
    },
    {
      "path": "site/brand/social-preview.svg",
      "hash": "97d6c9be0b2d47b4d15b105e626021e2e5e2d1fea9fe1fca310482ffc150b5fd",
      "start_line": 1,
      "end_line": 153
    },
    {
      "path": "site/index.html",
      "hash": "36a4afd8dd1391d49f5691fc8e055ba8b6a1d63cff2035867e04bc5fc1c70d07",
      "start_line": 1,
      "end_line": 1238
    },
    {
      "path": "vercel.json",
      "hash": "ee89bd18a630545f9a1d1c4d11b074380298d571bce248452c57db0747845660",
      "start_line": 1,
      "end_line": 34
    }
  ]
}
```
