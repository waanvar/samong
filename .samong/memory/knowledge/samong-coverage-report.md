# รายงานสำรวจครบและตรวจ checkpoint ข้าม session

## P9.1 หลังย้ายข้อมูล

หลักฐานของโปรเจกต์นี้ใช้ LF ตาม Git เพื่อให้ checkout บน Windows และ Unix ตรงกัน เปลี่ยน hash เฉพาะเมื่อยืนยันเนื้อหาเดิมหลังแปลงตัวจบบรรทัด หรือทบทวนการเปลี่ยนกฎ Git, CI และ notes/START.md แล้ว เก็บช่วงหลักฐานบางส่วนตามเดิม

## 24 ธ.ค. 2026 · เตรียม 0.8.0

เพิ่ม MIGRATION.md ในบัญชีส่วนแรก และทบทวนหลักฐานของไฟล์ที่แก้ใน P7 ดู [[samong-module-storage]] สำหรับผลซ้อม

## 19 ธ.ค. 2026 · [[samong-p4-verification]]

เพิ่มบันทึก P4

## บันทึกก่อน P4

## 18 ธ.ค. 2026 · [[samong-p3-verification]]

ตรวจหลักฐานในผลค้นโดยสำรวจหนึ่งรอบและอ่านไฟล์ต้นทางที่อ้างถึง • MCP เตือนสถานะและหลักฐานในผลค้น พร้อมปฏิเสธการบันทึก credential ที่ตรวจพบ • ตรวจคำเตือนเมื่อไฟล์ที่อ้างในโน้ตถูกแก้ • เพิ่มบันทึกตรวจสอบ P3

## บันทึกก่อน P3

## 18 ธ.ค. 2026 · [[samong-p2-verification]]

read_note ตาม section ไม่ส่ง base_hash • รวมสามสาขาใน codex/storage-handoff แล้ว ยังไม่ release หรือย้ายข้อมูลจริง

## บันทึกก่อน P2

## ตรวจโค้ดวันที่ 17 ธ.ค. 2026

ตรวจสำเนาโครงการด้วย MCP พบ 180 ไฟล์ อ่านได้ 158 ไฟล์ รวม 39881 บรรทัด อีก 22 ไฟล์อยู่นอกขอบเขตการอ่านข้อความ โดย pkg.txt ถูกตัดออกตาม .gitignore ดู [[samong-module-storage]] และ [[samong-coverage-files-2]] สำหรับงานย้ายข้อมูล

ทดสอบกับสำเนาแยกที่มีโน้ตความรู้ 59 ไฟล์ ผ่าน MCP คนละ process ก่อนย้าย หลังย้าย และหลัง reindex --full ทั้งสามรอบได้ summarised 158, pending 0, unreadable 22 ไม่มี stale_notes หรือ missing_or_excluded_sources ตรวจเทียบเนื้อหาทั้ง 59 ไฟล์กับทั้ง backup และ memory ตรงกันทุกไบต์ การตรวจนี้ไม่ได้ย้าย vault ต้นฉบับ

## บันทึกเดิมวันที่ 28 พ.ย. 2026

## ผลสำรวจวันที่28พ.ย.2026

| รายการ | ผล |
|---|---:|
| ไฟล์ใน inventory ตามขอบเขต | 179 |
| อ่านและบันทึกบทสรุปครบช่วงของ hash ปัจจุบัน | 156 |
| source lines ที่บันทึกหลักฐานครบ | 39009 |
| pending / partial / changed | 0 |
| unreadable | 23 |
| stale evidence notes / missing-or-excluded sources ที่ survey รายงาน | 0 / 0 |

เพิ่มความรู้53โน้ตในรอบนี้ (รวมรายงานนี้) ต่อจาก5โน้ตช่วงแรก และแก้ notes/START.md ให้เชื่อมแผนที่ฉบับครบ. ไม่ได้แก้ source code ของโปรแกรมในรอบสำรวจนี้. บัญชีรายไฟล์/hash/range/บทวิเคราะห์: [[samong-coverage-files-1]] และ [[samong-coverage-files-2]].

## ตรวจผ่าน MCP จริง

