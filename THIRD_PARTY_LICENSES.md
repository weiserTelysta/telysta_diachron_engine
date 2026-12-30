# Third-Party Licenses & Asset Audit Ledger

> **Repository Code License**: `GPL-3.0-or-later` (see [`LICENSE`](./LICENSE)).
> **Hard Gate**: No third-party dataset, font, audio bank, icon asset, or ML weight may be committed or bundled in a release until its exact upstream version, source URI, license, attribution requirement, and GPL-3.0 compatibility/isolation boundary are recorded below.

---

## 1. Brand Assets (`TELYSTA / CAMELLIA · IDENTITY III.10`)

| Asset | Source Repository | Version / Commit | License / Rights | Status | Notes |
|---|---|---|---|---|---|
| `Emblem.svg`, `Compact-Reverse.svg`, `favicon.svg`, `Telysta-Camellia-64.png`, `telysta-camellia-avatar.png`, `telysta-wordmark.woff2`, `favicon.ico` | `https://github.com/weiserTelysta/TelystaBlog` (`public/brand/`) | `daa5f73` | First-party project brand assets (owned by Telysta author; trademark/brand usage notice applies separately from GPL-3.0 code) | Pinned (`F02`) | Imported into `apps/desktop/public/brand/` and `apps/desktop/src-tauri/icons/` |
| `camellia.css` palette reference | `https://github.com/weiserTelysta/TelystaBlog` | `daa5f73` | First-party | Pinned (`F02`) | Palette tokens `#700724`, `#BC1036`, `#F3B6AA`, `#FCF2E2`, `#FCF7EF` |
| `Portrait.svg` (transparent vector) | `https://github.com/weiserTelysta/weiser-brand-kit` (`telysta/svg/`) | `338f882` | First-party | Pinned (`Wave 2B`) | Transparent Camellia III.10 welcome portrait |

---

## 2. Bundled Fonts (Pending M0/M1a-1 Pin)

| Font Family | Purpose | Upstream Source | License | Status | Notes |
|---|---|---|---|---|---|
| Charis SIL / Gentium Plus | Full IPA & combining diacritics rendering | SIL International | SIL OFL 1.1 | Planned (`F07`) | Include `OFL.txt` in distribution bundle |
| JetBrains Mono | DSL editor & tabular alignment | JetBrains | SIL OFL 1.1 | Planned (`F07`) | Include `OFL.txt` in distribution bundle |

---

## 3. Linguistic Reference Datasets (Isolated Data Assets — Never Conflated With Code License)

| Dataset | Purpose | Upstream Source | Version & SHA-256 | License | Status | Isolation Note |
|---|---|---|---|---|---|---|
| CLTS (Cross-Linguistic Transcription Systems) | Transcription & BIPA feature reference (`telysta-data`) | `https://clts.clld.org/` | _TBD on B01 pin_ | CC-BY-4.0 | Planned (`B01`) | Data asset with attribution; upgrading never mutates user custom phonemes |
| Swadesh / Basic Concept Starter List | Optional bilingual elicitation drawer (`B01B`) | Concepticon / Public Domain core | _TBD on B01B pin_ | CC-BY-4.0 / Public Domain | Planned (`B01B`) | Verify exact list provenance before bundling |
| PHOIBLE / Grambank / CLICS | Non-blocking scientific guardrails | CLLD / PHOIBLE | _M3 deferred_ | CC-BY-SA-3.0 / CC-BY-4.0 | Deferred (`M3`) | Must audit CC-BY-SA-3.0 data separation from GPL-3.0 code prior to M3 |

---

## 4. Optional Future Speech Assets (Deferred to M2+)

| Component | Upstream Source | License | Status | Hard Audit Requirement |
|---|---|---|---|---|
| VoxFigura (`IPA2Tract-Lite` / `Tract2Vox-Lite` / `Vox2Tract-Lite`) & 261 IPA recordings | `https://github.com/Nephelium/VoxFigura` | Code: GPL-3.0-or-later; **Weights & recordings: MUST audit `THIRD_PARTY.json`** | Deferred (`M2+`) | **BLOCKER**: If any pretrained weight or audio recording carries `CC-BY-NC` or research-only terms, it MUST NOT be committed or bundled in GPL-3.0 releases. |
| VocalTractLab (VTL 2.4) | `https://www.vocaltractlab.de/` | GPL-3.0 | Deferred (`M2+`) | Requires macOS ARM64 / Win / Linux build PoC behind Cargo feature flag `vtl-cpp`. |
