# เทสต์การค้น ภาษาไทย อันดับ และคำตอบที่ไม่ควรมี

## 18 ธ.ค. 2026 · [[samong-p2-verification]]

ใช้ registry ชั่วคราวรายเทสต์

## บันทึกก่อน P2

## ตรวจโค้ดวันที่ 17 ธ.ค. 2026

- การทดสอบสร้างดัชนีใหม่ลบเฉพาะ .samong/index ของ fixture

## บันทึกเดิมวันที่ 28 พ.ย. 2026

## ขอบเขต

evalทดสอบCLIจริงกับanswerkeysผิด/ชุดว่าง/ไทยไม่escape/noiseแยกจากMRR;explainถือให้hits/orderตรงplainsearchและบอกว่าmeaningไม่compileหรือยังไม่embed

phase3ตรวจคำไทยกลางประโยค,snippets,mixedEnglishและautomaticindexversionupgrade phase12spawnMCPจริงตรวจlimitรวมข้ามvault/default/clamp/junk phase24ตรวจdegreeboostชนะเมื่อใกล้กันแต่ไม่ทับrelevanceแรงกว่า phase25ตรวจfeatureoffคำสั่งembedต้องอธิบายชัดและไม่โฆษณาsemanticในdoctor

คำถามในfixturesเป็นregression ไม่ใช่ตัววัดคุณภาพสำหรับทุกprojectและไม่ยืนยันcross-language retrievalโดยไม่embedding

## กรณีทดสอบรายไฟล์

### tests/eval.rs

- a_typo_in_an_answer_key_is_reported_as_a_broken_question_set
- an_empty_question_set_is_refused_rather_than_scored_as_perfect
- a_question_the_vault_cannot_answer_is_counted_apart_from_the_hits
- a_miss_prints_what_came_back_instead
- every_line_of_samong_list_is_a_usable_answer_key
- thai_survives_the_report_unescaped

### tests/explain.rs

- the_explanation_lists_exactly_what_plain_search_returns
- the_explanation_says_why_meaning_did_or_did_not_take_part
- eval_explain_without_cosines_says_there_are_none_to_show

### tests/phase3.rs

- finds_thai_words_inside_unspaced_sentences
- thai_snippets_highlight_the_matched_words
- mixed_thai_english_notes_match_both_languages
- stale_index_version_triggers_automatic_full_reindex

### tests/phase12.rs

- search_limit_is_a_total_across_vaults_not_per_vault
- search_limit_is_clamped_and_survives_junk
- the_limit_is_documented_in_the_tool_schema

### tests/phase24.rs

- the_note_everything_links_to_wins_a_tie
- ranking_respects_the_limit
- a_strong_match_beats_a_popular_weak_one

### tests/phase25.rs

- embed_without_the_feature_explains_itself
- embed_is_listed_in_help
- search_is_unchanged_on_a_vault_with_no_embeddings
- doctor_says_nothing_about_embeddings_without_the_feature

## ไฟล์ที่อ่าน

- tests/eval.rs — บรรทัด 1–260
- tests/explain.rs — บรรทัด 1–128
- tests/phase3.rs — บรรทัด 1–121
- tests/phase12.rs — บรรทัด 1–192
- tests/phase24.rs — บรรทัด 1–118
- tests/phase25.rs — บรรทัด 1–94

## ความเชื่อมโยง

- [[samong-module-search]]
- [[samong-module-thai]]
- [[samong-module-ops]]
- [[samong-module-eval]]

## ส่วนที่ยังไม่ทราบและข้อจำกัด

เป็นการวิเคราะห์ source แบบ static; ไม่ได้ยืนยันทุก branch ขณะรัน และไม่ถือว่าการสรุปครบไฟล์พิสูจน์พฤติกรรมครบทุก environment

## Source evidence

```json
{
  "version": 1,
  "sources": [
    {
      "path": "tests/eval.rs",
      "hash": "7f36e03e89b62c085f06344ecb09630bd1fcef168288cede7b58e10a096f9a94",
      "start_line": 1,
      "end_line": 260
    },
    {
      "path": "tests/explain.rs",
      "hash": "8aa66fbb7324bb698d6e974884e9130a06b193228a8b385e353d19fb05134970",
      "start_line": 1,
      "end_line": 128
    },
    {
      "path": "tests/phase3.rs",
      "hash": "48881588f58e34f37e428003005c3d2d2d3455e39471a153f259b4e074d40459",
      "start_line": 1,
      "end_line": 121
    },
    {
      "path": "tests/phase12.rs",
      "hash": "572715df32d2d9729222145e3546fbee88c8d9cd98ba44ef1b79deeb9323ecba",
      "start_line": 1,
      "end_line": 192
    },
    {
      "path": "tests/phase24.rs",
      "hash": "0035278fe84a18693e54ff89f0cbe71b490cf0f3808323ad474d67ea2454133d",
      "start_line": 1,
      "end_line": 118
    },
    {
      "path": "tests/phase25.rs",
      "hash": "6333d9810c7a914fe6caa79fa3860a4045d8b6321c9b6e5c8de0eec374a39849",
      "start_line": 1,
      "end_line": 94
    }
  ]
}
```
