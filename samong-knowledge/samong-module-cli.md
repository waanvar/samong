# คำสั่งผู้ใช้และเงื่อนไขงาน — CLI module

## ตรวจรับ PR #17

pack สำหรับ layout ใหม่สร้าง .samong/.gitignore จากกฎมาตรฐาน โดยไม่คัดลอกกฎเฉพาะเครื่องของเจ้าของ

## 18 ธ.ค. 2026 · [[samong-p3-verification]]

CLI แสดงสถานะโน้ตและไฟล์ที่หาไม่พบ กราฟคงโฟลเดอร์ต้นทาง

## บันทึกก่อน P3

## ตรวจโค้ดวันที่ 17 ธ.ค. 2026

- CLI มี migrate และ --dry-run ส่วน pack ใช้ manifest ตาม layout และคัดเฉพาะโน้ตตาม scope โดยปกติจะข้าม reference ส่วน edit ตรวจสิทธิ์ก่อนเปิด editor

## บันทึกเดิมวันที่ 28 พ.ย. 2026

## จุดเข้าและการเลือกvault

cli.run ใช้Clapและcurrent_dirเป็นvaultdefault คำสั่งsearch/evalเลือกทะเบียนด้วย --vault; search --all-vaults วนผลทีละvault (ไม่limitรวมแบบMCP) --vaultขัดกับ --all-vaults

## เมนูคำสั่ง

| คำสั่ง | การทำงาน/เงื่อนไข |
|---|---|
| new | create_note(title) แล้วreindex |
| edit | find_note(titleตัวแรก),เรียก EDITORหรือnotepad/vi,exitสำเร็จแล้วreindex |
| delete | ห้ามreference,หาincomingตามtitle,remove,reindex,เตือนdangling |
| rename | ห้ามreference/ชื่อใหม่ซ้ำ,rewritebacklinksยกเว้นreferenceด้วยfs.write,renamefile,reindex |
| list / links / graph | listคืนpath; linksรวมชื่อซ้ำและรองรับcrossvault; graphแสดงedges |
| orphans / broken | ตรวจbacklinksว่างหรือtargetไม่resolveทั้งlocal/crossvault;เตือนmissingincludes |
| reindex / watch / doctor | forcefullตามflag; watcher; healthแยกproject/reference/titlecollisions |
| embed | ต้องfeaturesemantic; referenceเป็นopt-in |
| eval | TOMLquestions,hit@k/MRR/noise,floorsweep,explaincosine |
| pack | ต้องvaultlicenseและdestว่าง,copy scopednotes+manifest,ไม่.brain;referenceexcludedเว้นflag |
| vault add/list/remove | ทะเบียนเครื่อง ไม่ลบfolder |
| vault install/update/verify | gitclone,scope+ignore,signerpin,ff-onlyupdate,require-signatureoptional |
| update --check | ตรวจ/อัปเดตexecutablesผ่านmoduleupdate |

## เงื่อนไขและความเสี่ยงที่พบ

CLIหลายคำสั่งใช้titleและเลือกfirstpathเมื่อซ้ำ ต่างจากREST/MCPpath; renameหลายไฟล์ไม่ใช่transactionเดียวและrewriteใช้fs.write ไม่ใช่atomicwriterทั้งหมด EDITORแยกด้วยsplit_whitespaceจึงไม่ใช่shellquotingparser

ข้อสงสัยเรื่อง cmd_edit ได้รับการแก้ไขเมื่อ 17 ธ.ค. ดู [[samong-module-storage]] ส่วน cmd_vault_updateพิมพ์errorรายinstallationแล้วจบOkได้;จึงอ่านstatusข้อความร่วมกับexitcode

ไม่เรียกคำสั่งแก้/ลบ/ติดตั้งจากการสำรวจนี้ เพื่อคงsourceworkingtreeของผู้ใช้

## ไฟล์ที่อ่าน

- src/cli.rs — บรรทัด 1–1618

## ความเชื่อมโยง

- [[samong-module-vault]]
- [[samong-module-search]]
- [[samong-module-ops]]
- [[samong-module-install]]
- [[samong-module-verify]]
- [[samong-module-eval]]
- [[samong-module-update]]

## ส่วนที่ยังไม่ทราบและข้อจำกัด

เป็นการวิเคราะห์ source แบบ static; ไม่ได้ยืนยันทุก branch ขณะรัน และไม่ถือว่าการสรุปครบไฟล์พิสูจน์พฤติกรรมครบทุก environment

## Source evidence

```json
{
  "version": 1,
  "sources": [
    {
      "path": "src/cli.rs",
      "hash": "431387d2ef61593c63660c0827aca84bc7458cdf7c51527e83ea311e5e53a3d9",
      "start_line": 1,
      "end_line": 1618
    }
  ]
}
```
