# ตรวจลายเซ็นและ pin ผู้เผยแพร่ — verify module

สำรวจ source ปัจจุบันผ่าน MCP วันที่ 28 พ.ย. 2026

## หลักการ

ตรวจ commit signature ไม่ใช่เฉพาะ tag เพราะ update ตาม branch ใช้ git log --format=%G? แยก Trust: Good,Untrusted,Stale,Bad,KeyUnavailable,Unsigned sound เฉพาะGood/Untrusted

PIN_KEY=samong.signer เก็บใน local gitconfig ของ clone pin_signer ทำเมื่อ signature soundและkeyไม่ว่าง unsignedไม่pin; identityเทียบkey/fingerprint ไม่ใช่ชื่อsignerที่เจ้าของเลือกเอง

## เงื่อนไข

Report รวม HEADsignature,pinnedkey และ git status --porcelain รวมuntracked is_wrong เมื่อsignatureBad, pinเปลี่ยน/หาย หรือมีlocalchanges; is_proven เมื่อsoundและไม่wrong ดังนั้น unsignedอาจไม่wrongแต่ยังไม่proven

check_before_moving_to ทำก่อนmerge หากไม่มีpinยอมผ่าน ถ้ามีต้องsoundและkeyตรง; ถ้าไม่ผ่าน errorบอกให้ตรวจผู้เผยแพร่ก่อนเปลี่ยนpin ไม่แก้pinให้อัตโนมัติ

เป็นtrust-on-first-useบนkeyringเครื่องผู้ใช้ ไม่พิสูจน์ตัวบุคคลด้วยตัวมันเอง และไม่ใช่ลายเซ็น Windows/macOSbinary Inline tests ตรวจstatuscodes,untrustedgoodsignature,pinchange,signaturedropและlocaledits

## ไฟล์ที่อ่าน

- src/verify.rs — บรรทัด 1–328

## ความเชื่อมโยง

- [[samong-module-git]]
- [[samong-module-install]]
- [[samong-module-cli]]

## ส่วนที่ยังไม่ทราบและข้อจำกัด

เป็นการวิเคราะห์ source แบบ static; ไม่ได้ยืนยันทุก branch ขณะรัน และไม่ถือว่าการสรุปครบไฟล์พิสูจน์พฤติกรรมครบทุก environment
## Source evidence

```json
{
  "version": 1,
  "sources": [
    {
      "path": "src/verify.rs",
      "hash": "fb39d8a945a702de6b8bd4c09cf521f0c1246ee39a1c6bddce1c005f12810b42",
      "start_line": 1,
      "end_line": 328
    }
  ]
}
```
