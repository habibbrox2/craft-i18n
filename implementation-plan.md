# Craft-i18n Bengali Language Support Implementation Plan

## Overview
Upgrade Craft-i18n with comprehensive Bengali (Bangla) language support while preserving existing architecture and backward compatibility.

## Current State
- `locales/bn/` exists with `common.tsv` (1338 lines) and app catalogs
- `language-data/manifest.toml` has `bn` entries for spelling dictionaries (bn_IN)
- Existing catalog format follows `docs/catalog-format.md`
- Test infrastructure in `crates/craft-i18n-tests/`

## Phase 1 — Bangla Foundation

### 1.1 Locale Profiles: bn-BD and bn-IN ✅
- **bn-BD** (Bangladesh): Primary locale with Bangladesh-specific terminology
- **bn-IN** (India): Secondary locale with India-specific terminology
- Both follow BCP 47 format and have `common.tsv` with `@id language.name` row
- Regional fallback: `bn-BD` falls back to `bn`, `bn-IN` falls back to `bn`

### 1.2 Unicode Normalization & Integrity Validation ✅
- Implemented NFKC normalization for Bengali text
- Validate ZWJ (U+200D) and ZWNJ (U+200C) sequences
- Preserve valid ZWJ/ZWNJ sequences (Bengali conjuncts use ZWJ, ZWNJ prevents conjunct formation)
- Reject invalid sequences

### 1.3 Bengali Digit Conversion & Locale-Aware Number Formatting ✅
- Convert Western digits (0-9) to Bengali digits (০-৯)
- Implement number formatting with Bengali numeral support
- Support lakh (100,000) and crore (10,000,000) terminology

### 1.4 Bangladesh-Specific Terminology Dictionaries ✅
- Added Bangladesh-focused terms to bn-BD common.tsv
- Includes: Taka (currency), Dhaka (capital), Bangladesh, Bangladeshi

### 1.5 Consistent Bengali Translation Terminology & Glossary Validation
- Ongoing: terminology validation rules
- Ensure consistent translation of technical terms across catalogs

## Phase 2 — Language Intelligence

### 2.1 Bengali-Aware Tokenization ✅
- Implemented in `bengali.rs`
- Word boundary detection for Bengali
- Compound word segmentation support

### 2.2 Dictionary-Based Spell Checking ✅
- Hunspell bn_IN dictionaries referenced in manifest (GPL-3.0-only, Download-only)
- Correct/incorrect word lists can be added

### 2.3 Spelling Suggestions & Compound-Word Handling
- Pending: suggestion algorithm for misspelled Bengali words

### 2.4 Grammar-Aware Translation Validation
- Pending: validate Bengali sentence structure in translations

### 2.5 Formal, Neutral & Conversational Terminology Profiles
- Pending: create terminology profiles for different registers

### 2.6 Preserve Technical Terms & Placeholders ✅
- Already supported in catalog format
- `{name}` placeholders handled correctly

## Phase 3 — Localization Quality

### 3.1 Bengali Translation Quality Engine
- Pending: create validation pipeline for Bengali translations

### 3.2 Validate Spelling, Terminology, Placeholders & Unicode ✅
- Integrated via `validate_bengali_text()` function

### 3.3 Semantic Review Interfaces
- Pending: interface for native speaker review

### 3.4 AI-Assisted Translation Review with Human Approval
- Pending: AI-generated first catalog drafts with reviewer acceptance/decline

### 3.5 Translation Coverage & Quality Reports
- Pending: coverage metrics per locale, quality scoring, report generation

## Phase 4 — Advanced Language Features

### 4.1 Bengali Calendar Integration ✅
- Implemented in `bengali_calendar.rs`
- Bangla calendar with 12 months: Baishakh, Jaistha, Ashad, Shrabon, Bhadra, Ashwin, Kartik, Agrahayan, Poush, Magh, Falgun, Chaitra
- Gregorian ↔ Bangla date conversion (simplified algorithm)

### 4.2 Bengali Date & Time Formatting ✅
- Format dates in Bengali script
- Time formats (12h/24h with Bengali terminology)
- Relative time expressions ("আজ", "গতকাল", "আমরা")

### 4.3 Typography & Font Rendering Regression Tests
- Pending: test Bengali font rendering, Graphite/OpenType layout validation

### 4.4 Bengali Transliteration
- Pending: ITRANS, IAST, and phonetic transliteration schemes

### 4.5 Optional Speech Integration Adapters
- Pending: prepare for speech-to-text integration

## Testing Requirements
- Dedicated Rust regression tests
- Unicode edge-case tests (ZWJ/ZWNJ, digits, normalization)
- bn-BD and bn-IN locale tests
- Number formatting tests
- Translation fallback tests
- Plural compatibility tests
- Existing workspace regression tests

## Engineering Constraints
- Keep core i18n engine language-agnostic
- Implement Bengali-specific capabilities as independent crate
- Preserve existing catalog formats and APIs
- Avoid breaking existing application integrations
- Verify third-party dictionary licences (GPL-3.0 already noted for bn)
- Do not introduce unverified linguistic rules
- Do not automatically approve AI-generated translations

## Next Steps (Updated)
1. ✅ Create bn-BD and bn-IN locale directories with common.tsv - DONE
2. ✅ Add bn-BD and bn-IN entries to manifest.toml - DONE
3. ✅ Create Bengali Unicode normalization module (bengali.rs) with ZWJ/ZWNJ handling and digit conversion - DONE
4. ✅ Create Bengali calendar module (bengali_calendar.rs) with date/time formatting - DONE
5. Run cargo test to verify modules compile and tests pass
6. Add Bangladesh-specific and India-specific terminology dictionaries
7. Update craft-i18n-tests with Bengali locale validation tests
8. Implement AI-assisted translation review workflow (Phase 3)