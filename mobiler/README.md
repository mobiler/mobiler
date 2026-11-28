# mobiler

> **Build mobile apps in Rust — the logic *and* the UI — once, rendered to real native widgets on Android, iOS, and the web.**

**Status: experimental.** One Rust core drives three generic shells — Android
(Jetpack Compose / Material 3), iOS (SwiftUI), and the web (Leptos/WASM) — with no
per-app native code.

<img src="https://raw.githubusercontent.com/mobiler/mobiler/main/demos/coffee/screenshots/parity.png" alt="The same coffee storefront on Android, iOS, and the web" width="780">

*The `coffee` demo: one Rust core, the same `Widget` tree, rendered by the stock
Android, iOS, and web shells — no per-platform UI code.*

`mobiler` is the CLI that scaffolds and drives apps built on
[Crux](https://github.com/redbadger/crux): a Rust core owns all state and logic, and
its `view` returns a `Widget` tree that thin, **app-agnostic** shells render into real
native widgets. Each shell is generic — built once from a fixed wire ABI and reused for
every app — so you write the app once, in Rust, and it runs natively everywhere.

The `Widget` set spans layout (incl. paged lazy lists), inputs, navigation (tabs/FAB/sheets,
tablet-adaptive **master-detail**), media — images, a controllable **video player**, an embedded
**web view**, an in-app **PDF viewer**, and an interactive **map** (MapKit / MapLibre, no API key) —
feedback, an inline calendar, **data-viz charts** (eight `Chart` styles: bar, line, stacked,
100%-stacked, pie, donut, fitness-style progress rings, radial gauge — plus a variable-width
coverage-gap `RegionChart`), and an **accessibility** wrapper (screen-reader label/hint/role on any widget).

## Install

```bash
cargo install mobiler
```

Run `mobiler doctor` to check your host. You'll want the Rust toolchain, the Android
SDK/NDK, and an emulator or device; iOS builds need a Mac with Xcode.

## Usage

```bash
mobiler doctor          # check the host has everything needed
mobiler new myapp       # scaffold a new app (Rust core + generic Android & iOS shells)
cd myapp
mobiler dev             # build core → generate types → build APK → install + launch
mobiler dev --device <serial>   # pick a device when several are connected (or set ANDROID_SERIAL)
mobiler watch           # …same, re-running on every change
mobiler build ios       # build the iOS app (on a Mac)
mobiler plugin list     # list the bundled capability plugins
mobiler plugin add scanner   # install a plugin into the app
mobiler upgrade         # pull the latest generic shells + mobiler-core into an existing app
mobiler display-name "Appointments Admin"   # set the name users see (omit the name to print it)
mobiler fonts sync      # copy mobiler.toml [fonts] into the shells (build/dev/watch do it too)
mobiler icon sync       # generate the launcher icon from mobiler.toml [icon] (build/dev/watch do it too)
mobiler assets sync     # point the shells at the mobiler.toml [assets] folder (build/dev/watch do it too)
mobiler deep-links sync # apply mobiler.toml [deep_links] to the shells (build/dev/watch do it too)
mobiler local-network sync # apply mobiler.toml [ios] local_network to iOS (build/dev do it too)
mobiler exact-alarms sync  # apply mobiler.toml [notifications] exact_alarms to Android (build/dev do it too)
```

**Application id.** `mobiler dev` and `watch` take the id from what gradle built
(`Android/app/build/outputs/apk/debug/output-metadata.json`), and launch the activity the device
resolves for the launcher (your `MainActivity` when there are several); `mobiler build android`
prints it. So `build.gradle.kts` may compute `applicationId` (one store id per backend, a suffix)
and leave `namespace` as it is: no literal `applicationId = "…"` line is needed.

**App display name.** `mobiler new myapp` derives the identifier `Myapp` (Gradle root, Xcode target,
theme) and uses it as the visible name too. `mobiler new myapp --display-name "My App"` or, later,
`mobiler display-name "My App"` sets only what users see: Android `app_name` (the launcher label and
system dialogs such as the notification-permission prompt) and iOS `CFBundleDisplayName` (in
`iOS/project.yml`, which XcodeGen turns into the Info.plist). Identifiers stay unchanged, and
`mobiler upgrade` keeps the value.

**Custom fonts — `mobiler.toml` `[fonts]`.** List a display family (titles, subtitles, the top-bar and
sheet titles) and a body family (everything else) as TrueType/OpenType files, and set
`Theme { font: FontFamily::Custom, .. }`:

```toml
# mobiler.toml (app root)
[fonts]
display = { family = "Space Grotesk", files = ["assets/fonts/SpaceGrotesk-Regular.ttf", "assets/fonts/SpaceGrotesk-SemiBold.ttf"] }
body    = { family = "Roboto", files = ["assets/fonts/Roboto-Regular.ttf", "assets/fonts/Roboto-Medium.ttf"] }
```

`mobiler build`, `dev` and `watch` sync them first (or run `mobiler fonts sync`): the files are copied
into Android `res/font/`, iOS `Sources/Fonts/` (with `UIAppFonts` and the family names in
`iOS/project.yml`) and, if the app has `web/index.html`, `web/fonts/` with generated `@font-face` rules.
Commit the copies so plain Gradle/Xcode/trunk builds work too. Each file's weight and family come from
the font itself. A missing, unreadable or woff/woff2 file is skipped with a warning (the build never
fails), and a role without usable files falls back to the system font. Text-size accessibility scaling
still applies.

## Upgrading an existing app

New framework versions improve the generic native shells (the `Widget`-tree interpreter on
each platform). Because those shells are scaffolded into your project, `mobiler upgrade` pulls
the updates in for you, from the app root:

```bash
cargo install mobiler   # get the new CLI first
cd myapp
mobiler upgrade         # 3-way merge; review results as *.mobiler-new
mobiler upgrade --apply # …or write the merged shells in place (old versions go to .mobiler/backup/)
mobiler upgrade --resolved path/to/File.kt  # a conflict you resolved, or an offer you decline
```

It does a **true 3-way merge**. `mobiler new` snapshots the pristine shells into `.mobiler/base/`
(the merge *ancestor*), so `upgrade` reconciles the ancestor, your current file, and the new
template per file — like `git merge`. Framework improvements apply **and** your edits + plugin
injections survive; only overlapping changes become a conflict (written as `<file>.mobiler-new`
with `<<<<<<<`/`>>>>>>>` markers, never auto-applied). It never touches your Rust app code (`shared/src/`).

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

Commit `.mobiler/` (the baseline, the version stamp and pending reviews), except `.mobiler/backup/` and `.mobiler/new/`,
which the template's `.gitignore` skips.
Review copies of Android resource files, clean or conflicted, go under `.mobiler/new/` instead of next to
the file (a stray file in `res/` breaks the build); the report prints each copy's path. Apps scaffolded before baselines existed fall back to a conservative
reconcile and get a baseline for next time. App-owned files the template provides defaults for (the
launch window colours, below) are created when missing and never changed after that.

## Android versions

Apps run on **Android 8.0 (API 26) and newer** (ADR-0039). Everything works on every supported
version; where Android itself only has a feature on newer versions, older phones get this:

| Feature | Android 8.0+ | Only on newer Android |
|---|---|---|
| Back button / gesture | Works everywhere (Compose `BackHandler`) | The predictive-back animation isn't enabled by the shell on any version |
| App language | Set by the app itself (`ShellLabels`, your own strings) on every version | Android's per-app language setting (13+) isn't used |
| Photo picker (`cx.pick_photo`) | The system file picker | The system photo picker (Android 11+ with current updates) |
| Photo options (`cx.pick_photo_with` / `capture_photo_with`) | JPEG, PNG and WebP are decoded; a HEIC photo answers `unsupported_image` | HEIC decoded (9+); lossy WebP written as `WEBP_LOSSY` (11+) |
| Sensitive copy (`cx.copy_sensitive`, `CopyOptions`) | The clip carries the sensitive key, which asks keyboards not to keep it (some, e.g. Gboard, honour it); expiry is best effort everywhere and clears only a clip that is still this copy; on 8–9 it clears on time from the background | The clipboard preview shows dots instead of the text (13+); from 10+ an expiry passed in the background clears once the app is back in front |
| Notification permission (push, notifications, geofence) | No prompt: notifications need no runtime grant | The runtime prompt (13+) |
| `biometric` | Any enrolled biometric, or the device PIN/pattern, on 8–10 | Strong biometrics or the device credential (11+) |
| `bluetooth` | The legacy `BLUETOOTH` / `BLUETOOTH_ADMIN` permissions (declared up to 11) | `BLUETOOTH_SCAN` / `BLUETOOTH_CONNECT` (12+) |
| `geolocation` | The last known location, which can be empty without a recent fix | A fresh current location (11+) |
| `Video` picture-in-picture | Not available | Auto-entering PiP (12+) |
| `sqlite` | The phone's own SQLite: 3.18 on Android 8.0, 3.19 on 8.1, 3.22 on 9–10, 3.28 on 11 | Newer SQL (e.g. UPSERT needs 3.24, `RETURNING` 3.35): use `INSERT OR REPLACE` and friends to stay portable |

## Launch screen — `mobiler.toml` `[splash]`

Before an app draws its first frame, the phone shows a launch screen: Android's launch window (and, on
Android 12+, the system splash), iOS's launch screen, and the web page before the app loads. Describe it
once in `mobiler.toml`:

