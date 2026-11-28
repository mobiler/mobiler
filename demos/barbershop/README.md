# Barbershop demo — "Fade House"

A grooming/booking app built on **Mobiler**, used as the showcase for the broader UI
vocabulary. One Rust core (`app-core/` + the native `shared/` crate) renders on the web (via
`mobiler-web`) **and natively on iOS + Android** through the generic shells — the same `Widget`
tree, no per-platform UI code.

| Home — web | Home — iOS (native) | Booking sheet — web | Profile — capabilities & widgets |
|:---:|:---:|:---:|:---:|
| <img src="screenshots/home.png" width="200" alt="Fade House home on web"> | <img src="screenshots/ios-home.png" width="200" alt="Fade House home on iOS"> | <img src="screenshots/booking-sheet.png" width="200" alt="Fade House booking sheet"> | <img src="screenshots/profile.png" width="200" alt="Fade House profile — Progress bar, capability plugins, Skeleton placeholders"> |

| Bookings — multi-series Charts (stacked bar · donut · gauge · rings) · Calendar with busy-dots · SwipeAction · toned / tonal / wide buttons · pull-to-refresh |
|:---:|
| <img src="screenshots/bookings.png" width="240" alt="Fade House bookings — a stacked-bar chart with y-axis + legend, a service-mix donut, a today's-target gauge, weekly-goal rings, inline calendar, swipe-to-cancel rows, pull-to-refresh"> |

| Bookings with **Large controls** on (`Density::Large`) | Localized calendar — `calendar_in(Locale::SrLatn, …)` with busy-dots |
|:---:|:---:|
| <img src="screenshots/large-controls.png" width="240" alt="Fade House bookings with Density::Large — taller buttons, larger chips and calendar cells, a wide Book now button with an icon, a tonal Reschedule, an outlined danger No-show and a wide filled danger Cancel next booking"> | <img src="screenshots/calendar-sr.png" width="260" alt="Serbian Monday-first calendar: Septembar 2026, header P U S Č P S N, 1 September under U, and 0–3 dots under each day showing how busy it is"> |

| A destructive confirm with the app's own labels — `cx.confirm_with(Confirm::new(…).confirm_label("Cancel booking").cancel_label("Keep it").destructive(), …)` (Android) | The same confirm on the web — a themed modal instead of `window.confirm` |
|:---:|:---:|
| <img src="screenshots/confirm-android.png" width="240" alt="Android Material 3 dialog: Cancel your next booking? Your barber will be notified. Buttons Keep it and Cancel booking, the confirm button in the theme's error red"> | <img src="screenshots/confirm-web.png" width="390" alt="Web modal in the dark theme: Cancel your next booking? Your barber will be notified. A text Keep it button and a filled danger Cancel booking button"> |

| Profile → Coverage — a `RegionChart` (variable-width stacked-region / coverage-gap chart) |
|:---:|
| <img src="screenshots/coverage.png" width="260" alt="Fade House coverage — a RegionChart: colored value bands across an irregular timeline (3 Mt./21 Mt./Children/65 J.), solid + dashed reference lines with value chips, y-axis + tick marks, and a legend"> |

| Profile → Sign in — rich form fields (keyboard kinds, secure masking, multiline) with inline validation |
|:---:|
| <img src="screenshots/signin-form.png" width="260" alt="Fade House sign-in form — an email field with a validation error, a phone field, a masked password field with a min-length error, and a multi-line note; each picks the right keyboard and shows inline errors"> |

| Profile → Locale formatting — one amount/date rendered per locale (`mobiler_core::format`) |
|:---:|
| <img src="screenshots/locale-formatting.png" width="260" alt="Fade House locale formatting — the same CHF 1234.5 and date rendered for de-CH (CHF 1'234.50), de-DE (1.234,50 €), fr-FR, en-US ($1,234.50), and Serbian Latin/Cyrillic (din./дин.), plus localized long dates"> |

What it exercises:

- **Icon bottom-tab bar** — Home / Services / Bookings / Profile, each with an icon (`tab_icon`). Bookings carries an
  upcoming-count **badge** (`with_tab_count`) and Profile a "New offer" dot (`with_tab_dot`).
