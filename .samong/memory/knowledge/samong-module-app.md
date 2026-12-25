# เปิดโปรแกรมครั้งแรกและเลือก port — app module

สำรวจ source ปัจจุบันผ่าน MCP วันที่ 28 พ.ย. 2026

## Boot และที่เก็บ

DEFAULT_PORT3117 ลอง12ports; choose_port probe /api/vaults ด้วยTCPtimeout400ms/read700ms/อ่านสูงสุด8192bytes ต้องเป็นHTTP200 application/json และbodyเริ่ม[ จึงถือเป็นSamong ถ้าไม่ใช่และbindได้ใช้portนั้น

ensure_a_vault ตรวจRegistry ถ้ามีอยู่แล้วไม่สร้างอะไร ถ้าไม่มีสร้าง Documents/Samong หรือ home/Samong, welcome Markdownสองไฟล์เชื่อมกันโดยไม่overwriteของเดิม แล้ว registerชื่อnotes

log_path อยู่config_dir/launcher.log สำหรับGUIlauncherผิดพลาดไม่มีterminal แยกการเลือกport/สร้างvaultจากตัวรันserverใน src/bin/samong-app.rs

probe เป็นheuristicไม่ใช่authentication; ไม่ควรอ้างว่าพิสูจน์ตัวserver ทุกไฟล์ต้นฉบับเป็นMarkdownไม่ย้ายเข้าdatabase Inline tests ตรวจdefaultfolder,welcomeไม่overwrite,deadportและserverที่ไม่ใช่Samong

## ไฟล์ที่อ่าน

- src/app.rs — บรรทัด 1–294

## ความเชื่อมโยง

- [[samong-entrypoints]]
- [[samong-module-registry]]
- [[samong-module-server]]

## ส่วนที่ยังไม่ทราบและข้อจำกัด

เป็นการวิเคราะห์ source แบบ static; ไม่ได้ยืนยันทุก branch ขณะรัน และไม่ถือว่าการสรุปครบไฟล์พิสูจน์พฤติกรรมครบทุก environment
## Source evidence

```json
{
  "version": 1,
  "sources": [
    {
      "path": "src/app.rs",
      "hash": "77ac3496f77a29a4074dfb0c8b0c0b84ff8085bec3c50251c0b0601bf24b7cbc",
      "start_line": 1,
      "end_line": 294
    }
  ]
}
```
