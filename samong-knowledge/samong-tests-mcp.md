# เทสต์ REST MCP และ checkpoint ข้าม process

สำรวจ source ปัจจุบันผ่าน MCP วันที่ 28 พ.ย. 2026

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

- tests/phase4.rs — บรรทัด 1–314
- tests/phase7.rs — บรรทัด 1–150
- tests/project_exploration.rs — บรรทัด 1–387
- tests/save_note_preconditions.rs — บรรทัด 1–202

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
      "hash": "0db20809c6982c3b4a524b3a78ea95254afc087d76f376413194dbfbad47d02f",
      "start_line": 1,
      "end_line": 314
    },
    {
      "path": "tests/phase7.rs",
      "hash": "f791fb87b465fd2c3a1aeec524819343035e42b3ba7396ee776058a026d678f2",
      "start_line": 1,
      "end_line": 150
    },
    {
      "path": "tests/project_exploration.rs",
      "hash": "1a59962b328d0d0da5980b5a40e8f2ef83d4700179be8ab1105a2654d92e2597",
      "start_line": 1,
      "end_line": 387
    },
    {
      "path": "tests/save_note_preconditions.rs",
      "hash": "f4150bc2ba99e02bd099f0fb096884bff432ed41fdea6aa2db03227f67adc113",
      "start_line": 1,
      "end_line": 202
    }
  ]
}
```
