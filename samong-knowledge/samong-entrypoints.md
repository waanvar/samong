# สี่ executable และ build pipeline — entry points

## ตรวจโค้ดวันที่ 17 ธ.ค. 2026

- library เปิด exploration ให้เรียกได้โดยตรงและให้โมดูลภายในใช้ storage เพื่อเลือก layout

## บันทึกเดิมวันที่ 28 พ.ย. 2026

## จุดเริ่มโปรแกรม

| ไฟล์ | หน้าที่ |
|---|---|
| src/main.rs | เรียกsamong::cli::run |
| src/bin/samong-mcp.rs | อ่านstdinทีละline ข้ามว่าง ส่งให้mcp.handle_line เขียน/flushเฉพาะJSONresponseบนstdout pipeปิดจบloop |
| src/bin/samong-server.rs | Clapแบบbareหรือstart, --port(default3117), --ui, --no-open แล้วserver.runบนTokio |
| src/bin/samong-app.rs | WindowsGUIsubsystem,อ่านSAMONG_PORT/SAMONG_NO_OPEN,choose_port,ensure_a_vault,เช็กembeddedUI,สร้างruntimeแล้วserver.run; errorเขียน/เปิดlauncher.logและexit1 |
| src/lib.rs | ประกาศโมดูลร่วม;semantic/vectorsมีcfgfeatureguard |
| build.rs | เฉพาะhostWindowsใช้winresourceฝังico/version;iconหายpanic,resourcecompilerล้มwarning;release-stageต้องตรวจอีกชั้น |

Launcherตรวจพบserverเดิมจะเปิดbrowserแล้วไม่สร้างใหม่ welcomeไฟล์ไม่overwrite Log::openใช้File::createจึงtruncateต่อlaunchแม้มีcommentเรียกว่าappend-only การไม่มีUIไม่ควรเปิดbrowserว่าง และcompilebinaryอย่างเดียวไม่อัปเดตembeddedUI ต้องbuildwebก่อน

## Environment และขอบเขต

SAMONG_CONFIG_DIRแยกregistry/model/log, SAMONG_PORTเปลี่ยนเริ่มport, SAMONG_NO_OPENมีค่าใดก็ปิดเปิดbrowser ไม่มีการสร้างAIagentอัตโนมัติจากentrypointเหล่านี้

## ไฟล์ที่อ่าน

- src/main.rs — บรรทัด 1–3
- src/bin/samong-mcp.rs — บรรทัด 1–23
- src/bin/samong-server.rs — บรรทัด 1–91
- src/bin/samong-app.rs — บรรทัด 1–120
- src/lib.rs — บรรทัด 1–33
- build.rs — บรรทัด 1–66

## ความเชื่อมโยง

- [[samong-module-app]]
- [[samong-module-server]]
- [[samong-module-mcp]]
- [[samong-module-cli]]
- [[samong-delivery-ci]]

## ส่วนที่ยังไม่ทราบและข้อจำกัด

เป็นการวิเคราะห์ source แบบ static; ไม่ได้ยืนยันทุก branch ขณะรัน และไม่ถือว่าการสรุปครบไฟล์พิสูจน์พฤติกรรมครบทุก environment

## Source evidence

```json
{
  "version": 1,
  "sources": [
    {
      "path": "src/main.rs",
      "hash": "08dc429964f10a601e38f9ec0476cfd3c2f5f7da0555210ed95cd3dd0570e56f",
      "start_line": 1,
      "end_line": 3
    },
    {
      "path": "src/bin/samong-mcp.rs",
      "hash": "086615532bed5e2a9c9444d9bb5bacdb4f5b4e0dcd993fb5372bdd7980cdc95b",
      "start_line": 1,
      "end_line": 23
    },
    {
      "path": "src/bin/samong-server.rs",
      "hash": "81cf4249c169eafc4af79ccad3b53425a45e23132f5cb1105445295d62c575ab",
      "start_line": 1,
      "end_line": 91
    },
    {
      "path": "src/bin/samong-app.rs",
      "hash": "e267bec72b41626406ff11bfc6c3d2ebb9239610b1cac7168a4b9244f356c89d",
      "start_line": 1,
      "end_line": 120
    },
    {
      "path": "src/lib.rs",
      "hash": "bca365efcc552367591ac03598369b9290b420aa8e8dc9f3b6ab1adbe99138e5",
      "start_line": 1,
      "end_line": 33
    },
    {
      "path": "build.rs",
      "hash": "786fd621eb0d25d81e908630b7b8b1959a236657c90915b3bb054ffe444516a3",
      "start_line": 1,
      "end_line": 66
    }
  ]
}
```
