# HTTP API, WebSocket และตัวเสิร์ฟเว็บ — server module

## 18 ธ.ค. 2026 · [[samong-p3-verification]]

REST ส่งคำเตือนและ missing_paths พร้อมเชื่อมกราฟข้าม vault ไปที่ไฟล์

## บันทึกก่อน P3

## 18 ธ.ค. 2026 · [[samong-p2-verification]]

รองรับ conditional PUT และเริ่ม watcher เมื่อเพิ่ม vault ผ่าน API

## บันทึกก่อน P2

สำรวจ source ปัจจุบันผ่าน MCP วันที่ 28 พ.ย. 2026

## การประสานงาน

AppState มี process-local io_lock, broadcast channel64 และshutdownNotify; run_opทำงานblockingใต้Mutexเพื่อไม่เปิดredbhandlesชนกันภายในserverเดียว ไม่ใช่lockข้ามMCP/CLIprocess Errorแปลงเป็น JSON error และ404/400/500

## Routes และเส้นทางข้อมูล

| Route | อ่าน/เขียน |
|---|---|
| GET /api/vaults | Registry.list |
| POST /api/vaults | registercanonicalpath แล้ว reindex (หลายขั้น) |
| GET /api/vaults/{vault}/notes | Scope → vault.list_notes |
| GET /api/notes/{vault}/{path} | ตรวจkey/ไฟล์ → content/reference/source |
| PUT /api/notes/{vault}/{path} | ห้ามreference → atomicMarkdownwrite → reindex → เช็กว่าอยู่scope → saved/indexed + broadcast |
| DELETE /api/notes/{vault}/{path} | ห้ามreference → หาdanglingจากbacklinks(title) → removefile → reindex → broadcast |
| GET /api/links/{vault}/{path} | reindex → forward/bytitle/backlinks + Registry crossvault |
| GET /api/vaults/{vault}/doctor | scope.audit + reindex + duplicatedtitles + optionalembeddings |
| GET /api/search?q&vault&limit | reindexแต่ละvault → ops.search_vault; คืนสะสมlimitต่อvault ไม่sort/truncateรวมแบบMCP |
| GET /api/graph?vault | listnotes+alledges → resolvetitlesเป็นkeys → missing stubs; allvault modequalifyid |
| GET /ws | push ChangeEvent(vault,indexed,removed), laggedข้าม |
| POST /api/shutdown | notifygracefulshutdown |

## Watch และ UI

spawn_watcher watchvaultrootsrecursiveตั้งแต่ตอนเริ่ม ต่างจากCLIwatchที่ใช้Scope.watch_targets กรองเฉพาะevent.mdและไม่อยู่.brain,debounce300ms,reindexแล้วbroadcastเมื่อมีผล run โหลดregistry/reindex,เริ่มbest-effortupdatecheckthread,watcher,bind127.0.0.1,เสิร์ฟ --ui หากมีindex.html มิฉะนั้นembedded web/dist หรือหน้าอธิบายnoUI fallbackSPA

## ขอบเขตที่ต้องตรวจเพิ่ม

REST PUT ไม่มีbase_hashแบบMCP; search/readอาจสร้างหรืออัปเดตderivedindex; watcherชุดvaultเป็นsnapshotตอนstartup ทำให้ POSTaddvaultภายหลังอาจยังไม่watchvaultใหม่นั้น ต้องยืนยันruntime ส่วนcrossvaultgraphยังต้องตรวจresolutionของqualifiedtargetเมื่อเทียบidแบบpath

การสำรวจรอบนี้ไม่ทดสอบmutationลบโน้ตจริงและไม่ขยายlistenerออกนอกlocalhost

## ไฟล์ที่อ่าน

- src/server.rs — บรรทัด 1–1259

## ความเชื่อมโยง

- [[samong-module-registry]]
- [[samong-module-indexer]]
- [[samong-module-ops]]
- [[samong-ui-app]]
- [[samong-web-search-flow]]
- [[samong-ui-health]]

## ส่วนที่ยังไม่ทราบและข้อจำกัด

เป็นการวิเคราะห์ source แบบ static; ไม่ได้ยืนยันทุก branch ขณะรัน และไม่ถือว่าการสรุปครบไฟล์พิสูจน์พฤติกรรมครบทุก environment

## Source evidence

```json
{
  "version": 1,
  "sources": [
    {
      "path": "src/server.rs",
      "hash": "a302c5e257ceb3e73b3451e379f351bd987c8e5398cce083d396a8f5d160c761",
      "start_line": 1,
      "end_line": 1259
    }
  ]
}
```
