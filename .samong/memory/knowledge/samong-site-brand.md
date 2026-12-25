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
      "hash": "3ee746575b9806d7dae3728a83abc06fdf0e052717024ce8ce89a44ab0989693",
      "start_line": 1,
      "end_line": 34
    },
    {
      "path": "assets/icon/samong-icon.svg",
      "hash": "0f6df6054b53f0504c6f5bb4e11802f74213a6e3122183c1c16c3acafacb2f10",
      "start_line": 1,
      "end_line": 70
    },
    {
      "path": "site/brand.html",
      "hash": "06a17618db044d63ad4a23f79bf7aaad0dbfd92626f853472f66798c13133c5c",
      "start_line": 1,
      "end_line": 290
    },
    {
      "path": "site/brand/samong-lockup-mono.svg",
      "hash": "4cc7440ce6acf6500bfd4ed727bed97e3cfe70e9540deb7b5efa5d568844f032",
      "start_line": 1,
      "end_line": 33
    },
    {
      "path": "site/brand/samong-lockup.svg",
      "hash": "3811508ef69fb186a963c04fd649c0b2dcbb454bc054afed37416f1c19772f0c",
      "start_line": 1,
      "end_line": 33
    },
    {
      "path": "site/brand/samong-mark-mono.svg",
      "hash": "eed77c97ecff5edb9f75862a0a5d4186a7d965cb44d4e5e360c9bb4ccfb11b40",
      "start_line": 1,
      "end_line": 23
    },
    {
      "path": "site/brand/samong-mark.svg",
      "hash": "3b2be4bbf6b17339746e89b77f819d3164d117d6cc9042a5780acabd1b278d0e",
      "start_line": 1,
      "end_line": 24
    },
    {
      "path": "site/brand/samong-wordmark-mono.svg",
      "hash": "a86ed948d4f78d61aae81fc99073a114421ad0b2173c91de121b608290aab846",
      "start_line": 1,
      "end_line": 28
    },
    {
      "path": "site/brand/samong-wordmark.svg",
      "hash": "60a280baa771a3ee7e73b8606bb847613dbdf2663a36b3d72db59c90fbb872c3",
      "start_line": 1,
      "end_line": 28
    },
    {
      "path": "site/brand/social-preview.svg",
      "hash": "39e61b0eef7f644e3b65d04ebaa39bc366ca072f160753462a6030c6a7857138",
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
      "hash": "d60e09f03330862623abb8fd80b4ff122086dfdf0941ab282ca6fb1a08a1a784",
      "start_line": 1,
      "end_line": 34
    }
  ]
}
```