- **Floating action button** — a "book now" FAB over the body (`with_fab`).
- **Expanded icon set** — scissors, calendar, bell, person, heart, … (the grown `Icon` enum).
- **Theming** — a warm brass brand on a dark shell (`with_theme` + `dark_mode`), the classic
  barbershop look.
- Plus the existing vocabulary: themed `Scaffold`, hero `Box` (scrim image + CTA), category
  `Chip`s, a service `Grid` of tappable `Card`s with images, prices, ratings, and badges.

Later vocabulary phases extend it: a search bar + category carousel, segmented filters, star
ratings, avatars, a booking bottom sheet, and a native date/time picker.

The **Bookings** tab showcases the heavier widgets: multi-series **`Chart`**s — a stacked bar with
y-axis + legend ("this week", split by barber), a service-mix **donut**, a today's-target **gauge**,
and weekly-goal **rings** — plus an inline month **`Calendar`** (tap a day), **`SwipeAction`** rows
(swipe a booking to reveal *Cancel*), and **pull-to-refresh** (`Scaffold.on_refresh`/`refreshing`).

The **Profile** tab showcases the newer widgets + free bundled plugins (native only): a
determinate **`Progress`** bar ("profile completeness"), **`Skeleton`** shimmer placeholders,
"Get in touch" capability demos — email/call (`composer`), speak a booking (`tts`), record →
share a clip (`video` → `sharefile`), share or save the shop poster straight from its URL (`sharefile`, `saveimage`), an App Store review prompt (`review`) — and "Notes & devices":
a note saved/loaded via on-device **`sqlite`**, dictated via **`speech`**, plus a **`bluetooth`**
BLE scan, alongside the earlier `sensors`/`audio`/`contacts`/`calendar`/`geolocation`/`connectivity` demos.
It also hosts a **`RegionChart`** ("Coverage") — a variable-width stacked-region / coverage-gap chart
(arbitrary value bands across an irregular timeline, solid/dashed reference lines with chips, axis
tick marks, and a legend) — the Swiss-insurance-style visualization the widget was built for.

…and a **"Sign in" form** showing the rich text-field kinds — `email_field` / `phone_field` /
`secure_field` (masked) / `multiline_field`, each picking the right keyboard, plus inline validation
via `with_error(..)` (a bad email and a too-short password show errors live).

…and a **"Reminders"** card for local scheduled notifications (`notifications` plugin): ask
permission and read its status, schedule a reminder 2 minutes out (a wall-clock `at` from `cx.now`, or
`after_seconds` on a shell without the clock) with *Snooze 1 min* and *Open* buttons and a payload, list or cancel the pending ones, and a
log of the last 10 `events` (`opened` / `snoozed` / `dismissed`), subscribed at startup so a tap that
launched the app still arrives. A small **Device checks** group drives the real plugin on a phone and
shows each outcome on the card: *Payload* (a payload with quotes, a newline, `\/` and an emoji must come
back unchanged in the `opened` log line, marked `payload OK` or `payload MISMATCH`), *Fill to 64* (the
65th reminder must fail with `pending_limit`), *Re-plan 40* (`cancelAll` then 40 schedules, no
`pending_limit`), *Overlap hour* (02:30 on the 2027-10-31 fall-back night, which must fire at the first
02:30), *Exact in 2 min* / *Exact status* / *Exact settings* (exact Android timing, ADR-0075: the
reply shows `exact` or `inexact`; this demo sets `[notifications] exact_alarms = true`) and *Clear*. On the web it shows the shell's "plugin not available".

…and a **"Locale formatting"** card rendering the same amount + date across locales with
`mobiler_core::format` (`format_currency` / `format_date_long`) — Swiss `CHF 1'234.50`, German
`1.234,50 €`, US `$1,234.50`, Serbian `din.`/`дин.` — pure synchronous Rust in the core.

…and a **"Bundled images"** card: files under `assets/bundled/` ship inside every shell (`[assets] dir = "assets/bundled"`
in `mobiler.toml`) and load offline by `image("asset:demo/hello.png", …)` / `avatar("asset:demo/photo 1.jpg")`;
a missing file renders as a failed load (an avatar falls back to its initials).

## Run (web)

```bash
cd web
trunk serve         # or: trunk build  → dist/
```

(If `trunk build` errors on the toolchain, prefix with `RUSTUP_TOOLCHAIN=stable` — the demos pin
Android-only targets for native builds.)
