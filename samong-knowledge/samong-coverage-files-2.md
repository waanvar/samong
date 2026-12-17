# บัญชีไฟล์และหลักฐานส่วน 2

สำรวจ source ปัจจุบันผ่าน MCP วันที่ 28 พ.ย. 2026

บัญชีหลักฐานวันที่28พ.ย.2026 ส่วน 2 จาก2. hashเป็นBLAKE3ของsourceที่MCPอ่าน; อ่านครบช่วง1–total_lines. ชื่อโน้ตในตารางเป็นสรุปรายส่วนที่มีบทวิเคราะห์ ส่วนJSONท้ายโน้ตเป็นcheckpointที่เครื่องตรวจได้. ไม่รวมไฟล์generatedknowledgeเองเพื่อไม่ให้สำรวจวนไม่สิ้นสุด.

| source path | lines | hash | บทวิเคราะห์ |
|---|---:|---|---|
| site/fonts/LICENSE-Bai-Jamjuree.txt | 93 | 687ea362320dc17897e5f2d91f58f43614c64a57de392014c336a457f8cffb43 | [[samong-governance-licenses]] |
| site/fonts/LICENSE-IBM-Plex-Mono.txt | 93 | b4ae5c1d099ad76b8689b058d3698e46ab37f3a19a15b52a2998ea86004bdfce | [[samong-governance-licenses]] |
| site/fonts/LICENSE-IBM-Plex-Sans-Thai.txt | 93 | cb4a29e20cfc7cda3c3e5f347152d6b041d7424d45908824e3e515b4a11cbd56 | [[samong-governance-licenses]] |
| site/index.html | 1237 | 334ef05800b4d33516dc97a32aebb9f22179884ad5bac1634ccd1fc93831d3c6 | [[samong-site-brand]] |
| src/app.rs | 294 | 86291563788f07e08eda1bdc7c81c034bd0bb5dc80c8ce302bd36ce7d1e7eb1f | [[samong-module-app]] |
| src/bin/samong-app.rs | 120 | e267bec72b41626406ff11bfc6c3d2ebb9239610b1cac7168a4b9244f356c89d | [[samong-entrypoints]] |
| src/bin/samong-mcp.rs | 23 | 086615532bed5e2a9c9444d9bb5bacdb4f5b4e0dcd993fb5372bdd7980cdc95b | [[samong-entrypoints]] |
| src/bin/samong-server.rs | 91 | 81cf4249c169eafc4af79ccad3b53425a45e23132f5cb1105445295d62c575ab | [[samong-entrypoints]] |
| src/cli.rs | 1593 | 9feaaad94e26b675e5980443749d92b1c16791d17160167ece87787aac503a67 | [[samong-module-cli]] |
| src/eval.rs | 501 | 9603222928717048c689a6ae6c1be925eff087ddce7108a5784aaaa9817c4889 | [[samong-module-eval]] |
| src/exploration.rs | 492 | 7245ca687e6574c66ee142795991d13e92a4935ad3ac6787c8e37b83f3fa8bd5 | [[samong-project-discovery]] |
| src/git.rs | 65 | 918e9aac8210825c01e3a7b63927be96d5b3d18d142a21884cd1bd951c42d080 | [[samong-module-git]] |
| src/graph.rs | 576 | 85db00aea1b376db1bfe877bbbd82350caa4cf54ed931db2026c456806ec44aa | [[samong-module-graph]] |
| src/indexer.rs | 339 | 8d65791838118dc2b1579f65f17c2e8c42628819291233816dfc15eb02a54410 | [[samong-module-indexer]] |
| src/install.rs | 314 | 93834dfa54e789f8675ecd259e6cc52798bda47445b7c38e4f1cb26e8de097ed | [[samong-module-install]] |
| src/lib.rs | 32 | 1b1a5852f8d31af8c8e49fed84f27431d7dc5dd7f960a114dd173d056d848216 | [[samong-entrypoints]], [[samong-project-overview]] |
| src/main.rs | 3 | 08dc429964f10a601e38f9ec0476cfd3c2f5f7da0555210ed95cd3dd0570e56f | [[samong-entrypoints]] |
| src/mcp.rs | 779 | 3d4d0b74ff72ce29258ef9de0f9bb94d745c174bffd46c98b014b3d48b9fa4d7 | [[samong-live-mcp-validation]], [[samong-module-mcp]], [[samong-project-discovery]], [[samong-web-search-flow]] |
| src/ops.rs | 638 | 48fd1324565e48e3d596393fac5f3ce45a9067cf15d82788a45a0272f93e5d2d | [[samong-module-ops]] |
| src/provenance.rs | 181 | d5cb552752b9e07b00201e40e22c4da9bc0b44ab65a8bb26902d33b279b9b9d3 | [[samong-module-provenance]] |
| src/registry.rs | 176 | 3746a87566d02f3ab7597aa458c94f54865265b0fd927bd56827d7bbd2ebe89f | [[samong-module-registry]] |
| src/scope.rs | 1085 | b924a349592ba1c6585aba442b1634bef506046c4617de142bd69376ab02ed03 | [[samong-module-scope]] |
| src/search.rs | 827 | 8c0fbb5f41ef1bd7ec477bb2728060e93faeff24ea62d6258c84777e49657e21 | [[samong-module-search]] |
| src/semantic.rs | 523 | 1159272bf16ba34e377ff5de61f8d53f852af45e6888b2cfb8b507f34cbd9db4 | [[samong-module-semantic]] |
| src/server.rs | 1149 | 277a276f4c2b2b09ba41ffa43ad75eb754f1bf59c959f216929f2b0693a2cca0 | [[samong-live-mcp-validation]], [[samong-module-server]], [[samong-web-search-flow]] |
| src/thai.rs | 212 | 748107ec0f360f5e7656b6ea5a303bcd2014dfe94ac490f23e152a11ba55329b | [[samong-module-thai]] |
| src/update.rs | 262 | 3ac9a0319a66cc827aafcfc3060421c7afcb705c880cd6010039464b0daceb4f | [[samong-module-update]] |
| src/vault.rs | 394 | 436c9699a39fcb661af7bf650a3b7112c9c033ac1ebf16ac113341ace42d34d2 | [[samong-module-vault]] |
| src/vectors.rs | 445 | ac83217cacb8d7d6e29a671604ff622271887d080b2508666e9261404e6c2af4 | [[samong-module-vectors]] |
| src/verify.rs | 328 | 3ef0a74637074441d2b0b3451c26d86e9fc428509079b4091e684de4c22bca17 | [[samong-module-verify]] |
| src/watch.rs | 156 | 9b17522c425b2121fd1b3bec2eb166b1927f146035efc0b24e3d273302c70695 | [[samong-module-watch]] |
| tests/design_system.rs | 341 | 499c9f6ffe679464b1554c2c15bb832f2df7530bd790d72065f9b9e7d8956f5d | [[samong-tests-design]] |
| tests/eval.rs | 260 | 7f36e03e89b62c085f06344ecb09630bd1fcef168288cede7b58e10a096f9a94 | [[samong-tests-search]] |
| tests/explain.rs | 128 | 8aa66fbb7324bb698d6e974884e9130a06b193228a8b385e353d19fb05134970 | [[samong-tests-search]] |
| tests/integration.rs | 96 | 348e0c3d4739275fee234428aeaf08cc718fc3b782ac88447a9044dfc41301f7 | [[samong-tests-data]] |
| tests/mcp_registry.rs | 155 | 87d5f29d98f5675d0dc1851c102460f6b1737292c8bdc640c670ee63b99ea8a5 | [[samong-tests-design]] |
| tests/msrv.rs | 122 | 23e16dea14cb61352c35717b9c866c38d70f2ada047ebce36ceed5bbbb372c29 | [[samong-tests-design]] |
| tests/phase1.rs | 212 | 801f95495da6d0cfed019f2ed2ab0fb411906957c7c0be067368b09697edfdad | [[samong-tests-data]] |
| tests/phase10.rs | 249 | 0fbb9ee89d2d12b8103520747537fc5316ba11a56b9ef839dd9d7a11b53bc420 | [[samong-tests-data]] |
| tests/phase12.rs | 194 | 0818b347ce4389db32c14add45978904f2805c23fb81227b212a79b24d337556 | [[samong-tests-search]] |
| tests/phase13.rs | 302 | e70b22c4b777f816e67805bac558c1fc699c547b20a774c2c751b78fd875d9fc | [[samong-tests-data]] |
| tests/phase2.rs | 181 | 67a6e96475cdefd8e79814205072de84ee181a4eccbe277e74faa4a05ff92b3b | [[samong-tests-data]] |
| tests/phase24.rs | 118 | 0035278fe84a18693e54ff89f0cbe71b490cf0f3808323ad474d67ea2454133d | [[samong-tests-search]] |
| tests/phase25.rs | 94 | 6333d9810c7a914fe6caa79fa3860a4045d8b6321c9b6e5c8de0eec374a39849 | [[samong-tests-search]] |
| tests/phase27.rs | 271 | 3377325320dae807f0a4034b75b9f116f9ed6ee72e50890fcb5fb51e30f400f6 | [[samong-tests-delivery]] |
| tests/phase28.rs | 213 | 13655cda5e7293554ce6b263978d7d36b5eeae8cf59df3c11353e08c3babac04 | [[samong-tests-delivery]] |
| tests/phase29.rs | 367 | 8234aacef2a38da3d8dfa9a45643329be3d286c57e15e1e315a56947925077df | [[samong-tests-delivery]] |
| tests/phase3.rs | 121 | 2caedfe75fa60a7809a13b9ed101fd348d2f53cc7de2c73603d5c25366a8a0a7 | [[samong-tests-search]] |
| tests/phase30.rs | 199 | b4b124c07f926a5d7e35d9a520b048e1b2413aae9901a4de5d8ca96839b53552 | [[samong-tests-delivery]] |
| tests/phase4.rs | 314 | 0db20809c6982c3b4a524b3a78ea95254afc087d76f376413194dbfbad47d02f | [[samong-tests-mcp]] |
| tests/phase5.rs | 59 | ed308e5a8d12905903a4b511ed7cd7266efc73110c4fa2fbf27fe93cb8673d88 | [[samong-tests-delivery]] |
| tests/phase7.rs | 150 | f791fb87b465fd2c3a1aeec524819343035e42b3ba7396ee776058a026d678f2 | [[samong-tests-mcp]] |
| tests/project_exploration.rs | 387 | 1a59962b328d0d0da5980b5a40e8f2ef83d4700179be8ab1105a2654d92e2597 | [[samong-tests-mcp]] |
| tests/save_note_preconditions.rs | 202 | f4150bc2ba99e02bd099f0fb096884bff432ed41fdea6aa2db03227f67adc113 | [[samong-tests-mcp]] |
| vercel.json | 34 | ee89bd18a630545f9a1d1c4d11b074380298d571bce248452c57db0747845660 | [[samong-site-brand]] |
| web/index.html | 32 | 9e67615975f35598fafc5a94ee1f2d6d4bf6de6c96ea9730b94e2809c7a6fbbd | [[samong-ui-design-build]] |
| web/package-lock.json | 1933 | 5b65514b4c18bf01a4157e16e016b5261b88a8ce41bd85baca51b177522c73a0 | [[samong-data-manifests]] |
| web/package.json | 29 | 4ee937dcd5a57d736e3875a20d1282a7f40c8db801e28ed4d012862f9bbbed47 | [[samong-ui-design-build]] |
| web/src/App.tsx | 495 | 69a57807a131f10e1a8ad6d0f7a54603e8c566d2b5446adadaab80351c40fc53 | [[samong-live-mcp-validation]], [[samong-note-opening-responsive]], [[samong-ui-app]] |
| web/src/api.ts | 189 | 3d6e290b82d46f270c32581cca0e092c333c1b7d3e0c0881162797552ac5e398 | [[samong-live-mcp-validation]], [[samong-web-search-flow]] |
| web/src/components/DetailPanel.tsx | 157 | 855d21c47ce9d1ec7a3e2ff23f5651938b5d5abddc702d88c921155740617bf9 | [[samong-ui-editor]] |
| web/src/components/Editor.tsx | 204 | d1d7f528d2946c78a5d893e4bb26611b941c1daf9aab5e62e5f9153537a06d29 | [[samong-ui-editor]] |
| web/src/components/GraphCanvas.tsx | 688 | 693014201bec845f34105b28be31852dfa0385e1600981e3acd504ae276100aa | [[samong-ui-graph]] |
| web/src/components/NoteTree.tsx | 187 | 614337ede5e733475f019444152ce9a54454b91494bdbf5a44760566a8f5d04f | [[samong-ui-tree]] |
| web/src/components/SamongMark.tsx | 28 | 3d998cad5972dbc92acffee6ae2bf561caed14c3f3b1574dd0b6ac66cde1ae08 | [[samong-ui-support]] |
| web/src/components/SamongWordmark.tsx | 34 | e5508d95102eef430d06c0d4252c593b5aaf589e7b0478377f43bd007f13b7b6 | [[samong-ui-support]] |
| web/src/components/SearchPanel.tsx | 183 | fdf04dd725774b41618eff93384502b274462cd92c79644e92c9cec711805040 | [[samong-live-mcp-validation]], [[samong-web-search-flow]] |
| web/src/components/SourceBadge.tsx | 27 | d795ab7602a4340c25e288a692705675c008833b81e9cd9dbd80fed16d1e7509 | [[samong-ui-support]] |
| web/src/components/VaultHealth.tsx | 225 | aa99e70466158d24d7acb104607476764f2fd9fda443221fc9521475b9c115e5 | [[samong-ui-health]] |
| web/src/i18n.ts | 414 | ecac7e8146b1537d7898f290d52c78b565933952b347b00dae4908aa7456de7f | [[samong-ui-design-build]] |
| web/src/main.tsx | 20 | caacf3e2073d2938f4bc76bb5443c6e3825a7d81e5cb1becbeeb43044364119e | [[samong-ui-support]] |
| web/src/markdown.ts | 32 | 6f780051a12887ce6e88ffde02ea02c6e80a1123308dff2dacbd2bfaf4c0542c | [[samong-ui-support]] |
| web/src/styles.css | 1467 | 4155d4964760926c4cd973bbf7a2f96e46e24c172945d86d3816b2e70539935b | [[samong-live-mcp-validation]], [[samong-note-opening-responsive]], [[samong-ui-design-build]] |
| web/src/ws.ts | 38 | a507bb83991d6b0d1d4d9bda63bd1c32d5f387ed4338cd003ef956862293e0d9 | [[samong-ui-support]] |
| web/tsconfig.json | 20 | ae581aa6cf65763effb3060cb2c7bfddc7e1506a652ec783de7fcf4aa2f21caf | [[samong-ui-design-build]] |
| web/vite.config.ts | 13 | ce658b7a4b0d5ad8838bbdc6c404d5c72d545ae0e22d4fdf273e49c74c209ae3 | [[samong-ui-design-build]] |

