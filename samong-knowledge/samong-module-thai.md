# ตัดคำไทยและข้อจำกัดภาษาอื่น — thai tokenizer

สำรวจ source ปัจจุบันผ่าน MCP วันที่ 28 พ.ย. 2026

## ขั้นตอน

ThaiTokenizer แบ่งข้อความเป็น Thai/non-Thai runs โดยช่วง Unicode U+0E00–U+0E7F แล้วใช้ newmm ของ nlpo3 กับ Thai ส่วน non-Thai แบ่งเป็น maximal alphanumeric words ไม่ได้มีตัวตัดคำจีน/ญี่ปุ่นหรือแยก camelCase โดยเฉพาะ

newmm สร้าง OnceLock singleton จาก assets/words_th.txt ที่ include_str ฝังตอน compile ตัดบรรทัดว่างก่อนสร้าง dictionary ไม่โหลดเครือข่ายตอนค้น

Token เก็บ byte offset_from/to, positionเพิ่มทีละหนึ่ง และ position_length1; Thai offsets สะสมความยาว segment ให้ย้อน sliceกลับ sourceได้ Tantivyชั้นsearchเป็นผู้lowercaseและจำกัดlongtoken

## หลักฐานและขอบเขต

Inline tests ตรวจคำไทยกลางประโยค mixedThaiEnglish, offsets, positions และpunctuation การอ่านผ่านMCPรอบนี้อ่าน thai.rs ครบ แต่ dictionaryใหญ่เกิน1MiBจึงเป็น unreadable ใน survey ไม่อ้างว่าได้ตรวจรายการคำทุกคำ

## ไฟล์ที่อ่าน

- src/thai.rs — บรรทัด 1–212

## ความเชื่อมโยง

- [[samong-module-search]]
- [[samong-docs-history]]
- [[samong-data-manifests]]

## ส่วนที่ยังไม่ทราบและข้อจำกัด

เป็นการวิเคราะห์ source แบบ static; ไม่ได้ยืนยันทุก branch ขณะรัน และไม่ถือว่าการสรุปครบไฟล์พิสูจน์พฤติกรรมครบทุก environment
## Source evidence

```json
{
  "version": 1,
  "sources": [
    {
      "path": "src/thai.rs",
      "hash": "748107ec0f360f5e7656b6ea5a303bcd2014dfe94ac490f23e152a11ba55329b",
      "start_line": 1,
      "end_line": 212
    }
  ]
}
```
