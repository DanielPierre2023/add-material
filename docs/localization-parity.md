# Localization parity

> **Last reviewed:** 2026-11-02 · **Last updated:** 2026-12-06 · **Change:** minor (Romanian) · **Target:** the professional node-based material workflow

Every interface string goes through `crate::i18n::tr` (or is marked with `n_` where it is stored),
so catalogs can be added without touching callers. English, Arabic and Romanian ship.

| Language | Code | Status | Notes |
|---|---|---|---|
| English | `en` | Complete | Source language |
| Arabic | `ar` | Complete | Full UI translation table (`crates/ui-egui/src/i18n/ar.rs`), system font fallbacks (Segoe UI / SF Arabic / Noto Sans Arabic), live language picker in Preferences |
| Romanian | `ro` | Complete | ADD Material's addition: full UI translation table (`crates/ui-egui/src/i18n/ro.rs`) in formal address, written with AI assistance and not yet reviewed by a native speaker; the default interface fonts cover its letters. Node names stay English, as in Arabic |
| French, German, Spanish, Portuguese (Brazil), Italian | `fr`, `de`, `es`, `pt-br`, `it` | Not started | Planned with the shared craft-i18n catalogs |
| Japanese, Chinese (Simplified), Korean | `ja`, `zh-hans`, `ko` | Not started | Needs the craft-fonts CJK faces (`CRAFT_FONTS_DIR`), as in ADD Texture |

## Revision history

| Date | Change | Summary |
|---|---|---|
| 2026-12-06 | minor | ADD Material: add the Romanian (`ro`) UI translation |
| 2026-11-03 | minor | Add complete Arabic (`ar`) UI localization and font fallbacks |
| 2026-11-02 | major | First version |