```toml
[splash]
background      = "#FFFBFE"                      # light; #RRGGBB or #AARRGGBB
background_dark = "#1C1B1F"                      # optional; default = background
logo            = "assets/splash/logo.png"       # optional; a PNG, transparent background
logo_dark       = "assets/splash/logo-dark.png"  # optional; default = logo
logo_size       = 120                            # optional; dp/pt, 24-288, default 120
```

`mobiler build`, `mobiler dev` and `mobiler watch` sync it into the shells. `mobiler splash sync` does it
on demand and prints what it wrote. A problem never fails a build: a bad colour or an unreadable logo
prints a warning and leaves the last synced files unchanged.

- **Colours** follow the phone's light/dark setting. A launch screen can't be translucent, so an alpha
  below `FF` is used as opaque, with a warning.
- **The logo** is fitted inside a `logo_size` square, keeping its proportions. The CLI resizes it (4× on
  Android, 3× on iOS, 2× on the web) and never scales it up: a smaller source is used at its own size,
  with a warning.
- **Android 8–11** show the logo centred on the background.
- **Android 12+:** the system splash shows the logo in the icon area, at its own size. Android masks
  that area to a circle, so a logo larger than about 136 dp shows smaller there.
- **iOS** shows the logo as the launch screen image. iOS draws it at its own size, so give a logo at
  least 3× `logo_size` in pixels. An app made before CLI 0.65 gets the marker this needs with
  `mobiler upgrade --apply`; until then only the colours apply on iOS.
