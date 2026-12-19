# การรายงานปัญหาและขอบเขตสิทธิ์ไฟล์

## 19 ธ.ค. 2026 · [[samong-p4-verification]]

ระบุ fastembed เป็น dependency ทางเลือก

## บันทึกก่อน P4

## ตรวจโค้ดวันที่ 17 ธ.ค. 2026

- รายการ dependency ระบุ tempfile ที่ใช้ในขั้นตอนเตรียมย้ายข้อมูล

## บันทึกเดิมวันที่ 28 พ.ย. 2026

CODE_OF_CONDUCT ครอบคลุมพื้นที่โครงการ เคารพคน/วิจารณ์งานและช่องทางmaintainer. SECURITY ขอprivate vulnerability report ระบุpathescape/reference write/localhostcrossorigin/installedvaulttrust/MCPscope/artifact; ไม่มีการส่งรายงานรอบนี้. LICENSE เป็น Apache2.0, NOTICEเครดิตSamong/PyThaiNLPและยกเว้นbrand. THIRD-PARTYแจกแจงdictionary/newmmและdirectRust/webdependenciesกับfontOFL. site/brand/LICENSE สงวนname/artwork อนุญาตnominative useตามproportions/clearspace/mono; ไม่ใช่Apacheครอบทุกasset. Fontlicenseทั้ง3คือSILOFL1.1พร้อมcopyright: bundlingต้องพกlicenseและmodifiedfontต้องตามreservednameเงื่อนไข. Cargo.lockปกติไม่มีlicense textครบทุกcrate แม้THIRD-PARTYมีประโยคเช่นนั้น; ต้องอ่านlicenseจริงในdependencyก่อนdistribution audit. บันทึกเป็นสรุปข้อความในrepo ไม่ใช่การตรวจใบอนุญาตtransitiveทุกแพ็กเกจ.

## ไฟล์ที่อ่าน

- CODE_OF_CONDUCT.md — บรรทัด 1–59
- SECURITY.md — บรรทัด 1–60
- LICENSE — บรรทัด 1–202
- NOTICE — บรรทัด 1–19
- THIRD-PARTY.md — บรรทัด 1–79
- site/brand/LICENSE — บรรทัด 1–59
- site/fonts/LICENSE-Bai-Jamjuree.txt — บรรทัด 1–93
- site/fonts/LICENSE-IBM-Plex-Mono.txt — บรรทัด 1–93
- site/fonts/LICENSE-IBM-Plex-Sans-Thai.txt — บรรทัด 1–93

## ความเชื่อมโยง

- [[samong-data-manifests]]
- [[samong-delivery-platforms]]

## ส่วนที่ยังไม่ทราบและข้อจำกัด

เป็นการวิเคราะห์ source แบบ static; ไม่ได้ยืนยันทุก branch ขณะรัน และไม่ถือว่าการสรุปครบไฟล์พิสูจน์พฤติกรรมครบทุก environment

## Source evidence

```json
{
  "version": 1,
  "sources": [
    {
      "path": "CODE_OF_CONDUCT.md",
      "hash": "8ccaa8dafefb590110f1e5d53c30dc032fee3a5f98e1608789a6f11ee908b019",
      "start_line": 1,
      "end_line": 59
    },
    {
      "path": "SECURITY.md",
      "hash": "b2fb0d3db2df638f767487b6983e76f196ddf55ed7a9d6e97d93e7155d981610",
      "start_line": 1,
      "end_line": 60
    },
    {
      "path": "LICENSE",
      "hash": "56d01dbc3e7fd656bee3aa33048b76cf49097b326a0b1831dce9af5b9d1ce709",
      "start_line": 1,
      "end_line": 202
    },
    {
      "path": "NOTICE",
      "hash": "db95d2ecbe404a04770208175ca22b365aefb8647a89b64bbf239741bb7553ed",
      "start_line": 1,
      "end_line": 19
    },
    {
      "path": "THIRD-PARTY.md",
      "hash": "b5427d268665bc006d7594c9ae359a41dec69a5dd669b480c9e339c8360130fa",
      "start_line": 1,
      "end_line": 79
    },
    {
      "path": "site/brand/LICENSE",
      "hash": "0bc3da886a666f9219b359ff5f18a766a9f27fba16f10f11d412855e378efaa6",
      "start_line": 1,
      "end_line": 59
    },
    {
      "path": "site/fonts/LICENSE-Bai-Jamjuree.txt",
      "hash": "687ea362320dc17897e5f2d91f58f43614c64a57de392014c336a457f8cffb43",
      "start_line": 1,
      "end_line": 93
    },
    {
      "path": "site/fonts/LICENSE-IBM-Plex-Mono.txt",
      "hash": "b4ae5c1d099ad76b8689b058d3698e46ab37f3a19a15b52a2998ea86004bdfce",
      "start_line": 1,
      "end_line": 93
    },
    {
      "path": "site/fonts/LICENSE-IBM-Plex-Sans-Thai.txt",
      "hash": "cb4a29e20cfc7cda3c3e5f347152d6b041d7424d45908824e3e515b4a11cbd56",
      "start_line": 1,
      "end_line": 93
    }
  ]
}
```