## ไฟล์ที่อ่าน

- site/fonts/LICENSE-Bai-Jamjuree.txt — บรรทัด 1–93
- site/fonts/LICENSE-IBM-Plex-Mono.txt — บรรทัด 1–93
- site/fonts/LICENSE-IBM-Plex-Sans-Thai.txt — บรรทัด 1–93
- site/index.html — บรรทัด 1–1237
- src/app.rs — บรรทัด 1–294
- src/bin/samong-app.rs — บรรทัด 1–120
- src/bin/samong-mcp.rs — บรรทัด 1–23
- src/bin/samong-server.rs — บรรทัด 1–91
- src/cli.rs — บรรทัด 1–1593
- src/eval.rs — บรรทัด 1–501
- src/exploration.rs — บรรทัด 1–492
- src/git.rs — บรรทัด 1–65
- src/graph.rs — บรรทัด 1–576
- src/indexer.rs — บรรทัด 1–339
- src/install.rs — บรรทัด 1–314
- src/lib.rs — บรรทัด 1–32
- src/main.rs — บรรทัด 1–3
- src/mcp.rs — บรรทัด 1–779
- src/ops.rs — บรรทัด 1–638
- src/provenance.rs — บรรทัด 1–181
- src/registry.rs — บรรทัด 1–176
- src/scope.rs — บรรทัด 1–1085
- src/search.rs — บรรทัด 1–827
- src/semantic.rs — บรรทัด 1–523
- src/server.rs — บรรทัด 1–1149
- src/thai.rs — บรรทัด 1–212
- src/update.rs — บรรทัด 1–262
- src/vault.rs — บรรทัด 1–394
- src/vectors.rs — บรรทัด 1–445
- src/verify.rs — บรรทัด 1–328
- src/watch.rs — บรรทัด 1–156
- tests/design_system.rs — บรรทัด 1–341
- tests/eval.rs — บรรทัด 1–260
- tests/explain.rs — บรรทัด 1–128
- tests/integration.rs — บรรทัด 1–96
- tests/mcp_registry.rs — บรรทัด 1–155
- tests/msrv.rs — บรรทัด 1–122
- tests/phase1.rs — บรรทัด 1–212
- tests/phase10.rs — บรรทัด 1–249
- tests/phase12.rs — บรรทัด 1–194
- tests/phase13.rs — บรรทัด 1–302
- tests/phase2.rs — บรรทัด 1–181
- tests/phase24.rs — บรรทัด 1–118
- tests/phase25.rs — บรรทัด 1–94
- tests/phase27.rs — บรรทัด 1–271
- tests/phase28.rs — บรรทัด 1–213
- tests/phase29.rs — บรรทัด 1–367
- tests/phase3.rs — บรรทัด 1–121
- tests/phase30.rs — บรรทัด 1–199
- tests/phase4.rs — บรรทัด 1–314
- tests/phase5.rs — บรรทัด 1–59
- tests/phase7.rs — บรรทัด 1–150
- tests/project_exploration.rs — บรรทัด 1–387
- tests/save_note_preconditions.rs — บรรทัด 1–202
- vercel.json — บรรทัด 1–34
- web/index.html — บรรทัด 1–32
- web/package-lock.json — บรรทัด 1–1933
- web/package.json — บรรทัด 1–29
- web/src/App.tsx — บรรทัด 1–495
- web/src/api.ts — บรรทัด 1–189
- web/src/components/DetailPanel.tsx — บรรทัด 1–157
- web/src/components/Editor.tsx — บรรทัด 1–204
- web/src/components/GraphCanvas.tsx — บรรทัด 1–688
- web/src/components/NoteTree.tsx — บรรทัด 1–187
- web/src/components/SamongMark.tsx — บรรทัด 1–28
- web/src/components/SamongWordmark.tsx — บรรทัด 1–34
- web/src/components/SearchPanel.tsx — บรรทัด 1–183
- web/src/components/SourceBadge.tsx — บรรทัด 1–27
- web/src/components/VaultHealth.tsx — บรรทัด 1–225
- web/src/i18n.ts — บรรทัด 1–414
- web/src/main.tsx — บรรทัด 1–20
- web/src/markdown.ts — บรรทัด 1–32
- web/src/styles.css — บรรทัด 1–1467
- web/src/ws.ts — บรรทัด 1–38
- web/tsconfig.json — บรรทัด 1–20
- web/vite.config.ts — บรรทัด 1–13

