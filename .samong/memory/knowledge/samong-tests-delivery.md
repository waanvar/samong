# เทสต์แบ่งปัน ติดตั้ง ลายเซ็น และ launcher

## ตรวจรับ PR #17

phase28 ทดสอบ pack ผ่าน Git ในเครื่องแล้วติดตั้งด้วย vault install ตรวจว่าโน้ตใน memory ค้นเจอ ลบไม่ได้ และไฟล์ใน backup ไม่ถูกนับเป็นโน้ต

สำรวจ source ปัจจุบันผ่าน MCP วันที่ 28 พ.ย. 2026

## ขอบเขต

phase27packต้องlicense/destว่าง/ไม่.brain/ไม่หลุดdeleteddata/referenceoptin phase28cloneและupdateจากgitrepoในเครื่องตรวจconfig,ignore,readonlyและผลค้น phase29verify ลายเซ็น/pin/localchanges/unsignedและprovenance บางกรณีใช้SSHsigningด้วยkeyชั่วคราวและenvironmentเฉพาะ

phase30spawnsamong-appจริง ใช้fakehomeและconfig/portชั่วคราว ยืนยันfirstlaunchมีwelcome,launchซ้ำjoinserverและshutdownปิดprocessจริง phase5เสิร์ฟUIจำลองผ่านrouter_with_uiเพื่อยืนยันasset/fallbackSPA/API ไม่ใช่การทดสอบbrowserinteractionsทุกcomponent

## กรณีทดสอบรายไฟล์

### tests/phase27.rs

- pack_copies_notes_and_the_manifest_but_never_the_index
- a_deleted_notes_title_does_not_reach_the_packed_copy
- pack_refuses_a_vault_with_no_content_licence
- reference_notes_are_left_out_unless_asked_for
- pack_will_not_write_into_a_directory_that_already_has_files
- doctor_reports_what_the_vault_says_about_itself
- doctor_flags_a_missing_licence_only_on_a_vault_that_declares_a_source

### tests/phase28.rs

- install_clones_wires_scope_and_protects_the_buyer_from_committing_it
- installed_notes_are_searchable_linkable_and_refuse_to_be_edited
- update_pulls_new_content_and_says_what_moved
- update_says_something_useful_when_nothing_is_installed
- installing_twice_points_at_update_instead_of_clobbering

### tests/phase29.rs

- search_results_say_which_vault_they_came_from_and_under_what_licence
- the_readers_own_notes_are_not_attributed_to_anyone
- a_vault_with_no_stated_licence_says_so_in_every_result
- verify_reports_an_unsigned_vault_as_unproven_without_failing
- require_signature_turns_unproven_into_a_failure
- verify_notices_content_that_the_publisher_never_published
- a_pinned_vault_refuses_an_update_that_is_not_signed_by_the_same_key
- dropping_the_pin_lets_a_deliberate_update_through
- a_signed_vault_pins_its_publisher_and_verifies_against_it

### tests/phase30.rs

- double_clicking_it_creates_a_vault_with_notes_and_serves_them
- a_second_double_click_joins_the_running_one_instead_of_starting_another
- the_shutdown_endpoint_actually_stops_the_process

### tests/phase5.rs

- serves_spa_with_index_fallback_and_api

## ไฟล์ที่อ่าน

- tests/phase27.rs — บรรทัด 1–271
- tests/phase28.rs — บรรทัด 1–267
- tests/phase29.rs — บรรทัด 1–367
- tests/phase30.rs — บรรทัด 1–199
- tests/phase5.rs — บรรทัด 1–59

## ความเชื่อมโยง

- [[samong-module-app]]
- [[samong-entrypoints]]
- [[samong-module-install]]
- [[samong-module-verify]]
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
      "path": "tests/phase27.rs",
      "hash": "87c56d36f292d2874ca7037310e9cf489fca8486b2bfcb80924fe3318377aa06",
      "start_line": 1,
      "end_line": 271
    },
    {
      "path": "tests/phase28.rs",
      "hash": "baedd32f8e1d0a89da4763a0eba886a23ab01f79787721cf557a6a77cf85adec",
      "start_line": 1,
      "end_line": 267
    },
    {
      "path": "tests/phase29.rs",
      "hash": "e7a264a609d88a095a90b71b51cae815db2a9b45bb6b6a6714eb96b4e931691e",
      "start_line": 1,
      "end_line": 367
    },
    {
      "path": "tests/phase30.rs",
      "hash": "b28c3ac005eaa0162911e8141c4b4b6b245ef9e3c0d19c36198e7c80e41bf37b",
      "start_line": 1,
      "end_line": 199
    },
    {
      "path": "tests/phase5.rs",
      "hash": "f30ecf5c1848c56d6788755b9d75f4bb1346f6a3ee35041790ac5d58ba5adb93",
      "start_line": 1,
      "end_line": 59
    }
  ]
}
```
