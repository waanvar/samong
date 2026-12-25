# เทสต์ที่ผูกเอกสาร ดีไซน์ และ manifest กับโค้ด

## 24 ธ.ค. 2026 · เตรียม 0.8.0

tests/mcp_registry.rs ตรวจเลขรุ่นของ web/package.json รวมทั้ง version ระดับบนและ packages[""] ใน lockfile เทียบกับ CARGO_PKG_VERSION

สำรวจ source ปัจจุบันผ่าน MCP วันที่ 28 พ.ย. 2026

## สิ่งที่ป้องกัน

design_systemอ่านtokenstableในDESIGNเทียบstylesheetdark/light,ห้ามrawcolorนอกtoken,ห้ามcolortransition,animationต้องguardreducedmotion และvault huesตรงกันCSS/canvas/site ตรวจstructureไม่ใช่ภาพหรือcontrastทุกจุด

msrvเทียบCargo.tomlกับREADME/AGENTSและCLAUDEimport ไม่ได้compileด้วยRustversionนั้นเอง

mcp_registryเทียบserver.json namespace/version/packageURL/schema constraintsกับCargo และmanifesttoolsเทียบtool_namesจริงพร้อมplatformoverrides จึงจับโฆษณาtoolที่ยังไม่มีได้

## กรณีทดสอบรายไฟล์

### tests/design_system.rs

- the_token_table_in_the_design_doc_matches_the_stylesheet
- colours_are_written_only_in_the_token_blocks
- colour_is_never_transitioned
- every_animation_waits_for_reduced_motion_to_be_off
- vault_hues_agree_across_the_stylesheet_the_canvas_and_the_site
- the_site_keeps_the_apps_dark_palette
- the_reader_sees_through_comments_and_nesting

### tests/msrv.rs

- readme_states_the_msrv_that_cargo_enforces
- the_agent_instructions_state_the_msrv_that_cargo_enforces
- claude_md_imports_the_shared_instructions_and_adds_none_of_its_own

### tests/mcp_registry.rs

- the_server_name_is_in_the_namespace_github_oidc_can_prove
- server_json_names_the_same_version_as_the_crate
- the_bundle_url_satisfies_what_the_registry_requires
- the_fields_stay_within_the_registry_limits
- the_bundle_manifest_lists_the_tools_the_mcp_server_actually_has

## ไฟล์ที่อ่าน

- tests/design_system.rs — บรรทัด 1–341
- tests/msrv.rs — บรรทัด 1–122
- tests/mcp_registry.rs — บรรทัด 1–170

## ความเชื่อมโยง

- [[samong-ui-design-build]]
- [[samong-delivery-ci]]
- [[samong-delivery-mcpb]]

## ส่วนที่ยังไม่ทราบและข้อจำกัด

เป็นการวิเคราะห์ source แบบ static; ไม่ได้ยืนยันทุก branch ขณะรัน และไม่ถือว่าการสรุปครบไฟล์พิสูจน์พฤติกรรมครบทุก environment
## Source evidence

```json
{
  "version": 1,
  "sources": [
    {
      "path": "tests/design_system.rs",
      "hash": "5cced36dd44bf988f6eb4cce7ef52b0075c92968f239eb3bc4f1a9e3710bf08b",
      "start_line": 1,
      "end_line": 341
    },
    {
      "path": "tests/msrv.rs",
      "hash": "aeb3ddd4c49594a217e20a5d8a97fadafc83ff3c0f8d3a8db07b0a2c4306c72b",
      "start_line": 1,
      "end_line": 122
    },
    {
      "path": "tests/mcp_registry.rs",
      "hash": "a04417a534c06273bb1845ca55248060564b1b4f2c7d7b7956792048ec055cde",
      "start_line": 1,
      "end_line": 170
    }
  ]
}
```