## ความเชื่อมโยง

- [[samong-coverage-report]]
- [[samong-complete-project-map]]

## ส่วนที่ยังไม่ทราบและข้อจำกัด

เป็นการวิเคราะห์ source แบบ static; ไม่ได้ยืนยันทุก branch ขณะรัน และไม่ถือว่าการสรุปครบไฟล์พิสูจน์พฤติกรรมครบทุก environment
## Source evidence

```json
{
  "version": 1,
  "sources": [
    {
      "path": "site/fonts/LICENSE-Bai-Jamjuree.txt",
      "hash": "687ea362320dc17897e5f2d91f58f43614c64a57de392014c336a457f8cffb43",
      "start_line": 1,
      "end_line": 93
    },
    {
      "path": "site/fonts/LICENSE-IBM-Plex-Mono.txt",
      "hash": "b4ae5c1d099ad76b8689b058d3698e46ab37f3a19a15b52a2998ea86004bdfce",
      "start_line": 1,
      "end_line": 93
    },
    {
      "path": "site/fonts/LICENSE-IBM-Plex-Sans-Thai.txt",
      "hash": "cb4a29e20cfc7cda3c3e5f347152d6b041d7424d45908824e3e515b4a11cbd56",
      "start_line": 1,
      "end_line": 93
    },
    {
      "path": "site/index.html",
      "hash": "334ef05800b4d33516dc97a32aebb9f22179884ad5bac1634ccd1fc93831d3c6",
      "start_line": 1,
      "end_line": 1237
    },
    {
      "path": "src/app.rs",
      "hash": "86291563788f07e08eda1bdc7c81c034bd0bb5dc80c8ce302bd36ce7d1e7eb1f",
      "start_line": 1,
      "end_line": 294
    },
    {
      "path": "src/bin/samong-app.rs",
      "hash": "e267bec72b41626406ff11bfc6c3d2ebb9239610b1cac7168a4b9244f356c89d",
      "start_line": 1,
      "end_line": 120
    },
    {
      "path": "src/bin/samong-mcp.rs",
      "hash": "086615532bed5e2a9c9444d9bb5bacdb4f5b4e0dcd993fb5372bdd7980cdc95b",
      "start_line": 1,
      "end_line": 23
    },
    {
      "path": "src/bin/samong-server.rs",
      "hash": "81cf4249c169eafc4af79ccad3b53425a45e23132f5cb1105445295d62c575ab",
      "start_line": 1,
      "end_line": 91
    },
    {
      "path": "src/cli.rs",
      "hash": "9feaaad94e26b675e5980443749d92b1c16791d17160167ece87787aac503a67",
      "start_line": 1,
      "end_line": 1593
    },
    {
      "path": "src/eval.rs",
      "hash": "9603222928717048c689a6ae6c1be925eff087ddce7108a5784aaaa9817c4889",
      "start_line": 1,
      "end_line": 501
    },
    {
      "path": "src/exploration.rs",
      "hash": "7245ca687e6574c66ee142795991d13e92a4935ad3ac6787c8e37b83f3fa8bd5",
      "start_line": 1,
      "end_line": 492
    },
    {
      "path": "src/git.rs",
      "hash": "918e9aac8210825c01e3a7b63927be96d5b3d18d142a21884cd1bd951c42d080",
      "start_line": 1,
      "end_line": 65
    },
    {
      "path": "src/graph.rs",
      "hash": "85db00aea1b376db1bfe877bbbd82350caa4cf54ed931db2026c456806ec44aa",
      "start_line": 1,
      "end_line": 576
    },
    {
      "path": "src/indexer.rs",
      "hash": "8d65791838118dc2b1579f65f17c2e8c42628819291233816dfc15eb02a54410",
      "start_line": 1,
      "end_line": 339
    },
    {
      "path": "src/install.rs",
      "hash": "93834dfa54e789f8675ecd259e6cc52798bda47445b7c38e4f1cb26e8de097ed",
      "start_line": 1,
      "end_line": 314
    },
    {
      "path": "src/lib.rs",
      "hash": "1b1a5852f8d31af8c8e49fed84f27431d7dc5dd7f960a114dd173d056d848216",
      "start_line": 1,
      "end_line": 32
    },
    {
      "path": "src/main.rs",
      "hash": "08dc429964f10a601e38f9ec0476cfd3c2f5f7da0555210ed95cd3dd0570e56f",
      "start_line": 1,
      "end_line": 3
    },
    {
      "path": "src/mcp.rs",
      "hash": "3d4d0b74ff72ce29258ef9de0f9bb94d745c174bffd46c98b014b3d48b9fa4d7",
      "start_line": 1,
      "end_line": 779
    },
    {
      "path": "src/ops.rs",
      "hash": "48fd1324565e48e3d596393fac5f3ce45a9067cf15d82788a45a0272f93e5d2d",
      "start_line": 1,
      "end_line": 638
    },
    {
      "path": "src/provenance.rs",
      "hash": "d5cb552752b9e07b00201e40e22c4da9bc0b44ab65a8bb26902d33b279b9b9d3",
      "start_line": 1,
      "end_line": 181
    },
    {
      "path": "src/registry.rs",
      "hash": "3746a87566d02f3ab7597aa458c94f54865265b0fd927bd56827d7bbd2ebe89f",
      "start_line": 1,
      "end_line": 176
    },
    {
      "path": "src/scope.rs",
      "hash": "b924a349592ba1c6585aba442b1634bef506046c4617de142bd69376ab02ed03",
      "start_line": 1,
      "end_line": 1085
    },
    {
      "path": "src/search.rs",
      "hash": "8c0fbb5f41ef1bd7ec477bb2728060e93faeff24ea62d6258c84777e49657e21",
      "start_line": 1,
      "end_line": 827
    },
    {
      "path": "src/semantic.rs",
      "hash": "1159272bf16ba34e377ff5de61f8d53f852af45e6888b2cfb8b507f34cbd9db4",
      "start_line": 1,
      "end_line": 523
    },
    {
      "path": "src/server.rs",
      "hash": "277a276f4c2b2b09ba41ffa43ad75eb754f1bf59c959f216929f2b0693a2cca0",
      "start_line": 1,
      "end_line": 1149
    },
    {
      "path": "src/thai.rs",
      "hash": "748107ec0f360f5e7656b6ea5a303bcd2014dfe94ac490f23e152a11ba55329b",
      "start_line": 1,
      "end_line": 212
    },
    {
      "path": "src/update.rs",
      "hash": "3ac9a0319a66cc827aafcfc3060421c7afcb705c880cd6010039464b0daceb4f",
      "start_line": 1,
      "end_line": 262
    },
    {
      "path": "src/vault.rs",
      "hash": "436c9699a39fcb661af7bf650a3b7112c9c033ac1ebf16ac113341ace42d34d2",
      "start_line": 1,
      "end_line": 394
    },
    {
      "path": "src/vectors.rs",
      "hash": "ac83217cacb8d7d6e29a671604ff622271887d080b2508666e9261404e6c2af4",
      "start_line": 1,
      "end_line": 445
    },
    {
      "path": "src/verify.rs",
      "hash": "3ef0a74637074441d2b0b3451c26d86e9fc428509079b4091e684de4c22bca17",
      "start_line": 1,
      "end_line": 328
    },
    {
      "path": "src/watch.rs",
      "hash": "9b17522c425b2121fd1b3bec2eb166b1927f146035efc0b24e3d273302c70695",
      "start_line": 1,
      "end_line": 156
    },
    {
      "path": "tests/design_system.rs",
      "hash": "499c9f6ffe679464b1554c2c15bb832f2df7530bd790d72065f9b9e7d8956f5d",
      "start_line": 1,
      "end_line": 341
    },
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
      "path": "tests/integration.rs",
      "hash": "348e0c3d4739275fee234428aeaf08cc718fc3b782ac88447a9044dfc41301f7",
      "start_line": 1,
      "end_line": 96
    },
    {
      "path": "tests/mcp_registry.rs",
      "hash": "87d5f29d98f5675d0dc1851c102460f6b1737292c8bdc640c670ee63b99ea8a5",
      "start_line": 1,
      "end_line": 155
    },
    {
      "path": "tests/msrv.rs",
      "hash": "23e16dea14cb61352c35717b9c866c38d70f2ada047ebce36ceed5bbbb372c29",
      "start_line": 1,
      "end_line": 122
    },
    {
      "path": "tests/phase1.rs",
      "hash": "801f95495da6d0cfed019f2ed2ab0fb411906957c7c0be067368b09697edfdad",
      "start_line": 1,
      "end_line": 212
    },
    {
      "path": "tests/phase10.rs",
      "hash": "0fbb9ee89d2d12b8103520747537fc5316ba11a56b9ef839dd9d7a11b53bc420",
      "start_line": 1,
      "end_line": 249
    },
    {
      "path": "tests/phase12.rs",
      "hash": "0818b347ce4389db32c14add45978904f2805c23fb81227b212a79b24d337556",
      "start_line": 1,
      "end_line": 194
    },
    {
      "path": "tests/phase13.rs",
      "hash": "e70b22c4b777f816e67805bac558c1fc699c547b20a774c2c751b78fd875d9fc",
      "start_line": 1,
      "end_line": 302
    },
    {
      "path": "tests/phase2.rs",
      "hash": "67a6e96475cdefd8e79814205072de84ee181a4eccbe277e74faa4a05ff92b3b",
      "start_line": 1,
      "end_line": 181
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
    },
    {
      "path": "tests/phase27.rs",
      "hash": "3377325320dae807f0a4034b75b9f116f9ed6ee72e50890fcb5fb51e30f400f6",
      "start_line": 1,
      "end_line": 271
    },
    {
      "path": "tests/phase28.rs",
      "hash": "13655cda5e7293554ce6b263978d7d36b5eeae8cf59df3c11353e08c3babac04",
      "start_line": 1,
      "end_line": 213
    },
    {
      "path": "tests/phase29.rs",
      "hash": "8234aacef2a38da3d8dfa9a45643329be3d286c57e15e1e315a56947925077df",
      "start_line": 1,
      "end_line": 367
    },
    {
      "path": "tests/phase3.rs",
      "hash": "2caedfe75fa60a7809a13b9ed101fd348d2f53cc7de2c73603d5c25366a8a0a7",
      "start_line": 1,
      "end_line": 121
    },
    {
      "path": "tests/phase30.rs",
      "hash": "b4b124c07f926a5d7e35d9a520b048e1b2413aae9901a4de5d8ca96839b53552",
      "start_line": 1,
      "end_line": 199
    },
    {
      "path": "tests/phase4.rs",
      "hash": "0db20809c6982c3b4a524b3a78ea95254afc087d76f376413194dbfbad47d02f",
      "start_line": 1,
      "end_line": 314
    },
    {
      "path": "tests/phase5.rs",
      "hash": "ed308e5a8d12905903a4b511ed7cd7266efc73110c4fa2fbf27fe93cb8673d88",
      "start_line": 1,
      "end_line": 59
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
    },
    {
      "path": "vercel.json",
      "hash": "ee89bd18a630545f9a1d1c4d11b074380298d571bce248452c57db0747845660",
      "start_line": 1,
      "end_line": 34
    },
    {
      "path": "web/index.html",
      "hash": "9e67615975f35598fafc5a94ee1f2d6d4bf6de6c96ea9730b94e2809c7a6fbbd",
      "start_line": 1,
      "end_line": 32
    },
    {
      "path": "web/package-lock.json",
      "hash": "5b65514b4c18bf01a4157e16e016b5261b88a8ce41bd85baca51b177522c73a0",
      "start_line": 1,
      "end_line": 1933
    },
    {
      "path": "web/package.json",
      "hash": "4ee937dcd5a57d736e3875a20d1282a7f40c8db801e28ed4d012862f9bbbed47",
      "start_line": 1,
      "end_line": 29
    },
    {
      "path": "web/src/App.tsx",
      "hash": "69a57807a131f10e1a8ad6d0f7a54603e8c566d2b5446adadaab80351c40fc53",
      "start_line": 1,
      "end_line": 495
    },
    {
      "path": "web/src/api.ts",
      "hash": "3d6e290b82d46f270c32581cca0e092c333c1b7d3e0c0881162797552ac5e398",
      "start_line": 1,
      "end_line": 189
    },
    {
      "path": "web/src/components/DetailPanel.tsx",
      "hash": "855d21c47ce9d1ec7a3e2ff23f5651938b5d5abddc702d88c921155740617bf9",
      "start_line": 1,
      "end_line": 157
    },
    {
      "path": "web/src/components/Editor.tsx",
      "hash": "d1d7f528d2946c78a5d893e4bb26611b941c1daf9aab5e62e5f9153537a06d29",
      "start_line": 1,
      "end_line": 204
    },
    {
      "path": "web/src/components/GraphCanvas.tsx",
      "hash": "693014201bec845f34105b28be31852dfa0385e1600981e3acd504ae276100aa",
      "start_line": 1,
      "end_line": 688
    },
    {
      "path": "web/src/components/NoteTree.tsx",
      "hash": "614337ede5e733475f019444152ce9a54454b91494bdbf5a44760566a8f5d04f",
      "start_line": 1,
      "end_line": 187
    },
    {
      "path": "web/src/components/SamongMark.tsx",
      "hash": "3d998cad5972dbc92acffee6ae2bf561caed14c3f3b1574dd0b6ac66cde1ae08",
      "start_line": 1,
      "end_line": 28
    },
    {
      "path": "web/src/components/SamongWordmark.tsx",
      "hash": "e5508d95102eef430d06c0d4252c593b5aaf589e7b0478377f43bd007f13b7b6",
      "start_line": 1,
      "end_line": 34
    },
    {
      "path": "web/src/components/SearchPanel.tsx",
      "hash": "fdf04dd725774b41618eff93384502b274462cd92c79644e92c9cec711805040",
      "start_line": 1,
      "end_line": 183
    },
    {
      "path": "web/src/components/SourceBadge.tsx",
      "hash": "d795ab7602a4340c25e288a692705675c008833b81e9cd9dbd80fed16d1e7509",
      "start_line": 1,
      "end_line": 27
    },
    {
      "path": "web/src/components/VaultHealth.tsx",
      "hash": "aa99e70466158d24d7acb104607476764f2fd9fda443221fc9521475b9c115e5",
      "start_line": 1,
      "end_line": 225
    },
    {
      "path": "web/src/i18n.ts",
      "hash": "ecac7e8146b1537d7898f290d52c78b565933952b347b00dae4908aa7456de7f",
      "start_line": 1,
      "end_line": 414
    },
    {
      "path": "web/src/main.tsx",
      "hash": "caacf3e2073d2938f4bc76bb5443c6e3825a7d81e5cb1becbeeb43044364119e",
      "start_line": 1,
      "end_line": 20
    },
    {
      "path": "web/src/markdown.ts",
      "hash": "6f780051a12887ce6e88ffde02ea02c6e80a1123308dff2dacbd2bfaf4c0542c",
      "start_line": 1,
      "end_line": 32
    },
    {
      "path": "web/src/styles.css",
      "hash": "4155d4964760926c4cd973bbf7a2f96e46e24c172945d86d3816b2e70539935b",
      "start_line": 1,
      "end_line": 1467
    },
    {
      "path": "web/src/ws.ts",
      "hash": "a507bb83991d6b0d1d4d9bda63bd1c32d5f387ed4338cd003ef956862293e0d9",
      "start_line": 1,
      "end_line": 38
    },
    {
      "path": "web/tsconfig.json",
      "hash": "ae581aa6cf65763effb3060cb2c7bfddc7e1506a652ec783de7fcf4aa2f21caf",
      "start_line": 1,
      "end_line": 20
    },
    {
      "path": "web/vite.config.ts",
      "hash": "ce658b7a4b0d5ad8838bbdc6c404d5c72d545ae0e22d4fdf273e49c74c209ae3",
      "start_line": 1,
      "end_line": 13
    }
  ]
}
```
