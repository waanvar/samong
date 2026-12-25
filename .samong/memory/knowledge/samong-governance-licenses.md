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
      "hash": "dc28d5df5b03a2ea0057f75bd68c3e55e2f3421143900827de166a869d32900b",
      "start_line": 1,
      "end_line": 59
    },
    {
      "path": "SECURITY.md",
      "hash": "d978d9cc7d28cd6f44de442b191064043156940f7931cece3206f160d0df1395",
      "start_line": 1,
      "end_line": 60
    },
    {
      "path": "LICENSE",
      "hash": "83cb3a2fcf829b6138e095b083016c34ddcdfa07b68d38782722c14fcf85ace6",
      "start_line": 1,
      "end_line": 202
    },
    {
      "path": "NOTICE",
      "hash": "8501fcf7bef4db3a45dd50dc5e76b369660963d9a91aed5be0749db94157a86e",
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
      "hash": "d532b371bd7f704b2623f6dc20a0707ede98315f1cf675edfd994e91978f9319",
      "start_line": 1,
      "end_line": 59
    },
    {
      "path": "site/fonts/LICENSE-Bai-Jamjuree.txt",
      "hash": "f502919bf81764c6713c090fe2a4d7c024dfde875fea7c5eca4037cbc136de6c",
      "start_line": 1,
      "end_line": 93
    },
    {
      "path": "site/fonts/LICENSE-IBM-Plex-Mono.txt",
      "hash": "1accbdf877458fabdbc99a74d4b2cdfdd1e999bdf9606e83e80fa5d627d580c8",
      "start_line": 1,
      "end_line": 93
    },
    {
      "path": "site/fonts/LICENSE-IBM-Plex-Sans-Thai.txt",
      "hash": "1d9678544d765235ba4c1a61030ac636c7f2462274ce8ac46b5f817e2cedd0e7",
      "start_line": 1,
      "end_line": 93
    }
  ]
}
```