- **The web** (when the app has `web/index.html`) shows the colours and the logo until the app's first
  render. A web-only workflow (`trunk serve`)
  doesn't run the sync: run `mobiler splash sync` after changing `[splash]`.

| What the sync writes | |
|---|---|
| Android | `res/values{,-night}/mobiler_splash.xml`, `res/drawable/mobiler_launch.xml`, `res/drawable-{,night-}xxxhdpi/mobiler_splash_logo.png`, `res/drawable/mobiler_splash_logo_icon.xml`, a marked block in `res/values{,-night}-v31/mobiler_themes.xml` |
| iOS | `MobilerSplashBackground.colorset`, `MobilerSplashLogo.imageset`, a marked block under `UILaunchScreen` in `project.yml` |
| web | a marked block in `web/index.html`, `web/splash/` |
| bookkeeping | `.mobiler/splash.json` (commit it) |

**Your edits are safe.** The colour and launch files belong to your app: `mobiler upgrade` creates them
when missing and never changes them. The sync rewrites one only while it is the template's stock version
or carries the sync's own "generated from mobiler.toml [splash]" header. If you edit one by hand, the sync
leaves it alone and warns; delete the file to hand it back.

**Removing `[splash]`** removes the logo files and blocks and puts the launch drawable back to colour
only. Only the sync's own two logos are ever removed from `web/splash/`. The colours stay as last synced, and
their files say they are the app's own again.

Without `[splash]`, the colours are yours to edit directly in the files above. To open in the app's own
light/dark choice from the first frame, keep that choice in your `cx.save` state. Your own Android theme
items go in `res/values/themes.xml`; they apply in light and dark mode and on every Android version.

## Launcher icon — `mobiler.toml` `[icon]`

Declare the app's icon once, from one transparent foreground PNG and a background colour; the CLI makes
every size for Android, iOS and the web:

```toml
[icon]
foreground = "brand/icon-foreground.png"   # PNG, square, 1024-16384 px, transparent background
background = "#0E9F8E"                     # #RRGGBB
monochrome = "brand/icon-mono.png"         # optional; the Android 13+ themed-icon layer, same size rules
padding    = 18                            # optional; 0-40, default 18: % of the icon kept clear on each side
```