- ใช้ installed samong-mcp.exe ใน ~/.cargo/bin ผ่าน JSON-RPC stdio และ SAMONG_CONFIG_DIR แยกที่ temporary registry เดิมของการทดลอง; ไม่แตะ registry จริงของผู้ใช้.
- อ่านsourceแบบแบ่งchunkและตามnext_lineถึงจบ ตรวจhashคงเดิมก่อนsave; lockfiles/SVGเป็นการวิเคราะห์โครงสร้างและmetadata ไม่ใช่dependency source audit/visual inspection.
- save_project_knowledge บันทึกnotesพร้อมsource evidence แล้วreindex. อ่าน/สรุปเองไม่พอทำให้checkpointผ่าน ต้องsaveหลักฐานปัจจุบัน.
- ปิดprocess D-full-exploration แล้วเปิดprocess E-resume-complete, initializeใหม่และsurvey: summarised156 pending0 unreadable23, stale0, missing[], next_after=null. ยืนยันสถานะอยู่ในMarkdownข้ามMCPprocessได้.
- search_notes ในprocessใหม่ค้น เส้นทางข้อมูล, autosave, source evidence และ registry เจอโน้ตโมดูล/แผนที่/ข้อไม่ทราบที่บันทึก. ผลrankingไม่ได้รับรองว่าคำกว้างจะคืนmasterเป็นอันดับแรก.
- get_links ตรวจโน้ตใหม่ทั้ง forward/backlink; แก้ข้อความตัวอย่าง TOML และ autocomplete ที่ถูกตีความเป็น wikilink โดยไม่ตั้งใจ แล้วตรวจปลายทางซ้ำ.

## ผลตรวจยืนยันสุดท้าย

เปิด MCP process ใหม่หลายครั้ง รวม process G-final-verification: surveyยังได้156summarised/0pending/23unreadable, stale0, missing[], next_after=null. ตรวจ get_links ของโน้ตใหม่53ไฟล์ครบ ไม่พบ no such note หรือ ambiguous. ค้น checkpoint พบทั้งรายงานและแผนที่รวม; ค้น autosave พบแผนที่ข้อมูลและรายการข้อไม่ทราบ; ค้นเส้นทางข้อมูลพบแผนที่ข้อมูล. หลัง error ระหว่างแก้โน้ต ใช้ MCP process แยกอ่าน/เขียนทีละโน้ตแล้ว reindexสำเร็จ; ยังไม่ยืนยัน root cause ของ Access denied.

## เหตุการณ์ที่ยังต้องติดตาม

ระหว่างแก้ถ้อยคำใน samong-memory-status ผ่าน save_note สองครั้ง file saveสำเร็จแต่ index commitคืน Windows Access denied ตอนเปิด .fieldnorm. read_noteยืนยันเนื้อหาไฟล์ใหม่อยู่แล้ว; หลังปิดprocessและเปิดใหม่ searchทำงานและcheckpointครบเหมือนเดิม. ยังไม่พิสูจน์สาเหตุของข้อผิดพลาดนี้ ไม่ถือว่าแก้บั๊กแล้ว. เก็บJSON-RPCtranscriptในtemporarysessionเพื่อสืบต่อ; ควรทดสอบfailure-recovery/concurrentreadwriteเพิ่มเติม.

## ไฟล์ที่อ่านไม่ได้ผ่าน text MCP

| path | เหตุผล |
|---|---|
| assets/icon/samong-1024.png | ไม่ใช่ UTF-8 text ตาม MCP |
| assets/icon/samong-128.png | ไม่ใช่ UTF-8 text ตาม MCP |
| assets/icon/samong-16.png | ไม่ใช่ UTF-8 text ตาม MCP |
| assets/icon/samong-24.png | ไม่ใช่ UTF-8 text ตาม MCP |
| assets/icon/samong-256.png | ไม่ใช่ UTF-8 text ตาม MCP |
| assets/icon/samong-32.png | ไม่ใช่ UTF-8 text ตาม MCP |
| assets/icon/samong-48.png | ไม่ใช่ UTF-8 text ตาม MCP |
| assets/icon/samong-512.png | ไม่ใช่ UTF-8 text ตาม MCP |
| assets/icon/samong-64.png | ไม่ใช่ UTF-8 text ตาม MCP |
| assets/icon/samong.icns | ไม่ใช่ UTF-8 text ตาม MCP |
| assets/icon/samong.ico | ไม่ใช่ UTF-8 text ตาม MCP |
| assets/words_th.txt | เกิน 1 MiB text limit |
| docs/graph-dark.png | ไม่ใช่ UTF-8 text ตาม MCP |
| docs/graph-light.png | ไม่ใช่ UTF-8 text ตาม MCP |
| pkg.txt | ไม่ใช่ UTF-8 text ตาม MCP |
| site/brand/social-preview-v2.png | ไม่ใช่ UTF-8 text ตาม MCP |
| site/brand/social-preview.png | ไม่ใช่ UTF-8 text ตาม MCP |
| site/fonts/bai-jamjuree-latin-600-normal.woff2 | ไม่ใช่ UTF-8 text ตาม MCP |
| site/fonts/bai-jamjuree-latin-700-normal.woff2 | ไม่ใช่ UTF-8 text ตาม MCP |
| site/fonts/ibm-plex-mono-latin-400-normal.woff2 | ไม่ใช่ UTF-8 text ตาม MCP |
| site/fonts/ibm-plex-sans-thai-latin-400-normal.woff2 | ไม่ใช่ UTF-8 text ตาม MCP |
| site/fonts/ibm-plex-sans-thai-latin-500-normal.woff2 | ไม่ใช่ UTF-8 text ตาม MCP |
| site/fonts/ibm-plex-sans-thai-thai-400-normal.woff2 | ไม่ใช่ UTF-8 text ตาม MCP |

