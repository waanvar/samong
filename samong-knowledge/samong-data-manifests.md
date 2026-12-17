# ขอบเขต build และ dependency ที่ล็อกไว้

## ตรวจโค้ดวันที่ 17 ธ.ค. 2026

- tempfile ย้ายจาก dev-dependencies เป็น dependency ปกติเพื่อพักไฟล์บน volume เดียวกับ vault
- Cargo.lock มี 448 รายการ ปรับ self_update เป็น 1.3.4 และ serde_json เป็น 1.0.157 พร้อมอัปเดต dependency ที่เกี่ยวข้อง ตรวจด้วย cargo audit แล้วไม่พบรายการใน vulnerabilities แต่ยังมีคำเตือนว่า paste หยุดบำรุงรักษาและ lru มีปัญหา panic safety ไม่ได้เพิ่มข้อยกเว้นใน .cargo/audit.toml
- ล็อก DOMPurify 3.5.1 สำหรับเว็บที่ฝังในไบนารี ตรวจ npm audit --omit=dev แล้วไม่พบรายการใน dependency ที่ใช้จริง

## บันทึกเดิมวันที่ 28 พ.ย. 2026

Cargo.toml version0.7.0 edition2021 MSRV1.88; defaultfeaturesว่าง semanticopt-in fastembed rustls/noimagemodels. includes whitelist src/build/iconico/dictionary/builtweb/legal/lockfiles; ต้องbuildwebก่อนcompile. Cargo.lock format4 มี453package entries (registry452+root1), registryทุกรายการมีchecksum; หลายversionของbase64/reqwest/tower-http/windows และแพ็กเกจอื่นอยู่ร่วมกันจึงต้องระบุversionในdependencyedges. Lockfileรวมoptional/dev/target dependencies ไม่เท่ากับทุกแพ็กเกจcompiledในbinarydefault. web lockfileformat3 มี129installedpackageentries production13ตามdevflag, directprod8รวมReact19/marked/DOMPurify/d3-force/fonts; esbuild/fseventsระบุinstallscript. ทุกresolvedentryมีintegrityตามข้อมูลในไฟล์. อ่านทุกchunkและparseโครงสร้างครบ แต่ไม่ได้อ่านsourceของdependencyหรือรันadvisory/licenseauditใหม่; checksumเป็นmetadataไม่ใช่หลักฐานว่าartifactในเครื่องถูกตรวจแล้ว. Rust depsเชื่อมโมดูล: redbgraph/registry, Tantivysearch, nlpo3Thai, Axumserver, notifywatch, blake3hash, self_updateupdater, toml_editรักษาcommentในการinstallvault.

## ไฟล์ที่อ่าน

- Cargo.toml — บรรทัด 1–133
- Cargo.lock — บรรทัด 1–4428
- web/package-lock.json — บรรทัด 1–1933

## ความเชื่อมโยง

- [[samong-module-search]]
- [[samong-module-graph]]
- [[samong-module-semantic]]
- [[samong-delivery-ci]]
- [[samong-governance-licenses]]

## ส่วนที่ยังไม่ทราบและข้อจำกัด

เป็นการวิเคราะห์ source แบบ static; ไม่ได้ยืนยันทุก branch ขณะรัน และไม่ถือว่าการสรุปครบไฟล์พิสูจน์พฤติกรรมครบทุก environment

## Source evidence

```json
{
  "version": 1,
  "sources": [
    {
      "path": "Cargo.toml",
      "hash": "b468696c09f679280d6099d8de52978531a0815ee0a24d4f46c7785f22c8f77a",
      "start_line": 1,
      "end_line": 133
    },
    {
      "path": "Cargo.lock",
      "hash": "47c87e40605917a6cd6ca53ffc43fcfa660510c4649791dec22f534764cbdb25",
      "start_line": 1,
      "end_line": 4428
    },
    {
      "path": "web/package-lock.json",
      "hash": "13e91a1b1ebb7ece07ab86649b8a43b2a26dfd877bce9843b76b4a22ab03bb4c",
      "start_line": 1,
      "end_line": 1933
    }
  ]
}
```