`mobiler build`, `dev` and `watch` sync it; `mobiler icon sync` does it on demand and prints what it
wrote. A problem (a bad colour, a PNG that is not square or too small, an unknown key) prints a warning
and writes nothing, and never fails a build.

- **Android:** an adaptive icon (background colour, foreground layer, and a themed layer for Android 13+:
  your `monochrome` image, or else the foreground itself) plus the legacy launcher images for older phones.
- **iOS:** the single 1024 px `AppIcon` image, opaque, as the App Store requires.
- **The web** (when the app has `web/index.html`): a favicon and an apple-touch-icon, and a marked block
  in `index.html`.
- **The Android 12+ splash** shows the launcher icon when `[splash]` has no `logo`.
- iOS 18's dark and tinted icon variants are not generated yet.

**Keep the icon sources outside the assets folder** (e.g. `brand/`): everything under `[assets] dir` is
bundled into the app, so a source there ships twice, and the CLI warns.

**A hand-made icon is left alone.** The sync writes a file only while it is missing, the template's own, or
one it wrote itself (it remembers those in `.mobiler/icon.json`: **commit it**). If a launcher file has
been edited by hand, that platform's icon is skipped with a warning naming the file ("... edited by hand
(not the template's and not [icon]'s) — the Android icon is not synced"); delete or restore the file to
let `[icon]` manage it. The same happens when the app has its own icon **beside** the sync's files: an
`ic_launcher.png` (or other extension) where the sync would write `ic_launcher.webp` (Gradle refuses two
files for one resource), any `mipmap-anydpi-v26/ic_launcher*.xml` (Android Studio's layout, which wins on
every device, so `[icon]`'s would never show), or an iOS `AppIcon.appiconset/Contents.json` that doesn't
list `icon-1024.png`. Remove those (or list `icon-1024.png`) to let `[icon]` manage that platform.
**Removing `[icon]`** puts the template's icon back wherever the sync still owns
the file.

## Bundled files — `mobiler.toml` `[assets]`

Images that ship inside the app and load offline live in one folder, shown with an `asset:` source:

```toml
[assets]
dir = "assets"     # optional; this is the default
```

Put files in `assets/` and show them with `image("asset:logo.png", ...)`, `avatar("asset:people/ann.jpg")`
or a video `poster`. Those three accept `asset:`; names are **case-sensitive** (`Logo.png` is not
`logo.png`), the path is relative to `dir`, and `..` or a leading `/` never resolve. A missing file renders
as a failed load. The core passes the string through unchanged.

The sync points each build at the folder (a Gradle copy task, an XcodeGen folder reference, a trunk
`copy-dir`); it never copies files into the shells and never writes under `dir`. A file you add or change
is picked up by the next build, with no sync step. `mobiler assets sync` re-applies the pointers and
reports problems.

- **The folder ships whole.** Put in it only the files the app shows at runtime: every byte grows the
  download and the installed app (mind the store size limits).
- **`dir` must be a folder of your own.** Any name starting with a path the CLI writes is refused: `Android`,
  `iOS`, `web`, `shared`, `.mobiler`, `target`, `mobiler.toml` and the other top-level template entries
  (compared ignoring case). It must be relative, inside the app, with no `..`, no hidden folder (a segment
  starting with `.`, such as `.git`), no symlinked part, and only letters, digits, space (not at the ends),
  `-`, `_`, `.` and `+` in each segment.
- **Warnings** (the sync goes on): a `[fonts]`, `[splash]` or `[icon]` source file under `dir` (it would
  ship in the app too), a symlink inside `dir` (the builds follow it and ship its target), a `dir` that
  doesn't exist yet. `mobiler doctor` repeats them.
- **A `dir` that doesn't exist yet** (or an empty folder git didn't check out) gets only the Android copy
  task: the web and iOS builds fail on a missing folder, so their blocks stay empty until it exists, and
  `asset:` images show as failed loads there. Create the folder, then build or run `mobiler assets sync`.
- **Apps made before CLI 0.75** need `mobiler upgrade --apply` once: it adds the markers in
  `Android/app/build.gradle.kts` and `iOS/project.yml` that the sync fills. Without them the sync warns
  and edits nothing.
- **Removing `[assets]`** empties the blocks and leaves your folder alone.

## Deep links — `mobiler.toml` `[deep_links]`

