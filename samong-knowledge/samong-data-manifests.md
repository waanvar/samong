# ขอบเขต build และ dependency ที่ล็อกไว้

สำรวจ source ปัจจุบันผ่าน MCP วันที่ 28 พ.ย. 2026

Cargo.toml version0.7.0 edition2021 MSRV1.88; defaultfeaturesว่าง semanticopt-in fastembed rustls/noimagemodels. includes whitelist src/build/iconico/dictionary/builtweb/legal/lockfiles; ต้องbuildwebก่อนcompile. Cargo.lock format4 มี453package entries (registry452+root1), registryทุกรายการมีchecksum; หลายversionของbase64/reqwest/tower-http/windows และแพ็กเกจอื่นอยู่ร่วมกันจึงต้องระบุversionในdependencyedges. Lockfileรวมoptional/dev/target dependencies ไม่เท่ากับทุกแพ็กเกจcompiledในbinarydefault. web lockfileformat3 มี129installedpackageentries production13ตามdevflag, directprod8รวมReact19/marked/DOMPurify/d3-force/fonts; esbuild/fseventsระบุinstallscript. ทุกresolvedentryมีintegrityตามข้อมูลในไฟล์. อ่านทุกchunkและparseโครงสร้างครบ แต่ไม่ได้อ่านsourceของdependencyหรือรันadvisory/licenseauditใหม่; checksumเป็นmetadataไม่ใช่หลักฐานว่าartifactในเครื่องถูกตรวจแล้ว. Rust depsเชื่อมโมดูล: redbgraph/registry, Tantivysearch, nlpo3Thai, Axumserver, notifywatch, blake3hash, self_updateupdater, toml_editรักษาcommentในการinstallvault.

## ไฟล์ที่อ่าน

- Cargo.toml — บรรทัด 1–133
- Cargo.lock — บรรทัด 1–4476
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
      "hash": "3c9985b5b3ca6f0f5d06d4a65e033ad552200c5f99750729533ffe04341f39c9",
      "start_line": 1,
      "end_line": 133
    },
    {
      "path": "Cargo.lock",
      "hash": "55cdf53072be32736c25e41a2854368f04fc8e4f8633e33029bbe92db274a925",
      "start_line": 1,
      "end_line": 4476
    },
    {
      "path": "web/package-lock.json",
      "hash": "5b65514b4c18bf01a4157e16e016b5261b88a8ce41bd85baca51b177522c73a0",
      "start_line": 1,
      "end_line": 1933
    }
  ]
}
```
