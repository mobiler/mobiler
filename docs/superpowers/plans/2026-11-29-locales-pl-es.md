# Polish and Spanish Locales Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** `Locale::PlPl`, `Locale::EsEs` and `Currency::Pln` in `mobiler_core::format`, matching the platform (CLDR), plus genitive long dates for Polish and Ukrainian.

**Architecture:** All changes are in `mobiler-core/src/format.rs` (ADR-0033 tables). The libs PR publishes core 0.49 and web 0.52. A second CLI PR then moves the template pin.

**Tech Stack:** Rust, `cargo test -p mobiler-core`.

**Spec:** `docs/superpowers/specs/2026-11-29-locales-pl-es-design.md`

## Global Constraints

- Match the system (CLDR). The values are in the spec's table; copy them verbatim.
- Every existing locale's output stays byte-identical, except Ukrainian `format_date_long` (genitive).
- Minimum grouping of 2 applies to `PlPl` and `EsEs` only.
- The space before a trailing currency symbol is a plain space.
- No ABI or shell change. `mobiler-ui` is not bumped.

## Review Focus

- `format_number` with decimals on a 4-digit integer part in pl/es (`1234.5` → `1234,50`, not grouped), and rounding that carries into a 5th digit (`9999.999`, 2 → `10 000,00`).
- Negative 4- and 5-digit values in pl/es: the sign doesn't count as a digit (`-1234`, `-12 345`).
- `month_year` and `month_name` stay nominative for pl/uk (only `format_date_long` uses the genitive).
- `from_tag` for `es-419`, `ES`, `pl_PL`, and `es-MX` → `EsEs`.
- `calendar_in(Locale::PlPl, …)` gets the title `Grudzień 2026` and the Monday-first header `P W Ś C P S N`.

---

### Task 1: `PlPl` and `EsEs` with minimum grouping

**Files:**
- Modify: `mobiler-core/src/format.rs` (enum, `seps`, `lang`/`Lang`, `from_tag`, `format_int`, `format_number`, `format_currency` EUR arm, month and weekday tables, `format_date`, `format_date_long`)
- Test: same file, `mod tests`

**Interfaces:**
- Produces: `Locale::PlPl`, `Locale::EsEs`, and `Lang::Pl` / `Lang::Es` (private). A private
  `const fn min_grouping(self) -> usize` on `Locale` (2 for pl/es, 1 otherwise), used by a grouping helper that
  leaves an integer part of fewer than `3 + min_grouping` digits ungrouped.

- [ ] **Step 1: Write the failing tests** `polish` and `spanish`:

```rust
#[test]
fn polish() {
    assert_eq!(format_int(1234, Locale::PlPl), "1234");
    assert_eq!(format_int(12345, Locale::PlPl), "12\u{a0}345");
    assert_eq!(format_int(-1234, Locale::PlPl), "-1234");
    assert_eq!(format_int(-12345, Locale::PlPl), "-12\u{a0}345");
    assert_eq!(format_number(1234.5, 2, Locale::PlPl), "1234,50");
    assert_eq!(format_number(9999.999, 2, Locale::PlPl), "10\u{a0}000,00");
    assert_eq!(format_number(1234567.5, 2, Locale::PlPl), "1\u{a0}234\u{a0}567,50");
    assert_eq!(format_currency(1234.5, Currency::Eur, Locale::PlPl), "1234,50 €");
    assert_eq!(format_date(2026, 12, 31, Locale::PlPl), "31.12.2026");
    assert_eq!(month_name(12, Locale::PlPl), "grudzień");
    assert_eq!(month_name(10, Locale::PlPl), "październik");
    assert_eq!(month_year(2026, 12, Locale::PlPl), "Grudzień 2026");
    let pl: Vec<&str> = (0..7).map(|i| weekday_short(i, Locale::PlPl)).collect();
    assert_eq!(pl, ["N", "P", "W", "Ś", "C", "P", "S"]);
    assert_eq!(Locale::PlPl.week_start(), Weekday::Monday);
}

#[test]
fn spanish() {
    assert_eq!(format_int(1234, Locale::EsEs), "1234");
    assert_eq!(format_int(12345, Locale::EsEs), "12.345");
    assert_eq!(format_number(1234.5, 2, Locale::EsEs), "1234,50");
    assert_eq!(format_number(12345.5, 2, Locale::EsEs), "12.345,50");
    assert_eq!(format_currency(1234.5, Currency::Eur, Locale::EsEs), "1234,50 €");
    assert_eq!(format_date(2026, 1, 5, Locale::EsEs), "05/01/2026");
    assert_eq!(format_date_long(2026, 1, 5, Locale::EsEs), "5 de enero de 2026");
    assert_eq!(month_name(1, Locale::EsEs), "enero");
    assert_eq!(month_year(2026, 12, Locale::EsEs), "Diciembre 2026");
    let es: Vec<&str> = (0..7).map(|i| weekday_short(i, Locale::EsEs)).collect();
    assert_eq!(es, ["D", "L", "M", "X", "J", "V", "S"]);
    assert_eq!(Locale::EsEs.week_start(), Weekday::Monday);
}
```

  Extend `tag_parsing` with: `pl` and `pl_PL` → `PlPl`; `es`, `ES`, `es-MX` and `es-419` → `EsEs`.
  Extend `swiss_grouping_uses_apostrophe` / `western_number_conventions` with `format_int(1234, Locale::DeDe) == "1.234"` and `format_int(1234, Locale::UkUa) == "1\u{a0}234"` (existing locales still group 4 digits).
  Add `calendar_in(Locale::PlPl, 2026, 12, …)` assertions next to `calendar_in_localizes_layout_and_clamps_markers` in `mobiler-core/src/lib.rs`: title `Grudzień 2026`, header `["P","W","Ś","C","P","S","N"]`.