A new app registers its custom URL scheme (the bundle id, e.g. `dev.example.myapp://…`), so a link or
another app can open it. The link reaches your core on the built-in `system` stream when you subscribe
to it. An app that doesn't use deep links can turn the registration off:

```toml
[deep_links]
enabled = false
```

`mobiler build`, `mobiler dev` and `mobiler watch` apply it, and `mobiler deep-links sync` does it on its
own. `enabled = false` comments out the Android intent filter in `AndroidManifest.xml` and the
`CFBundleURLTypes` in `iOS/project.yml`, between their `mobiler:deep-links` markers. `enabled = true`
uncomments them. The CLI never writes the scheme itself, so a scheme you changed by hand survives turning
it off and on again. Without `[deep_links]` the CLI leaves these lines alone.

- **Commit the two synced files** with `mobiler.toml`. A build that doesn't go through `mobiler build`
  or `dev` (Android Studio, Xcode, `iOS/build-ios.sh` or `Android/build-android.sh` on a CI worker) uses
  them as they are. On iOS the change reaches `Info.plist` when `xcodegen generate` runs.
- **All or nothing.** If the switch can't be applied to both files (an app made before CLI 0.67 has no
  markers yet: run `mobiler upgrade --apply`), nothing is written. `mobiler build` and `dev` warn;
  `mobiler deep-links sync` fails with a non-zero exit, so a CI step can check it.
- **The `oauth` plugin keeps the scheme open on Android.** Its redirect activity registers the same
  scheme outside the markers, so with oauth installed the app can still be opened by that scheme. The
  sync warns when it sees such a filter.
- Lifecycle events still arrive on the `system` stream, and the web shell is unaffected.
- Android still hands the core the URL of an intent sent straight to the app's activity by name. A
  page or another app can't open the app by scheme any more, but an app that names your activity
  can. Your core sees it only if it subscribes to `system`, and only routes it if your code does.
- Between the markers, `<!-- off: … -->` and `# off: …` are the switch's own: `enabled = true` uncomments
  any line written that way.


## Local network on iOS — `mobiler.toml` `[ios]`

An app that talks to a server on the same machine or network over plain HTTP (a dev server at
`http://localhost:3000`, a device on the LAN) needs iOS to allow it:

```toml
[ios]
local_network = true
```

