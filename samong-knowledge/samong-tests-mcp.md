# เทสต์ REST MCP และ checkpoint ข้าม process

## 18 ธ.ค. 2026 · [[samong-p3-verification]]

ทดสอบกราฟข้าม vault และ doctor ผ่าน REST • ตรวจคำเตือนเมื่อไฟล์ที่อ้างในโน้ตถูกแก้ • ทดสอบว่า MCP ไม่เขียนหรือสะท้อน token จำลอง

## บันทึกก่อน P3

## 18 ธ.ค. 2026 · [[samong-p2-verification]]

ทดสอบ watcher ที่เพิ่มภายหลังและการปฏิเสธ PUT เมื่อ hash เก่า

## บันทึกก่อน P2

## ตรวจโค้ดวันที่ 17 ธ.ค. 2026

- เทสต์เพิ่มกรณีรหัสภาษาไทยเก่า การเปลี่ยน encoding และการตรวจ hash ข้าม process รวมถึงการบันทึกตาม layout ใหม่

## บันทึกเดิมวันที่ 28 พ.ย. 2026

## ขอบเขต

phase4มีหนึ่งasynctestเพื่อลดraceของprocess-globalregistryenv ทดสอบRESTCRUD,pathkeys,doctor,ThaiSearch,graph,addvault,pathtraversalและWebSocketจากแก้fileจริง phase7spawnstdioMCPตรวจhandshake/list9tools/read/save/search/linksและerror

save_note_preconditionsรันทดสอบหลายsession ตรวจbytesบนdiskไม่ใช่แค่error ทั้งblind/stale/deletednote/header-echoและupdateถูกhash

project_explorationเปิดMCPใหม่ต่อcall ตรวจmultilanguagePython/TS/SQL,readไม่markcoverage,partialresume,hashguard,การลบ.brainและreindex,RESTsearchsharedindex,sourcechanged/deleted,unionranges,scope/ignore,oversized/binaryและcorruptmetadata Unix-onlycaseตรวจsymlinkแยก

รอบสำรวจนี้อ่านsourceครบเพื่อจัดแผนที่เทสต์ ไม่ได้รันsuiteใหม่หรือโหลดmodel ผลรันทดสอบก่อนหน้านี้แยกในsamong-live-mcp-validation

## กรณีทดสอบรายไฟล์

### tests/phase4.rs

- rest_endpoints_and_websocket_events

### tests/phase7.rs

- mcp_session_covers_every_tool

### tests/project_exploration.rs

- knowledge_survives_sessions_and_reindex_and_is_searchable_from_mcp_and_web
- discovery_is_paginated_language_independent_and_respects_ignored_and_binary_files
- coverage_uses_union_of_current_ranges_and_reports_first_hole
- notes_dir_is_respected_and_unsearchable_destinations_fail_before_writing
- invalid_evidence_and_oversized_text_cannot_claim_progress
- source_and_destination_symlinks_cannot_escape_or_alias_the_vault

### tests/save_note_preconditions.rs

- an_unread_note_cannot_be_overwritten

## ไฟล์ที่อ่าน

- tests/phase4.rs — บรรทัด 1–387
- tests/phase7.rs — บรรทัด 1–150
- tests/project_exploration.rs — บรรทัด 1–445
- tests/save_note_preconditions.rs — บรรทัด 1–216

## ความเชื่อมโยง

- [[samong-module-server]]
- [[samong-module-mcp]]
- [[samong-project-discovery]]
- [[samong-live-mcp-validation]]

## ส่วนที่ยังไม่ทราบและข้อจำกัด

เป็นการวิเคราะห์ source แบบ static; ไม่ได้ยืนยันทุก branch ขณะรัน และไม่ถือว่าการสรุปครบไฟล์พิสูจน์พฤติกรรมครบทุก environment

## Source evidence

```json
{
  "version": 1,
  "sources": [
    {
      "path": "tests/phase4.rs",
      "hash": "8764b08a3e44264ae4c8743926afb3951318fc252714ee71a0a45156d6b8923a",
      "start_line": 1,
      "end_line": 387
    },
    {
      "path": "tests/phase7.rs",
      "hash": "f791fb87b465fd2c3a1aeec524819343035e42b3ba7396ee776058a026d678f2",
      "start_line": 1,
      "end_line": 150
    },
    {
      "path": "tests/project_exploration.rs",
      "hash": "4f3eb36a0820b98b82b8dae774c703e167181c21a7b173ca6d67224853c85742",
      "start_line": 1,
      "end_line": 445
    },
    {
      "path": "tests/save_note_preconditions.rs",
      "hash": "99e25b069548081e381c2dc5957546117ede5efe7713e60d155e188b6107968a",
      "start_line": 1,
      "end_line": 216
    }
  ]
}
```
