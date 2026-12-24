# ภาพรวมโครงการ Samong — project overview architecture

## 19 ธ.ค. 2026 · [[samong-p4-verification]]

ใช้ Tantivy 0.27 และคง Rust 1.88

## บันทึกก่อน P4

## 18 ธ.ค. 2026 · [[samong-p3-verification]]

เพิ่มโมดูล guidance

## บันทึกก่อน P3

## ตรวจโค้ดวันที่ 17 ธ.ค. 2026

- library เปิด exploration ให้เรียกได้โดยตรงและให้โมดูลภายในใช้ storage เพื่อเลือก layout
- tempfile ย้ายจาก dev-dependencies เป็น dependency ปกติเพื่อพักไฟล์บน volume เดียวกับ vault

## บันทึกเดิมวันที่ 28 พ.ย. 2026

บันทึกนี้เป็นผลสำรวจหรือทดสอบช่วงแรก. สถานะครบโครงการล่าสุดวันที่28พ.ย.2026อยู่ [[samong-complete-project-map]] และ [[samong-coverage-report]]; เก็บเนื้อหาและหลักฐานเดิมด้านล่างไว้เป็นประวัติ.

## วัตถุประสงค์

Samong เป็น local-first knowledge base ของ Markdown รองรับการค้นภาษาไทยและการเชื่อมโน้ตแบบ Obsidian ข้อสรุปนี้อิงคำอธิบาย package ใน Cargo.toml และโมดูลใน src/lib.rs ไม่ใช่ผลสำรวจพฤติกรรมทั้งระบบ

## ภาษาและส่วนประกอบ

แกนโปรแกรมเป็น Rust edition 2021; Cargo.toml ประกาศ rust-version 1.88 ไลบรารีรวม app, cli, mcp, server, exploration, vault, scope, registry, indexer, graph, search, thai, ops, provenance, watch, git, install, update, verify และ eval ชื่อโมดูลบอกขอบเขตคร่าว ๆ แต่รายละเอียดต้องตาม implementation

Dependencies ระบุ Axum/Tokio สำหรับ server, redb, Tantivy, nlpo3 และ rust-embed; package include web/dist เพื่อฝัง UI ส่วน TypeScript ของเว็บต้องตาม source แยก ดู [[samong-web-search-flow]]

## ข้อจำกัดและการสร้าง

semantic เป็น optional feature และ default features ว่าง โมดูล semantic กับ vectors compile เฉพาะเมื่อเปิด feature นี้ ไม่ควรสมมติว่า binary ที่ติดตั้งค้นตามความหมายได้

รายการ include ใน Cargo.toml เป็น whitelist ของ published crate จึงต้องเก็บไฟล์ที่ compile ใช้จริง รวม dictionary, build.rs, Windows icon และ web/dist

## แผนการอ่านต่อ

รายละเอียดวงจรสำรวจอยู่ใน [[samong-project-discovery]] ยังไม่ได้อ่านทุกโมดูล ทุกเมนู หรือ schema ภายในของดัชนี จึงยังไม่สรุปตารางและ transaction ทั้งระบบ

## Source evidence

```json
{
  "version": 1,
  "sources": [
    {
      "path": "src/lib.rs",
      "hash": "a7a5c7572e45ad0694912cf440cc41c1a0d9b426d60c30412ed71278c6c78e16",
      "start_line": 1,
      "end_line": 34
    },
    {
      "path": "Cargo.toml",
      "hash": "45b292ed2aac70732bd83595f23fbc426715872d36f61ea90ed1961c0a9b5fce",
      "start_line": 1,
      "end_line": 134
    }
  ]
}
```
