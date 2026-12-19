# อัปเดต executable จาก release — update module

## 19 ธ.ค. 2026 · [[samong-p4-verification]]

อัปเดต launcher ด้วย หยุดเมื่อเกิดข้อผิดพลาดและเปลี่ยน CLI ท้ายสุดเพื่อให้ลองซ้ำได้

## บันทึกก่อน P4

สำรวจ source ปัจจุบันผ่าน MCP วันที่ 28 พ.ย. 2026

## การตรวจและดาวน์โหลด

latest_version อ่าน GitHub ReleaseList ของ waanvar/samong; notify_if_outdated เป็น best-effort และเงียบเมื่อเช็กไม่ได้ run(check_only) ตรวจ target OS/archที่มีasset, semverใหม่ แล้วใช้ self_update GitHub backend พร้อม versioned assetidentifier และ archivepath samong-vVERSION-TARGET/BIN

## เขียนอะไร

หา install_dir จาก current_exe และระบุ bin_install_path แยกแต่ละชื่อเพื่อไม่เขียนทับ executableเดิมสามรอบ ค่า BINARIES ปัจจุบันมี samong,samong-server,samong-mcp เท่านั้น ไม่มี samong-app แม้ package มี launcherสี่ตัว ควรติดตามเป็นข้อจำกัด updater

ล็อกbinaryตัวหนึ่งจะรายงานskippedและทำตัวอื่นต่อ ถ้าreplaced=0errorดัง ถ้าpartialรายงานชื่อที่ยังเก่า; เช็กเครือข่ายไม่ได้หรือไม่มีreleaseรายงานแล้วคืนOk ไม่ได้หมายความว่าได้ติดตั้งสำเร็จ

รอบสำรวจนี้ไม่เรียก update จริงและไม่ยืนยัน releaseภายนอกล่าสุด Inline tests ตรวจsemver,target,archivepathและZIPdeflatecompiled

## ไฟล์ที่อ่าน

- src/update.rs — บรรทัด 1–278

## ความเชื่อมโยง

- [[samong-module-cli]]
- [[samong-module-app]]
- [[samong-delivery-ci]]

## ส่วนที่ยังไม่ทราบและข้อจำกัด

เป็นการวิเคราะห์ source แบบ static; ไม่ได้ยืนยันทุก branch ขณะรัน และไม่ถือว่าการสรุปครบไฟล์พิสูจน์พฤติกรรมครบทุก environment

## Source evidence

```json
{
  "version": 1,
  "sources": [
    {
      "path": "src/update.rs",
      "hash": "7dda26f096185bbbd98cd5d15543776a81184b65d6beb4245f6b80dae19b2645",
      "start_line": 1,
      "end_line": 278
    }
  ]
}
```