`mobiler build`, `mobiler dev` and `mobiler local-network sync` switch on `NSAppTransportSecurity` → `NSAllowsLocalNetworking` in
`iOS/project.yml`, between its `mobiler:local-network` markers (ADR-0064). It allows local addresses only
(`localhost`, `.local` names; a LAN IP on a device also needs iOS's Local Network permission), never plain HTTP to
the internet. Android needs nothing: its debug
build already allows the dev hosts. Commit the synced `project.yml` with `mobiler.toml`; an app made before
CLI 0.73 runs `mobiler upgrade --apply` first to get the markers. If `project.yml` already has its own
`NSAppTransportSecurity` outside the markers (in any target: the check reads the whole file), the sync refuses
rather than write a second one: add `NSAllowsLocalNetworking: true` to your key by hand instead.

## Exact reminder timing on Android — `mobiler.toml` `[notifications]`

The `notifications` plugin arms reminders inexact on Android unless one asks for `"precision": "exact"` and the
app may schedule exact alarms. To let it, declare the permission:

```toml
[notifications]
exact_alarms = true
```

`mobiler build`, `mobiler dev` and `mobiler exact-alarms sync` switch on `SCHEDULE_EXACT_ALARM` in
`Android/app/src/main/AndroidManifest.xml`, between its `mobiler:exact-alarms` markers (ADR-0075); `false` or no
key switches it off. On Android 14+ the user still grants it in Settings ("Alarms & reminders"); the plugin's
`exactAlarmStatus` and `openSettings` `{"page":"exact_alarms"}` help with that, and each `schedule` with a
`precision` replies the timing it got. An app made before CLI 0.77 runs `mobiler upgrade --apply` first to get the
markers. `USE_EXACT_ALARM` is not offered (Google Play allows it only for alarm-clock and calendar apps). See the
[notifications plugin README](plugins/notifications/README.md#exact-timing-android).

## Debugging a text field on Android

If a `text_field` / `search_field` shows text you didn't expect, turn on the field log in a **debug
build**, restart the app, and reproduce. A release build never logs, whatever the device's settings
([ADR-0040](https://github.com/mobiler/mobiler/blob/main/docs/adr/ADR-0040-field-log-debug-only-never-secure.md)).

```bash
adb shell setprop log.tag.MobilerField DEBUG         # off again: … MobilerField INFO
adb shell setprop log.tag.MobilerFieldValues DEBUG   # optional: raw text instead of length + hash
adb logcat -s MobilerField
```

Each keystroke logs the edit the field received, each render logs the value the app sent, and an
`adopt` line marks the field taking the app's value. Values show as `<len=N #hash>`, enough to tell
which value was adopted over which; with `MobilerFieldValues` on they show as text. A `secure_field`
only ever shows `<secure len=N>`.

When scripting input with `adb shell input text`, wait until the keyboard is shown
(`adb shell dumpsys input_method | grep mInputShown=true`) before typing: a key injected while the keyboard is still starting can be delivered twice.

## Plugins

Advanced native capabilities install as **droppable plugins** — one command, no framework code or
ABI change. Bundled free plugins:

| Plugin | Capability |
|---|---|
| 🔎 `scanner` | barcode / QR scanning |
| 🔐 `biometric` | Face ID / fingerprint auth |
| 🗝️ `securestore` | encrypted key/value (Keychain / Keystore) |
| 🔌 `websocket` | persistent real-time connection (streaming, via `cx.subscribe`) |
| ⇅ `transfer` | streaming file upload/download — progress + cancel, multipart/form-data (`cx.upload`/`cx.download`) |
| 🔔 `notifications` | local scheduled notifications (reminders): wall-clock times, snooze/open actions, payload, events stream |
| 🔋 `battery` | device battery level (sample) |
| 📶 `connectivity` | network status (online/wifi/cellular/offline) |
| 📄 `filepicker` | system document picker → file URI |
| 📍 `geolocation` | device location → `lat,lng` (framework LocationManager, no deps) |
| 🛰️ `geolocation-fused` | device location via Play Services FusedLocationProvider (higher accuracy; alt to `geolocation`) |
| 📇 `contacts` | system contact picker → `name|phone` |
| 📅 `calendar` | add an event (system editor) |
| 🎙️ `audio` | record (mic) + play |
| 📐 `sensors` | accelerometer / gyroscope → `x,y,z` |
| ✉️ `composer` | email / SMS / phone call via the system apps |
| 🗣️ `tts` | text-to-speech (speak a string aloud) |
| ⭐ `review` | in-app App Store / Play review prompt |
| ☑️ `picker` | native single-choice picker (a list of options, one chosen) |
| 📤 `sharefile` | share a file / image (also straight from an https URL, with a text) via the share sheet |
| 🖼️ `saveimage` | save an image to Photos / the gallery |
| 📁 `files` | read/write/list app files, download a URL, export to Files/Downloads |
| 🎬 `video` | record a video → local URI |
| 🎤 `speech` | speech-to-text (dictation) |
| 🗃️ `sqlite` | on-device SQLite (exec / query → JSON; calls run one at a time, in order) |
| 🔵 `bluetooth` | BLE scan / connect / read / write / notify (notify is a `cx.subscribe` stream) |
| 🔑 `oauth` | OAuth 2.0 / OIDC login (system auth browser → redirect) |
| 📲 `push` | remote push notifications (APNs / FCM) — **experimental, not yet device-tested** |
| 🔥 `push-firebase-only` | push via Firebase on both platforms (one FCM token; alternative to `push`) — **experimental** |
| 💳 `iap` | in-app purchase / subscriptions (StoreKit 2 / Play Billing) — **experimental, not yet device-tested** |
| 🗺️ `geofence` | background geofence enter/exit + significant-location-change — **experimental** |
| ⏰ `background-fetch` | periodic background wake (BGTaskScheduler / WorkManager) — **experimental** |
| 📊 `analytics` | product analytics + crash reporting (Firebase Analytics + Crashlytics) — **experimental** |

```bash
mobiler plugin list
mobiler plugin add scanner
```

`mobiler plugin add` also takes a local package directory (`mobiler-plugin.toml` + native sources),
which is how commercial/licensed plugins ship. Call one from Rust via `cx.plugin("<name>", "<op>",
input, then)`.

**Sharing and saving an image.** `sharefile` and `saveimage` take a URL the shell fetches itself, so an app
needn't download first:

```rust
let qr = r#"{"source":"https://example.com/qr.png","name":"qr.png","text":"Book with us"}"#;
cx.plugin("sharefile", "file", qr, |r| Msg::Shared(r.ok, r.as_text().unwrap_or_default().to_string()));
cx.plugin("saveimage", "save", r#"{"source":"https://example.com/qr.png","name":"qr.png"}"#,
          |r| Msg::Saved(r.ok, r.as_text().unwrap_or_default().to_string()));
```

`source` is an https URL (up to 50 MB, optional `"headers": {"Authorization": "…"}`), a `file://` URI, an
absolute path, a path relative to the app's files folder (the `files` plugin's paths), or, for `sharefile`,
a `content://` URI. `sharefile` still takes a bare URI as before. On success the reply is `shared`, `saved`
or (on the web) `downloaded`; on failure it is a code, optionally followed by `: <detail>`: `denied`,
`cancelled`, `not_an_image`, `fetch_failed`, `too_large`, `not_found`, `insecure_source` (`http://`),
`unsupported_source`, `bad_input`, `no_activity`, `provider_missing`, `unavailable` or `failed` (ADR-0068).
Match the part before the first `:`, and treat an unknown code as `failed`. `saveimage` saves PNG, JPEG,
GIF and WebP unchanged; iOS asks for add-only Photos access, Android 8–9 asks for storage access, Android
10+ needs no permission. On the web both fetch the source first, so a cross-origin URL needs CORS
(ADR-0067). **Existing apps:** run `mobiler upgrade` (it adds the `share/` path the Android share needs)
and `mobiler plugin add sharefile` again to refresh the plugin.

### Agent-ready scaffolds: `--agentic`

`mobiler new --agentic [<flavor>]` also writes a `CLAUDE.md` into the project so a coding
agent (e.g. Claude Code) builds idiomatically against Mobiler — it captures the `MobilerApp`
model, the widget-builder vocabulary, the capabilities, and the conventions. An optional
flavor tailors the guide to your architecture:

| Command | The `CLAUDE.md` describes… |
|---|---|
| `mobiler new app --agentic` | a **mobile** app, backend-agnostic — talk to any HTTP API via `cx`, or store data on-device (no web, no assumed server) |
| `… --agentic shared-ui` | the above **plus the same UI on web** (one core rendered on mobile **and** web) |
| `… --agentic api` | the above **plus a reusable core + JSON API** backend (Axum/SQLx; optional separate web UI) |

Without `--agentic`, no `CLAUDE.md` is written.

Your app lives in `shared/src/app.rs` as a `MobilerApp` — typed `Msg` events, a
`Model`, and a `view` built from widget builders:

```rust
fn view(&self, model: &Model) -> Widget {
    column(vec![
        title("Counter"),
        text(format!("count: {}", model.count)),
        button("Increment", ButtonStyle::Filled, Msg::Increment),
    ])
}
```

The same core also runs on the web with the
[`mobiler-web`](https://crates.io/crates/mobiler-web) shell — one line plus
[Trunk](https://trunkrs.dev).

Device APIs are async **capabilities** via `cx`, fulfilled by the generic shell on
every platform — adding one is a shell-registry entry, never an ABI change. Built in:

<!-- capabilities:start format=inline (generated from capabilities.json — run `cargo run -p xtask -- gen-readme`) -->
HTTP, storage, clipboard, share, browser, toast, snackbar, device info, the app's version/build, the OS light/dark setting, haptics, a confirm dialog, the photo picker, camera capture, the current time, the date picker, and the time picker.
<!-- capabilities:end -->

A copy can be marked sensitive, expire, or stay on the device: `cx.copy_with(text, CopyOptions, then)`,
or the preset `cx.copy_sensitive(secret, then)` (ADR-0052). It needs the updated shells: in an existing app, run
`mobiler upgrade --apply`. Until then it answers `ok: false` and copies nothing; never fall back to `cx.copy`.
On `ok: true`, `CopyApplied::from_response(&resp)` says what this platform applied (ADR-0053): the web applies none of
the options, and `None` (a shell from CLI 0.68) means unknown, never protected.

Navigation is a core-owned `Nav` stack; dark mode and theming are data in
the `Widget` tree. A `Scaffold` can carry a `Theme` — brand color, corner
radius, density, and font — that every native shell (iOS, Android, web)
applies; `theme: None` keeps the default look. `Density::Large` gives busy hands bigger controls
(56-unit buttons and segmented controls, 48-unit chips and calendar day cells, larger control labels)
while body text follows the system font scale. Buttons take a `Tonal` style, a `tone` (e.g.
`Tone::Danger`), a leading icon, and full width via `button_with(label, style, on_press, ButtonOpts)`.
`calendar_in(locale, …, markers)` localizes the month title, weekday header and week start and draws
0–3 busy dots per day, and `scroller_hinted(children)` fades a horizontal scroller's trailing edge to
hint there is more. A tab can carry a badge (`with_tab_dot`, `with_tab_count`; ADR-0050), drawn by the Android, iOS and web shells and read aloud after the tab's name. On Android and iOS a visited tab keeps its screen, so returning to it finds it where it was left, scroll position included, and a tab switch doesn't animate (ADR-0057, ADR-0058); the web shell (mobiler-web 0.49) keeps each tab's scroll position and switches at once too (ADR-0062). These need the updated shells: in an existing app, run `mobiler upgrade`.
The widget vocabulary and runtime live in the
[`mobiler-ui`](https://crates.io/crates/mobiler-ui) and
[`mobiler-core`](https://crates.io/crates/mobiler-core) crates.

## Roadmap

Mobiler is production-bound. Beyond today's capabilities + plugins, **planned** (order is
demand-driven): animations / view transitions, and on-device hardening of the experimental plugins.
The full list lives on
[GitHub](https://github.com/mobiler/mobiler#roadmap). _Recently shipped: **`Density::Large`** (bigger touch targets), toned/tonal/icon/wide buttons, a
localized calendar with busy-dot markers, and a hinted (edge-fade) scroller; **card long-press**
(`with_long_press(card, E)` — press-and-hold for a secondary action, alongside a card's tap),
**FusedLocation** (`geolocation-fused` plugin — higher-accuracy location via Play Services) and
**BLE write/notify** (the `bluetooth` plugin gained a write op + a characteristic-change notify
stream), an interactive **map**
(`Map` — iOS MapKit / Android MapLibre / web MapLibre-GL, no API key; markers + tap events), an
**accessibility** wrapper (`a11y` — screen-reader label/hint/role on any widget), **analytics + crash
reporting** (`analytics` plugin — Firebase Analytics + Crashlytics; **experimental**), **background
geofencing + periodic wake** (`geofence` / `background-fetch` plugins; **experimental**), a **two-pane
master-detail** (`Split` — side-by-side on tablets/landscape, push-nav on phones), an **app `files` plugin**
(read/write/list + download + export to Files/Downloads), rich form fields, the
`oauth` plugin (OAuth/OIDC login), locale-aware number/currency/date formatting
(`mobiler_core::format`), a device-locale getter (`cx.device_locale`), the app's own version/build
(`cx.app_info()`, synchronous, set before `init`), the phone's OS version and model
(`cx.device_info`), an in-app PDF viewer
(`PdfView`), a native→core streaming primitive (`cx.subscribe`/`unsubscribe`, with a built-in
`ticker`), a paged feed list (`LazyList` — infinite scroll + pull-to-refresh), remote push
(`push` plugin — APNs/FCM; **experimental**), and in-app purchases (`iap` plugin — StoreKit 2 / Play
Billing: products, purchase, restore, a transactions stream; **experimental**), and a
Firebase-everywhere push variant (`push-firebase-only` — FCM on both platforms via the Firebase iOS
SDK; **experimental**), a controllable **video player** (`Video` — AVPlayer / Media3 ExoPlayer /
`<video>`: HLS + MP4, app-driven play/seek + position/ended events), an embedded **web view**
(`WebView`, + a `mobiler_core::bunny` URL helper), and **Video v2** (poster, start-offset, captions,
playback rate/volume, full transport state, playlist/queue, Picture-in-Picture, and hls.js for web
HLS on Chrome/Firefox), and **deep links + app lifecycle** (the built-in `system` stream —
inbound deep-link URLs [custom scheme, default = the app's bundle id; `[deep_links] enabled = false`
turns the registration off] + foreground/background events, on iOS/Android/web)._

## Links

- Source, demos, and guide: <https://github.com/mobiler/mobiler>

## License

Dual-licensed under either [MIT](https://github.com/mobiler/mobiler/blob/main/LICENSE-MIT) or [Apache-2.0](https://github.com/mobiler/mobiler/blob/main/LICENSE-APACHE), at your option.
