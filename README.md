# Mobiler

[![CI](https://github.com/mobiler/mobiler/actions/workflows/ci.yml/badge.svg)](https://github.com/mobiler/mobiler/actions/workflows/ci.yml)
[![crates.io](https://img.shields.io/crates/v/mobiler.svg)](https://crates.io/crates/mobiler)

> **Build mobile apps in Rust — the logic *and* the UI — rendered to real native widgets.**

**Status: experimental.** Android (native Jetpack Compose) and **iOS**
(SwiftUI) shells both render the same app core, which also runs on the **web**
(Leptos/WASM — see the full-stack demo). iOS is verified on the simulator. APIs may
still change.

**Capabilities & plugins at a glance** — device/platform features your Rust core calls, all rendered natively:

> **Built in:** HTTP · storage · clipboard · share · browser · toast · device · haptics · confirm · photo · camera
>
> **Plugins** (`mobiler plugin add`): 🔎 scanner (barcode/QR) · 🔐 biometric (Face ID/fingerprint) · 🗝️ securestore · 🔌 websocket · ⇅ transfer (streaming upload/download) · 🔔 notifications · 🔋 battery · 📶 connectivity · 📄 filepicker · 📁 files (read/write/download/export) · 📍 geolocation · 🛰️ geolocation-fused (Play Services) · 📇 contacts · 📅 calendar · 🎙️ audio · 📐 sensors · ✉️ composer · 🗣️ tts · ⭐ review · 📤 sharefile · 🖼️ saveimage (save to Photos) · 🎬 video · 🎤 speech · 🗃️ sqlite · 🔵 bluetooth · 🔑 oauth (OAuth/OIDC login) · 📲 push (APNs/FCM, experimental) · 🔥 push-firebase-only (FCM everywhere) · 💳 iap (StoreKit/Play Billing) · 🗺️ geofence (background geofencing, experimental) · ⏰ background-fetch (periodic wake, experimental) · 📊 analytics (Firebase Analytics + Crashlytics, experimental)

→ [Built-in capabilities](#built-in-capabilities) · [Plugins](#plugins--mobiler-plugin-add)

## What it is

Mobiler builds on [Crux](https://github.com/redbadger/crux): a Rust core owns all
state, events, and business logic — none of it in the native layer. On top of that,
a Mobiler core's `view` returns a fixed **`Widget` tree**, and a thin, **app-agnostic
shell** renders that tree to real platform widgets. Events flow back into the core as
typed messages.

The shell is **generic**: it's built once from a fixed wire ABI and renders *any*
Mobiler app — no per-app native code, no per-app UI codegen. That's the whole idea:

- **Android** → Jetpack Compose → Material 3 (shipped)
- **iOS** → SwiftUI (simulator-verified)
- **Web** → DOM via Leptos/WASM (the `mobiler-web` shell — demonstrated in `demos/fullstack-todo`)

…all driven by the same Rust core.

## What a Mobiler app looks like

```rust
use mobiler_core::*;
use serde::{Deserialize, Serialize};

#[derive(Default)]
struct Counter;

#[derive(Serialize, Deserialize, Clone)]
enum Msg { Increment, Greet }

#[derive(Default)]
struct Model { count: i32 }

impl MobilerApp for Counter {
    type Event = Msg;
    type Model = Model;

    fn update(&self, msg: Msg, model: &mut Model, cx: &mut Cx<Msg>) {
        match msg {
            Msg::Increment => model.count += 1,
            // Device APIs are capabilities — here the built-in toast.
            Msg::Greet => cx.toast("Hello from Rust!"),
        }
    }

    fn view(&self, model: &Model) -> Widget {
        column(vec![
            title("Counter"),
            text(format!("count: {}", model.count)),
            row(vec![
                button("Increment", ButtonStyle::Filled, Msg::Increment),
                button("Toast", ButtonStyle::Outlined, Msg::Greet),
            ]),
        ])
    }
}

/// The shell renders this — `Event`/`ViewModel` are the fixed Mobiler ABI, so the
/// native shell stays generic and is built once for every app.
pub type App = MobilerShell<Counter>;
```

You write typed `Msg` events, a `Model`, and a `view` built from widget builders.
Mobiler serializes events into opaque tokens behind the scenes; the shell never sees
your app's types.

## Key ideas

- **Generic shell** — one prebuilt shell renders any app; adding a platform = writing
  one shell, not one-per-app.
- **Capabilities = plugins** — device APIs (clipboard, share, HTTP, …) are async
  effects fulfilled by the shell's plugin registry; adding one never changes the wire
  ABI, and an unknown plugin degrades gracefully. See
  [Built-in capabilities](#built-in-capabilities).
- **Navigation** — a core-owned `Nav` stack drives animated push/pop and the system
  back button. The whole screen moves, bars included, with each platform's native motion
  (Android: Material shared axis; iOS: the navigation push, a crossfade under Reduce Motion).
- **Theme-as-data** — e.g. dark mode is a value in the `Widget` tree; the shell themes
  the whole app from it. Density (Compact/Comfortable/Large) is theme-level too — `Large`
  scales up control sizing and spacing app-wide for busy hands, no per-widget opt-in.

## Widgets

The `Widget` vocabulary renders identically on Android, iOS, and web:

- **Layout** — rows, columns, grids, cards, scrollers (`scroller_hinted` adds an opt-in
  trailing-edge fade, a hint that it scrolls), **paged lists** (`LazyList` — infinite
  scroll + pull-to-refresh; `with_fill` lets it fill the scaffold body's remaining
  height instead of capping at a fixed height), boxes, spacers, dividers.
- **Inputs** — buttons (`ButtonStyle::Filled/Outlined/Text/Tonal`; `button_with` +
  `ButtonOpts` add a `tone`, a leading icon, and full-width), text fields, toggles,
  segmented controls, search fields, rating.
- **Navigation** — `Scaffold` with a top bar, bottom **tabs**, a **FAB**, and bottom **sheets**
  (it goes adaptive on tablets: a side rail + capped width). A tab can carry a **badge** — a dot
  (`with_tab_dot`) or an unread count (`with_tab_count`, `99+` past 99) — read aloud after the tab's name.
- **Media & feedback** — images, avatars, progress bars, shimmer skeletons, swipe actions,
  **long-press** on cards (press-and-hold for a secondary action),
  an inline month **calendar** (`calendar_in` localizes the title, weekday header, and
  week start, and takes 0–3 busy-dot **markers** per day), an in-app **PDF viewer** (`PdfView` — display a
  backend-generated report), a controllable **video player** (`Video` — AVPlayer / Media3 /
  `<video>`; HLS + MP4; app-driven play/seek + position/ended, plus poster, start-offset,
  captions, playback rate/volume, full transport state, a playlist/queue, Picture-in-Picture,
  and hls.js for web HLS on Chrome/Firefox), and an embedded
  **web view** (`WebView` — WKWebView / Android WebView / `<iframe>`; hosts any page or a hosted
  player embed like Bunny.net, with a `mobiler_core::bunny` URL helper), and an interactive
  **map** (`Map` — iOS MapKit / Android MapLibre / web MapLibre-GL, **no API key**; app-driven
  center/zoom + markers, with map/marker taps reported back via `input`).
- **Charts** — `Chart` in **eight styles**: bar, line, stacked bar, 100%-stacked bar, pie,
  donut, concentric fitness-style **progress rings**, and a radial **gauge** — multi-series with
  an optional y-axis and legend. Plus a variable-width stacked-region / coverage-gap
  **`RegionChart`** for value-band visualizations.
- **Accessibility** — wrap any widget with `a11y(child, label)` (+ `with_a11y_hint` / `with_a11y_role`)
  to name it for a screen reader (VoiceOver / TalkBack): iOS `accessibilityLabel`/traits, Android
  `contentDescription`/role, web `aria-label`/role. Text honors the OS font-size setting on all three.

  ```rust
  // a two-series weekly bar chart with axis + legend
  chart(
      vec![ChartSeries::new("Alex", vec![1.0, 2.0, 3.0]),
           ChartSeries::new("Sam",  vec![1.0, 1.0, 2.0])],
      vec!["Mon".into(), "Tue".into(), "Wed".into()],
      ChartStyle::StackedBar, /* axis */ true, /* legend */ true,
  )
  ```

## Built-in capabilities

Device APIs are **capabilities** — async effects the generic shell fulfils natively on
all three platforms (Android, iOS, web), reached through typed `cx` helpers in your
`update`. These ship in the shell out of the box:

<!-- capabilities:start format=table (generated from capabilities.json — run `cargo run -p xtask -- gen-readme`) -->
| Capability | Rust API | Notes |
|---|---|---|
| HTTP | `cx.get / cx.post / cx.put / cx.patch / cx.delete / cx.request (builder) / cx.upload / cx.download (streaming)` | headers + byte body/response; streaming upload/download with progress + cancel (cx.upload / cx.download: on Android and iOS add the `transfer` plugin, the web has it built in); multipart upload via cx.upload().multipart() (all shells); an upload's Done carries the server's reply (up to 64 KB) |
| Storage | `cx.save (+ restore on launch)` | persist the model |
| Clipboard | `cx.copy(text) · cx.copy_with(text, CopyOptions, then) · cx.copy_sensitive(text, then)` | copy text; copy_with: sensitive (Android 13+ hides the preview), expires_after (iOS; best effort on Android), local_only (iOS); the web copies plainly; a shell without clipboard_with answers ok:false; ok:true carries what was applied (CopyApplied) |
| Share | `cx.share(text)` | system share sheet |
| Browser | `cx.open_url(url)` | open a link externally |
| Toast | `cx.toast(text)` | transient message / snackbar |
| Snackbar | `cx.snackbar(Snackbar::new(text).action(label), then)` | message + optional action (undo) above the nav and FAB |
| Device | `cx.device_model(then) · cx.device_info(then)` | device/model string; device_info: a typed DeviceInfo (OS version, API level, manufacturer, model; None on web) |
| App info | `cx.app_info()` | sync, set by the shell before init: AppInfo { version, build, platform, bundle_id } — the store's version/build number |
| Appearance | `cx.system_appearance(then) · cx.subscribe_appearance(key, on_event)` | "light" / "dark" — the OS value even when the app forces one; the stream sends the current value, then each change. Pair with with_appearance(Light/Dark/System) |
| Haptics | `cx.haptic(style)` | light / medium / heavy |
| Confirm | `cx.confirm(title, message, then) · cx.confirm_with(Confirm::new(t, m).confirm_label(…).cancel_label(…).destructive(), then)` | native dialog; app labels + destructive style; defaults from the scaffold's ShellLabels |
| Photo | `cx.pick_photo(then) · cx.pick_photo_with(PhotoOptions, then)` | system photo picker → local image URI (no permission); _with: re-encoded to a format/size, upright, metadata stripped (ADR-0045) → typed Photo, a short-lived handle (24 h native, 32 most recent on web; ADR-0049) |
| Camera | `cx.capture_photo(then) · cx.capture_photo_with(PhotoOptions, then)` | system camera → local image URI; _with: re-encoded to a format/size, upright, metadata stripped (ADR-0045) → typed Photo, a short-lived handle (24 h native, 32 most recent on web; ADR-0049) |
| Current time | `cx.now(then)` | the local date-time as YYYY-MM-DD HH:MM:SS (sortable; the date is its first 10 characters), no UI; the web shell answers it from mobiler-web 0.49.1 |
| Date picker | `cx.pick_date(then) · cx.pick_date_with(Picker::new().title(…).confirm_label(…).cancel_label(…), then)` | native date picker → ISO YYYY-MM-DD string; title shown on iOS only, button labels on iOS/Android, web uses the browser picker |
| Time picker | `cx.pick_time(then) · cx.pick_time_with(Picker::new().title(…).confirm_label(…).cancel_label(…), then)` | native time picker → 24-hour HH:MM string; title shown on iOS only, button labels on iOS/Android, web uses the browser picker |
<!-- capabilities:end -->

Each maps to an opaque `{plugin, op, input}` effect, so **adding a capability is a
shell-registry entry — it never changes the wire ABI** or the generated bindings.

## Plugins — `mobiler plugin add`

Advanced/native capabilities ship as **droppable plugins**: one command installs the native handler
into your app and patches the per-shell registration — no framework code, no ABI change. Bundled
free plugins:

| Plugin | Capability | `mobiler plugin add …` |
|---|---|---|
| 🔎 **scanner** | barcode / QR scanning | `mobiler plugin add scanner` |
| 🔐 **biometric** | Face ID / fingerprint auth | `mobiler plugin add biometric` |
| 🗝️ **securestore** | encrypted key/value (Keychain / Keystore) | `mobiler plugin add securestore` |
| 🔌 **websocket** | persistent real-time connection (streaming, via `cx.subscribe`) | `mobiler plugin add websocket` |
| ⇅ **transfer** | streaming file upload/download — progress + cancel, multipart/form-data (`cx.upload`/`cx.download`) | `mobiler plugin add transfer` |
| 🔔 **notifications** | local scheduled notifications (reminders): wall-clock times, snooze/open actions, payload, events stream, opt-in exact Android timing (`[notifications] exact_alarms`) | `mobiler plugin add notifications` |
| 🔋 **battery** | device battery level (sample) | `mobiler plugin add battery` |
| 📶 **connectivity** | network status (online/wifi/cellular/offline) | `mobiler plugin add connectivity` |
| 📄 **filepicker** | system document picker → file URI | `mobiler plugin add filepicker` |
| 📍 **geolocation** | device location → `lat,lng` (framework LocationManager, no deps) | `mobiler plugin add geolocation` |
| 🛰️ **geolocation-fused** | device location via Play Services FusedLocationProvider (higher accuracy; alt to `geolocation`) | `mobiler plugin add geolocation-fused` |
| 📇 **contacts** | system contact picker → `name|phone` | `mobiler plugin add contacts` |
| 📅 **calendar** | add an event (system editor) | `mobiler plugin add calendar` |
| 🎙️ **audio** | record (mic) + play | `mobiler plugin add audio` |
| 📐 **sensors** | accelerometer / gyroscope → `x,y,z` | `mobiler plugin add sensors` |
| ✉️ **composer** | email / SMS / phone call via the system apps | `mobiler plugin add composer` |
| 🗣️ **tts** | text-to-speech (speak a string aloud) | `mobiler plugin add tts` |
| ⭐ **review** | in-app App Store / Play review prompt | `mobiler plugin add review` |
| ☑️ **picker** | native single-choice picker (a list of options, one chosen) | `mobiler plugin add picker` |
| 📤 **sharefile** | share a file / image (also straight from an https URL, with a text) via the share sheet; web: the browser's share sheet or a download | `mobiler plugin add sharefile` |
| 🖼️ **saveimage** | save an image to Photos / the gallery (add-only access on iOS, no permission on Android 10+); web: a download | `mobiler plugin add saveimage` |
| 📁 **files** | app-sandbox read/write/list, download a URL to disk, export to Files/Downloads | `mobiler plugin add files` |
| 🎬 **video** | record a video → local URI | `mobiler plugin add video` |
| 🎤 **speech** | speech-to-text (dictation) | `mobiler plugin add speech` |
| 🗃️ **sqlite** | on-device SQLite (exec / query → JSON; calls run one at a time, in order) | `mobiler plugin add sqlite` |
| 🔵 **bluetooth** | BLE scan / connect / read / write / notify (notify is a `cx.subscribe` stream) | `mobiler plugin add bluetooth` |
| 🔑 **oauth** | OAuth 2.0 / OIDC login (system auth browser → redirect) | `mobiler plugin add oauth` |
| 📲 **push** | remote push notifications (APNs / FCM) — **experimental, not yet device-tested** | `mobiler plugin add push` |
| 🔥 **push-firebase-only** | push via Firebase on **both** platforms (one FCM token; alternative to `push`) — **experimental** | `mobiler plugin add push-firebase-only` |
| 💳 **iap** | in-app purchase / subscriptions (StoreKit 2 / Play Billing) — **experimental, not yet device-tested** | `mobiler plugin add iap` |
| 🗺️ **geofence** | background geofence enter/exit + significant-location-change (local notification + buffered event) — **experimental** | `mobiler plugin add geofence` |
| ⏰ **background-fetch** | periodic background wake (BGTaskScheduler / WorkManager) — **experimental** | `mobiler plugin add background-fetch` |
| 📊 **analytics** | product analytics + crash reporting (Firebase Analytics + Crashlytics) — **experimental** | `mobiler plugin add analytics` |

```bash
mobiler plugin list            # see the bundled (free) plugins
mobiler plugin add scanner     # install one into the current app
```

Call a plugin from Rust via the generic escape hatch — `cx.plugin("scanner", "scan", "", then)` →
`PluginResponse { ok, output }`. A plugin is a self-describing package (`mobiler-plugin.toml` +
native sources); `mobiler plugin add` also accepts a **local package directory**, which is how
commercial/licensed plugins (e.g. NFC) are delivered.

## Roadmap

Mobiler is production-bound. On top of the [built-in capabilities](#built-in-capabilities) and
[plugins](#plugins--mobiler-plugin-add) above, these are **planned** (order is demand-driven;
feedback and contributions welcome):

- Animations / view transitions
- On-device hardening of the experimental plugins (push / iap / push-firebase-only / geofence / background-fetch / analytics)

_Recently shipped: **card long-press** (`with_long_press(card, E)` — a press-and-hold action on any
`Card`, alongside its tap; web pointer-hold / iOS `onLongPressGesture` / Android `combinedClickable`),
**FusedLocation** (`mobiler plugin add geolocation-fused` — higher-accuracy device location via Play
Services FusedLocationProvider; a drop-in alternative to `geolocation`), **BLE write + notify** (the
`bluetooth` plugin gained a `write` op + a characteristic-change **notify** stream), **maps** (`Map` — an interactive map with markers + tap events; iOS MapKit / Android MapLibre / web MapLibre-GL, no API key; app-driven center/zoom, taps reported via `input`), **accessibility** (`a11y(child, label)` + `with_a11y_hint`/`with_a11y_role` — name any widget for VoiceOver/TalkBack; iOS accessibilityLabel/traits, Android contentDescription/role, web aria-label/role; + dynamic-type/font-scale honored on all three shells), **analytics + crash reporting** (`mobiler plugin add analytics` — Firebase Analytics + Crashlytics: events, user props, automatic crash capture; **experimental**), **background geofencing + periodic wake** (`mobiler plugin add geofence` / `background-fetch` — native-scheduled monitoring → local notification + buffered event on next foreground; **experimental**), **two-pane master-detail** (`Split` — list + detail side-by-side on tablets/landscape, push-nav on phones), **app files** (`files` plugin — read/write/list, download a URL to disk, export to Files/Downloads), **deep links + app lifecycle** (the built-in `system` stream — `cx.subscribe("system","system","events",…)` delivers inbound deep-link URLs [custom scheme, default = the app's bundle id; a launch link is buffered until the core subscribes; `mobiler.toml` `[deep_links] enabled = false` turns the registration off] and foreground/background events; iOS `.onOpenURL`+scenePhase / Android intent-filter+`onNewIntent`+lifecycle / web URL+`visibilitychange`), **Video v2** (`Video` grew poster + start-offset, sidecar/embedded **captions**, playback **rate** & **volume**, full **transport state** via suffixed `input` ids, a **playlist/queue** with auto-advance, **Picture-in-Picture** [iOS PiP background continuation is a one-line per-app `UIBackgroundModes: [audio]` opt-in], and **hls.js** for web HLS on Chrome/Firefox), rich form fields, the `oauth` plugin (OAuth 2.0 / OIDC login), **locale-aware number / currency / date formatting** (`mobiler_core::format` — Swiss/CHF, de/fr/it, en, Ukrainian/UAH, Serbian/RSD, Polish/PLN, Spanish), a **device-locale getter** (`cx.device_locale`, iOS/Android/web), an **in-app PDF viewer** (`PdfView` — iOS PDFKit / Android PdfRenderer / web `<iframe>`), and a **native → core streaming primitive** (`cx.subscribe`/`unsubscribe` — a source pushes N events over time into `update`; iOS/Android/web, with a built-in `ticker`), a **paged feed list** (`LazyList` — infinite scroll + pull-to-refresh, app-owned loading state), **remote push** (`mobiler plugin add push` — APNs/FCM, device-token registration + an inbound event stream; **experimental**), **in-app purchases** (`mobiler plugin add iap` — StoreKit 2 / Play Billing: products, purchase, restore, a transactions stream; **experimental**), a **Firebase-everywhere push variant** (`mobiler plugin add push-firebase-only` — FCM on both platforms via the Firebase iOS SDK, one token + one backend; **experimental**, alternative to `push`), a controllable **video player** (`Video` — AVPlayer / Media3 ExoPlayer / `<video>`: HLS + MP4, app-driven play/seek + position/ended events), and an embedded **web view** (`WebView` — WKWebView / Android WebView / `<iframe>`; hosts any page or a hosted player embed like Bunny.net, with a `mobiler_core::bunny` URL helper)._

## Repository layout

| Path | What |
|------|------|
| `mobiler/` | The `mobiler` CLI (crate + embedded `templates/` scaffold) |
| `mobiler-ui/` | The fixed UI wire ABI — app-agnostic `Widget` tree + `Action` protocol |
| `mobiler-core/` | The runtime — `MobilerApp` trait, Crux shell adapter, typed widget builders, capabilities |
| `demos/todo/` | Todo / projects showcase (lists, cards, nav, per-project colors, dark mode) |
| `demos/coffee/` | Coffee-shop storefront (network images, hero overlay, product grid) |
| `demos/fullstack-todo/` | One Axum server + shared `domain`, rendered native **and** on web |

> **Monorepo** for now. Each demo under `demos/` is a self-contained project (its own
> workspace, like `mobiler new` produces) — so any can be extracted to its own repo.

## Demos

**Same core, every platform.** The `coffee` storefront — one Rust core, the *same*
`Widget` tree — rendered by the stock Android, iOS, and web shells, no per-platform
UI code:

| Android (Jetpack Compose) | iOS (SwiftUI) | Web (Widget→DOM) |
|:---:|:---:|:---:|
| <img src="demos/coffee/screenshots/storefront.png" width="200" alt="coffee on Android"> | <img src="demos/coffee/screenshots/ios.png" width="200" alt="coffee on iOS"> | <img src="demos/coffee/screenshots/web.png" width="200" alt="coffee on web"> |

And the full-stack demo shows that same core rendered natively **and** as a web app,
both backed by one Axum server:

| Android (Compose) | Web (Widget→DOM) |
|:---:|:---:|
| <img src="demos/fullstack-todo/screenshots/mobile.png" width="200" alt="native"> | <img src="demos/fullstack-todo/screenshots/web.png" width="280" alt="web"> |

See [`demos/fullstack-todo`](demos/fullstack-todo/), [`demos/todo`](demos/todo/), and
[`demos/coffee`](demos/coffee/).

## Theming & UI vocabulary

One core, one `Widget` tree — `with_theme(...)` gives each app its own brand (seed
color, corner radius, font, density), and the widget set covers real product UI: icon
tab bars, a floating action button, cards, star ratings, avatars, horizontal carousels,
segmented controls, search fields, and bottom sheets — plus native capabilities like
`cx.pick_date` / `cx.pick_time`. `with_labels(...)` sets the app's own wording for
shell-drawn text (back buttons, "Load more"/"Refresh", confirm/picker defaults, the
PDF error text and web iframe titles) once, on the scaffold.

A `Theme` can also carry a full **design system**: `palette` (light + dark colour roles — page, cards,
bars, text, outlines, primary, status pairs, focus and selection marks, error text and fills), `font: FontFamily::Custom` with your own display and body
font files (`mobiler.toml` `[fonts]`, synced into every shell by the CLI), and a `type_scale` (size,
weight and font role per text style, including the `display(...)` / `headline(...)` styles).
`with_appearance(Light | Dark | System)` follows the phone's light/dark setting live. Anything you
leave unset keeps the stock look. The launch window and Android 12+ splash follow the phone's
light/dark setting too: describe it once in `mobiler.toml` `[splash]` (background colours and a logo,
see *Launch screen* in the [CLI README](mobiler/README.md)). The launcher icon (`[icon]`) and files bundled for
`image("asset:…")` / `avatar("asset:…")` (`[assets]`) are declared there too (*Launcher icon*, *Bundled files*).

**Fade House** ([`demos/barbershop`](demos/barbershop/)) — a barbershop booking demo: a
brass-on-dark brand, an icon tab bar + FAB, a brand-gradient promo banner, an avatar
rail with ratings, and a tap-to-book bottom sheet with a date → time → confirm flow.

| Home — web | Home — iOS (native) | Booking sheet — web |
|:---:|:---:|:---:|
| <img src="demos/barbershop/screenshots/home.png" width="200" alt="Fade House home on web"> | <img src="demos/barbershop/screenshots/ios-home.png" width="200" alt="Fade House home on iOS"> | <img src="demos/barbershop/screenshots/booking-sheet.png" width="200" alt="Fade House booking sheet"> |

The *same* stock shells, re-themed — coffee with a terracotta brand, todo with indigo —
no shell code changed, just a `Theme` value:

| coffee (terracotta) | todo (indigo) |
|:---:|:---:|
| <img src="demos/coffee/screenshots/terracotta.png" width="200" alt="coffee themed terracotta"> | <img src="demos/todo/screenshots/indigo.png" width="200" alt="todo themed indigo"> |

## Quick start

You'll need the Rust toolchain (with Android targets), the Android SDK/NDK, and an
emulator or device.

```bash
cargo install mobiler        # or, from this repo: cargo build -p mobiler
mobiler doctor               # check your host has everything
mobiler new myapp            # scaffold an app (Rust core + generic native shells)
cd myapp
mobiler dev                  # build core → generate types → build APK → install + launch
#   mobiler dev --device <serial>   # pick one when several devices are connected (or ANDROID_SERIAL)
#   mobiler watch            # …and rebuild on every change
```

Edit `shared/src/app.rs` (your `MobilerApp`) and re-run `mobiler dev`.

**Building with a coding agent?** Add `--agentic` to `mobiler new` to drop a `CLAUDE.md` guide
into the scaffold so e.g. Claude Code writes idiomatic Mobiler. Bare `--agentic` assumes a
mobile app talking to any API or storing data on-device; tailor it with `--agentic shared-ui`
(same UI on mobile + web) or `--agentic api` (reusable core + JSON API backend).

On a Mac, the scaffold also includes an iOS shell — `bash iOS/build-ios.sh` builds
it for the simulator (needs Xcode + [XcodeGen](https://github.com/yonaskolb/XcodeGen);
no Apple account or signing required).

## App display name — `mobiler display-name`

The project name you pass to `mobiler new` becomes an identifier (Gradle root project, Xcode target,
theme) and, by default, the name users see. To set the visible name without touching identifiers:

```bash
mobiler new mobile-scaffold --display-name "Appointments Admin"   # at scaffold time
mobiler display-name "Appointments Admin"                         # or later, from the app root
mobiler display-name                                              # print the current value
```

It writes Android `app_name` (launcher label, and the name in system dialogs such as *"Allow … to
send you notifications?"*) and iOS `CFBundleDisplayName` (under `info.properties` in
`iOS/project.yml`; XcodeGen regenerates Info.plist from there). Special characters are escaped for
each platform, and `mobiler upgrade` preserves the value.

## Upgrading an app — `mobiler upgrade`

The generic native shells (the `Widget`-tree interpreter on each platform) are scaffolded
into your project, so a new framework version's shell improvements don't arrive by bumping a
dependency. `mobiler upgrade` pulls them in, from the app root:

```bash
cargo install mobiler   # get the newer CLI first
cd myapp
mobiler upgrade         # 3-way merge; review results as *.mobiler-new
mobiler upgrade --apply # …or write the merged shells in place (old versions go to .mobiler/backup/)
mobiler upgrade --resolved path/to/File.kt  # a conflict you resolved, or an offer you decline
```

**True 3-way merge.** `mobiler new` snapshots the pristine shells into `.mobiler/base/` (the merge
*ancestor*), so `upgrade` can reconcile three versions per file — the ancestor, your current file,
and the new template — exactly like `git merge`. Framework improvements apply **and** your edits and
plugin injections are preserved; only genuinely overlapping changes become a conflict, written as
`<file>.mobiler-new` with `<<<<<<<`/`>>>>>>>` markers (never auto-applied). It **never** touches your
Rust app code (`shared/src/`).

Without `--apply`, nothing your build reads changes, apart from creating missing app-owned seed files. Clean
merges, new files and conflicts are offered as `<file>.mobiler-new`, and the dependency edits are reported, not
made. `--apply` writes clean merges and new files
in place, after saving the old file under `.mobiler/backup/`, and moves the framework's own dependency lines
(ADR-0055, ADR-0066): `crux_core` in `Cargo.toml`; `mobiler-core`, the `codegen` feature and its `cargo_metadata` / `camino`
dependencies in `shared/Cargo.toml`. A line in a form it doesn't recognise, a framework pin in another crate of your
app (a web client's `mobiler-web` is checked against mobiler-web's own current version), or a `facet` dependency of
your own is left alone and listed as a hand edit. That includes crates outside the
app folder that it builds through `path` dependencies (an app core kept in your repository's main workspace, and that
workspace's `[workspace.dependencies]`): upgrade reads them and lists their pins, but never edits outside the app
(ADR-0056), so bump those by hand. Upgrade never moves a pin down: a `mobiler-core` or `mobiler-web` pin already at or
above its target is left alone, and a `crux_core` ahead of the version mobiler-core builds with is listed as a hand
edit (ADR-0066). It never applies a conflict. If a build still fails with trait errors after an
upgrade, `mobiler doctor` (and the failed `mobiler dev` / `build` itself) says when `Cargo.lock` holds two versions of
`crux_core` or `mobiler-core`, and which crate pulls the old one.

Everything left for review is recorded in `.mobiler/pending/`. Every `mobiler upgrade` ends with a warning listing
those files and what to do with each. A review copy you put in place as it is gets
confirmed by the next run (`✓ resolved`). A conflict is settled only when you say so: resolve its review copy, which
can mean keeping your own side, put the result in place, then run `mobiler upgrade --resolved <file>`. From then on
it stays resolved, and later upgrades merge only newer changes. The same command declines an offered change to a file
you have, and keeps your version. Any other edit doesn't settle anything, for example
from `mobiler plugin add`: the offered change is still merged in, or reported as a conflict.

Commit `.mobiler/` so the baseline, the version stamp and the pending reviews travel with the repo. The template's
`.gitignore` skips `.mobiler/backup/` and `.mobiler/new/`. Review copies of Android resource files, clean or conflicted, go under `.mobiler/new/`
instead of next to the file: a stray file in `res/` breaks the Android build. The upgrade report prints
each copy's path. Apps scaffolded before baselines
existed fall back to a conservative reconcile and get a baseline written for next time. A few
app-owned files the template provides defaults for (the launch window colours) are created when
missing and never changed by `upgrade` after that; `mobiler.toml` `[splash]` writes them while they are
stock or its own. An app made before CLI 0.75 runs `mobiler upgrade --apply` once to get the markers `[assets]`
fills in `build.gradle.kts` and `project.yml` (and the launcher XMLs `[icon]` writes, which are created when missing too).

### Breaking changes in your app code

`mobiler upgrade` never edits your Rust code, so API changes show up as compile errors there:

- **Breaking in mobiler-ui 0.29 / mobiler-core 0.40:** `Theme` gained `palette` (and further
  design-release fields follow). Code that lists every field in a `Theme { … }` literal no longer
  compiles. Write `Theme { seed, ..Default::default() }` and set only what you need.
- **Breaking in mobiler-ui 0.30 / mobiler-core 0.41:** `ColorRoles` gained `selection`, `error`,
  `error_fill` and `on_error_fill`. A full `ColorRoles { … }` literal needs `..Default::default()`.
- **Breaking in mobiler-ui 0.31 / mobiler-core 0.44:** `Tab` gained `badge: Option<TabBadge>`. A
  `Tab { … }` literal needs `badge: None`. `tab` and `tab_icon` are unaffected.
- **Breaking in mobiler-ui 0.32 / mobiler-core 0.47 / mobiler-web 0.47:** crux 0.20. Your workspace's
  `crux_core` pin and the codegen's bindgen must move with it; CLI 0.70's `mobiler upgrade --apply` does both.
- **Breaking in mobiler-ui 0.33 / mobiler-core 0.48 / mobiler-web 0.48:** `Scaffold` gained
  `ios_glass_tabs` (set it with `with_ios_glass_tabs`), `Icon` gained `Ledger`, `Chart`, `Wallet`,
  `CreditCard`, `Lock`, `Download`, `Upload` and `Globe`, and `ColorRoles` gained `outlined_fill`,
  `outlined_border`, `segment_selected` and `on_segment_selected`. Full `Scaffold` / `ColorRoles` literals
  and exhaustive matches need them; builders and `..` are unaffected. Run `mobiler upgrade --apply` (CLI
  0.72) so the shells draw them.

## License

Dual-licensed under either of [MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE), at
your option.