- [ ] **Step 2: Run them and see them fail**

Run: `cargo test -p mobiler-core format:: 2>&1 | tail -20`
Expected: compile error, `no variant named PlPl`.

- [ ] **Step 3: Implement.** The values come from the spec table. Polish `format_date_long` is in Task 2, so for now give it the nominative form (`{day} {m} {year}`); Task 2's test pins the final form.

- [ ] **Step 4: Run the tests and see them pass**

Run: `cargo test -p mobiler-core 2>&1 | tail -5`
Expected: all pass, including every existing format test unchanged.

- [ ] **Step 5: Commit** `feat(core): Polish and Spanish locales (CLDR grouping from 5 digits)`

### Task 2: genitive long dates (Polish, Ukrainian)

**Files:** `mobiler-core/src/format.rs`

**Interfaces:** a private `fn month_genitive(month: u32, locale: Locale) -> &'static str`: the genitive for pl/uk, otherwise `month_name`. Only `format_date_long` calls it.

- [ ] **Step 1: Failing tests.** In `polish`: `format_date_long(2026, 12, 31, Locale::PlPl) == "31 grudnia 2026"` and `format_date_long(2026, 9, 1, Locale::PlPl) == "1 września 2026"`. Change `ukrainian`'s assertion to `format_date_long(2026, 5, 5, Locale::UkUa) == "5 травня 2026"`, and add `month_name(5, Locale::UkUa) == "травень"` and `month_year(2026, 5, Locale::UkUa) == "Травень 2026"` (nominative unchanged).
- [ ] **Step 2: Run**, `cargo test -p mobiler-core format:: 2>&1 | tail -20`. Expected: FAIL (`"31 grudzień 2026"`, `"5 травень 2026"`).
- [ ] **Step 3: Implement**, with the genitive tables from the spec.
- [ ] **Step 4: Run** `cargo test -p mobiler-core 2>&1 | tail -5`. Expected: PASS.
- [ ] **Step 5: Commit** `feat(core): genitive month in Polish and Ukrainian long dates`

### Task 3: `Currency::Pln`

**Files:** `mobiler-core/src/format.rs`

- [ ] **Step 1: Failing test** `polish_zloty`: `format_currency(1234.5, Currency::Pln, Locale::PlPl) == "1234,50 zł"`, `format_currency(12345.5, Currency::Pln, Locale::PlPl) == "12\u{a0}345,50 zł"`, `format_currency(1234.5, Currency::Pln, Locale::EnUs) == "1,234.50 zł"`.
- [ ] **Step 2: Run**, expect the compile error `no variant Pln`.
- [ ] **Step 3: Implement:** `Currency::Pln` with a doc comment, and the arm `format!("{num} zł")`.
- [ ] **Step 4: Run** `cargo test -p mobiler-core 2>&1 | tail -5`. Expected: PASS.
- [ ] **Step 5: Commit** `feat(core): Currency::Pln`

### Task 4: docs, versions, libs PR

**Files:**
- `mobiler-core/src/format.rs` module doc (locale list: add Polish and Spanish), `mobiler-core/README.md` localization line
- `mobiler-core/Cargo.toml` → `0.49.0`; `mobiler-web/Cargo.toml` → `0.52.0` with `mobiler-core = { …, version = "0.49" }`
- grep: `git grep -n -E 'Locale::|SrCyrl|UkUa' -- '*.md' site/src/content/docs`, and update every place that lists the supported locales (the Saldo tutorial's history of the Ukrainian addition stays as is)

- [ ] **Step 1:** edits above, then `cargo test --workspace 2>&1 | tail -5`, `cargo test -p xtask 2>&1 | tail -3`, and `cd mobiler-web && cargo test 2>&1 | tail -3`. Expected: all pass.
- [ ] **Step 2:** final whole-branch review (Fable), then fix Critical and Important findings with RED→GREEN tests.
- [ ] **Step 3:** ship-pr (libs PR), then release-libs: core 0.49.0, then web 0.52.0. Each publish needs the maintainer's confirmation.

### Task 5: CLI PR (after the libs are live)

**Files:** `mobiler/templates/shared/Cargo.toml.tmpl` (`mobiler-core = "0.49"`), `mobiler/Cargo.toml` → `0.78.0`, plus `mobiler upgrade --apply` in `demos/saldo`, `demos/coffee`, `demos/todo` and `demos/fullstack-todo/mobile` (ADR-0063).

- [ ] **Step 1:** edits, `cargo test --workspace 2>&1 | tail -5`. Expected: PASS (including `adr_0063_*`).
- [ ] **Step 2:** ship-pr, release-cli, post-release, then tell Quit Sitting (map `pl` → `PlPl`, `es` → `EsEs` in `locale_of`).