## ขอบเขตและสิ่งที่ไม่อ้างว่ารู้ครบ

Vault root; UTF-8 text up to 1 MiB. Gitignore and .samongignore apply. Dependency/build directories, symlinks, .env files, private-key files and generated knowledge are excluded. scope.notes_dir controls knowledge output, not source discovery. Language labels are hints only.

ไฟล์ignored/build/dependencies/symlink/env/privatekeys/generatedknowledgeอยู่นอกinventory ไม่รวมเป็น179. Dictionaryเกินขนาดและbinaryไม่ถูกแปลงเพื่อข้ามข้อจำกัด. Coverageหมายถึงบันทึกsourceครบช่วง ไม่ได้พิสูจน์businessrulesทุกbranchหรือรันทดสอบทุกOS. รายละเอียดที่ต้องยืนยัน: [[samong-project-unknowns]].

รอบนี้ไม่รันbuild/test/clippy/fmtใหม่เพราะเปลี่ยนknowledgeกับSTARTเท่านั้น ไม่เปิดPR. ผลbuild/testsและเว็บจริงครั้งก่อนอยู่ [[samong-live-mcp-validation]]; รอบนี้ตรวจMCP/checkpoint/search/linksเพิ่ม ไม่อ้างว่าทดสอบbrowserใหม่. หน้าเว็บใช้REST/Tantivyชุดเดียวกันตาม [[samong-data-flow-map]].

## เริ่ม session ถัดไป

อ่าน [[samong-complete-project-map]] และ START แล้วเรียกsurveyใหม่. ถ้าsourceเปลี่ยนให้อ่านใหม่และอัปเดตบทวิเคราะห์ ไม่ใช้ตัวเลขในรายงานวันที่นี้แทนสถานะสด. ถ้าจะทดลองโปรเจกต์อื่น เลือกแอปที่มีเมนูค้นหาและบันทึก พร้อมschema/SQLเพื่อเทียบfield→parameter→WHERE/INSERT/UPDATEได้จริง.

- [[samong-complete-project-map]]
- [[samong-data-flow-map]]
- [[samong-project-unknowns]]
- [[samong-coverage-files-1]]
- [[samong-coverage-files-2]]
- [[samong-live-mcp-validation]]

## Source evidence

```json
{
  "version": 1,
  "sources": [
    {
      "path": "src/exploration.rs",
      "hash": "cb31ecf56dae2d419091d42e73d94067b2a516f38e8e25da8eb674e299acf851",
      "start_line": 1,
      "end_line": 656
    },
    {
      "path": "src/mcp.rs",
      "hash": "bb8aebcfdb65e7deaef653526ead4d7bcbfffee5834a5660a5cf7cb46ff35fea",
      "start_line": 1,
      "end_line": 856
    },
    {
      "path": "tests/project_exploration.rs",
      "hash": "4f3eb36a0820b98b82b8dae774c703e167181c21a7b173ca6d67224853c85742",
      "start_line": 1,
      "end_line": 445
    },
    {
      "path": "notes/START.md",
      "hash": "7e5b27cf2b1cf6016b2d5dfed889da3af417a4782e41708f064880e3c2d75e9b",
      "start_line": 1,
      "end_line": 77
    }
  ]
}
```
