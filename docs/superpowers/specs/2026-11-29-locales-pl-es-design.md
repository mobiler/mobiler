# `format`: Polish and Spanish locales

Date: 2026-11-29
Requested by: Quit Sitting (its Polish and Spanish screens show English month names because they fall back to `EnGb`)
Constrained by: ADR-0033 (formatting lives in the core as hand-written tables; a new locale is one variant plus its
tables, with no change to the app shells)

## Intent

An app translated into Polish or Spanish should show month names, weekday letters, numbers and dates the way the
phone itself shows them. Quit Sitting uses `month_name` (including a 3-letter cut), `calendar_in` (title and
weekday header) and the `Locale` mapping.

## Goals

- `Locale::PlPl` and `Locale::EsEs` with tables matching the platform's Unicode locale data (CLDR), which is what
  Android, iOS and browsers use. The maintainer's rule: **match the system**.
- `Locale::from_tag`: `pl`, `pl-PL` → `PlPl`; every `es` tag (`es`, `es-ES`, `es-MX`, …) → `EsEs`.
- `Currency::Pln`.
- Long dates in Polish and Ukrainian use the genitive month name, as the system does.

## Non-goals

- Using an ICU library (ICU4X) instead of the tables. ADR-0033 rejected it. The maintainer may reopen it as its own
  decision, with a size measurement, when more languages or plural rules are requested. The public functions keep
  their signatures, so a later switch does not change what apps call.
- Plural rules, relative times, other Spanish regions (`es-MX` gets Spain's conventions).

## Anti-goals

- Every existing locale prints exactly what it prints today, with one exception: Ukrainian long dates, a grammar
  fix (`5 травень 2026` → `5 травня 2026`).

## Approaches

1. **Hand-written tables in `format.rs`** (chosen). ADR-0033's mechanism: one variant, its separators, month and
   weekday tables, and one match arm per formatter.
2. ICU4X data. Rejected for this request: a large, fast-moving dependency with data generation on every update, and
   it would supersede ADR-0033. Its size is not the deciding factor on mobile: a few MB for every locale, or a few
   hundred KB when the data is built for only the locales an app uses.

## Design

| | `PlPl` | `EsEs` |
|---|---|---|
| decimal / group | `,` / no-break space `\u{a0}` | `,` / `.` |
| grouping | **only from 5 integer digits** (CLDR minimum grouping 2): `1234,50`, `12 345,50` | same: `1234,50`, `12.345,50` |
| `format_date` | `31.12.2026` | `31/12/2026` |
| `format_date_long` | `31 grudnia 2026` (genitive) | `5 de enero de 2026` |
| `month_name` (nominative) | `styczeń luty marzec kwiecień maj czerwiec lipiec sierpień wrzesień październik listopad grudzień` | `enero febrero marzo abril mayo junio julio agosto septiembre octubre noviembre diciembre` |
| genitive (long dates only) | `stycznia lutego marca kwietnia maja czerwca lipca sierpnia września października listopada grudnia` | (not used) |
| `month_year` | `Grudzień 2026` | `Diciembre de 2026` |
| `weekday_short`, Sunday first | `N P W Ś C P S` | `D L M X J V S` |
| `week_start` | Monday | Monday |
| EUR | `1234,50 €` (trails) | `1234,50 €` (trails) |
| `Currency::Pln` | `1234,50 zł` (trails, in every locale) | `1234,50 zł` |

- The minimum-grouping rule applies to `format_int`, `format_number` and so to `format_currency`, for `PlPl` and
  `EsEs` only. Negative numbers count digits without the sign (`-1234`, `-12 345`).
- Ukrainian genitive for long dates: `січня лютого березня квітня травня червня липня серпня вересня жовтня
  листопада грудня`. `month_name` and `month_year` stay nominative for every locale.
  > *Amended 2026-11-29 (final review): matching the platform also means Ukrainian long dates end with `р.`
  > (`5 травня 2026 р.`, CLDR `d MMMM y 'р'.`) and the Spanish calendar title has `de`
  > (`Diciembre de 2026`, CLDR `MMMM 'de' y`; capitalized as every title is). The first draft had both without.*
- The space before a trailing currency symbol stays a plain space, as for every existing locale.

## Records and docs

- No new ADR: ADR-0033 §4 already covers "a new locale is a variant plus its tables". The grouping rule and the
  Ukrainian fix are behaviour details for the PR body.
- `mobiler-core/README.md` localization line; the `format.rs` module docs. The Saldo tutorial describes the past
  Ukrainian addition and needs no change. Grep the site and READMEs for `Locale::` at write time.

## Release shape

`mobiler-core` 0.48 → 0.49, `mobiler-web` follows (it pins core `0.48`) → 0.52. `mobiler-ui` is unchanged. Then a
CLI PR pins the template's `mobiler-core = "0.49"` and runs `mobiler upgrade --apply` in the CLI-managed demos
(ADR-0063). New enum variants break only an app that matches `Locale` with no catch-all; this is a 0.x minor bump.
No shell change, so no device check.

## Left to the builder

- How the minimum-grouping rule and the genitive table are expressed in code.
