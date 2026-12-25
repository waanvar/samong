# เทสต์วงจรโน้ต ขอบเขต และลิงก์ข้าม vault

## 18 ธ.ค. 2026 · [[samong-p3-verification]]

ยืนยัน CLI แยก path ต้นทางที่ซ้อนในโฟลเดอร์

## บันทึกก่อน P3

สำรวจ source ปัจจุบันผ่าน MCP วันที่ 28 พ.ย. 2026

## ขอบเขต

integrationสร้างโน้ต/reindex/search/links/graph/listและduplicate new phase1ตรวจrenamealiases/backlinks,deleteกับdangling,orphans,editor และincrementalที่assertงานที่ทำไม่assertwallclock

phase10จำลองrepoมีdependenciesเพื่อไม่ท่วมsearch,notes_dir/ignore/configerror,pathidentityชื่อซ้ำและtouchbytesเดิม phase13ตรวจinclude readonly/missingwarning/reference-onlycollisions และrenameไม่rewriteเอกสารคนอื่น phase2ใช้registryแยกทดสอบcrossvaultlinks,graphqualifiednodes,searchscopeและvaultadd/remove

ส่วนใหญ่สร้างtempvaultและSAMONG_CONFIG_DIRต่อfixture ไม่ใช้registryผู้ใช้จริง ชื่อและassertionที่มีไม่พิสูจน์ว่าguardของทุกwritepathเหมือนกัน เช่นต้องอ่านcmd_editประกอบ

## กรณีทดสอบรายไฟล์

### tests/integration.rs

- full_lifecycle_new_links_search_graph_list
- new_rejects_duplicate_title
- search_with_no_notes_reports_no_results

### tests/phase1.rs

- rename_rewrites_links_in_every_referencing_note
- rename_rejects_existing_target_and_missing_source
- delete_removes_note_and_reports_dangling_backlinks
- orphans_lists_only_unlinked_notes
- broken_reports_nothing_for_healthy_vault
- edit_runs_editor_and_reindexes
- incremental_reindex_touches_only_the_changed_note

### tests/phase10.rs

- a_repo_root_vault_indexes_only_the_projects_own_notes
- search_is_not_flooded_by_dependency_readmes
- doctor_reports_scope_and_what_it_skipped
- samongignore_can_re_include_notes_the_repo_gitignores
- notes_dir_narrows_a_vault_to_one_subtree
- a_config_typo_fails_loudly_instead_of_widening_the_scope
- notes_sharing_a_title_stay_separate_and_are_reported
- a_vault_with_duplicate_titles_settles_after_one_reindex
- rewriting_identical_bytes_does_not_reindex
- renaming_works_when_the_linking_note_lives_in_a_subdirectory

### tests/phase13.rs

- vendored_docs_join_the_same_vault_without_the_surrounding_noise
- doctor_separates_project_notes_from_reference_notes
- doctor_separates_collisions_that_matter_from_vendored_noise
- reference_notes_are_read_only
- renaming_a_project_note_leaves_reference_notes_alone
- a_missing_include_root_warns_but_never_fails
- broken_explains_that_missing_reference_sources_may_resolve_later
- doctor_points_at_include_when_dependency_docs_were_skipped

### tests/phase2.rs

- cross_vault_backlinks_are_visible_from_the_target_vault
- vault_list_and_remove_manage_the_registry
- graph_all_vaults_qualifies_every_node
- search_targets_a_specific_vault_or_all
- broken_understands_cross_vault_links

## ไฟล์ที่อ่าน

- tests/integration.rs — บรรทัด 1–96
- tests/phase1.rs — บรรทัด 1–212
- tests/phase10.rs — บรรทัด 1–249
- tests/phase13.rs — บรรทัด 1–302
- tests/phase2.rs — บรรทัด 1–185

## ความเชื่อมโยง

- [[samong-module-vault]]
- [[samong-module-scope]]
- [[samong-module-indexer]]
- [[samong-module-cli]]

## ส่วนที่ยังไม่ทราบและข้อจำกัด

เป็นการวิเคราะห์ source แบบ static; ไม่ได้ยืนยันทุก branch ขณะรัน และไม่ถือว่าการสรุปครบไฟล์พิสูจน์พฤติกรรมครบทุก environment

## Source evidence

```json
{
  "version": 1,
  "sources": [
    {
      "path": "tests/integration.rs",
      "hash": "831e4c22d3ef2c97420976218ac7312bad4a3b49bd13dc190c17c2442383abcc",
      "start_line": 1,
      "end_line": 96
    },
    {
      "path": "tests/phase1.rs",
      "hash": "08f52e84303ac3b2c39b9fd8b77dbbcb5f99c20d735094525b206882f8332c6d",
      "start_line": 1,
      "end_line": 212
    },
    {
      "path": "tests/phase10.rs",
      "hash": "8a3b0b54647c7d11f70dae3b2809beadf3333c9c29eba3faa42aea0d9548c58c",
      "start_line": 1,
      "end_line": 249
    },
    {
      "path": "tests/phase13.rs",
      "hash": "bc797286f0d4fedcc056bb89521d08335c65b12f8d14f74ffffd03aaefca1e2c",
      "start_line": 1,
      "end_line": 302
    },
    {
      "path": "tests/phase2.rs",
      "hash": "f6101932647b0abde2cf1276582a10af111215ddf6d49a9fd2b069b194774bbc",
      "start_line": 1,
      "end_line": 185
    }
  ]
}
```
