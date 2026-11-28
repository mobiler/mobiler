# `notifications`: opt-in exact timing on Android

Date: 2026-11-28
Requested by: Quit Sitting (pre-release, no real users yet, so the contract can still move while it is built)
Constrained by: ADR-0072 (routing marker), ADR-0073 + ADR-0074 (plugin contract, registry, re-arm, `ReminderLane`),
ADR-0051 + ADR-0064 (a `mobiler.toml` switch synced into shell files), ADR-0068 (stable codes, added never renamed)

## Intent

On Android every reminder is armed with `setAndAllowWhileIdle`, an inexact alarm. Android may deliver it as late as
~75% of the time until it fires. A Samsung A32 (Android 13) gave a 16:00 reminder armed at 15:32 the window
`+19m56s`. For a "stand up every 30 minutes" reminder, or for medication or an appointment, that defeats the purpose.
iOS already fires on time. Quit Sitting wants a reminder to be able to ask for exact timing, with today's behaviour
kept as the default.

## Goals

- A reminder can ask for `"precision": "exact"`. On Android it is armed with `setExactAndAllowWhileIdle` when the app
  may schedule exact alarms. Otherwise it is armed as today, and the reply says which timing was used.
- An app turns on the exact-alarm permission with one `mobiler.toml` line. An app that doesn't use it gets no new
  permission in its manifest.
- The app can find out whether exact alarms are allowed, and can open the system page where the user grants them.
- Every re-arm (reboot, update, time/zone change, plugin init, snooze) uses the precision the reminder asked for, and
  re-checks the permission each time.
- When the user grants the permission, the existing reminders become exact without the app doing anything.

## Non-goals

- `"window"` (`setWindow`) is dropped. While the device is idle, `setWindow` is deferred to the next maintenance
  window, so it can be later than today's inexact alarm. It would be a worse middle ground, not a better one.
- `USE_EXACT_ALARM` is not offered. Play allows it only for alarm-clock and calendar apps, and a framework switch
  would invite a rejection. An app that does qualify can add the line by hand, and the plugin's runtime check still
  sees it.
- No change on iOS beyond accepting the field and reporting the timing it uses. Its calendar triggers are already
  exact.

## Anti-goals

- An app that never passes `precision` must see no change: same manifest, same alarm call, same replies.
- The framework must never claim a reminder is exact when it was armed inexactly.

## Approaches considered

1. **`mobiler.toml` switch synced into the manifest** (chosen by the maintainer). Like `[deep_links]` and
   `[ios] local_network`, every sync/build writes or removes one marked permission line. An app that already has the
   plugin changes one line, and turning it off is the same edit.
2. `mobiler plugin add notifications --exact`. Rejected: Quit Sitting already has the plugin and would have to add it
   again, and there is no clean way to turn it off.
3. No CLI change; the README says to add the line by hand. Rejected: nothing would check the line, and it is easy to
   forget or leave behind.

## Design

### App config

```toml
[notifications]
exact_alarms = true   # Android: declare SCHEDULE_EXACT_ALARM; default false
```

- New `mobiler/src/exact_alarms.rs` (my call on the name), shaped like `local_network.rs`: a strict section
  (`deny_unknown_fields`), `sync(root)` with a `SyncReport`, run from `build`, `dev` and an explicit sync command.
- **Where the line goes** (my call): the template's `Android/app/src/main/AndroidManifest.xml` gets a marker block
  shipped switched off, exactly like the deep-links block:
  ```xml
  <!-- mobiler:exact-alarms-begin -->
  <!-- off: <uses-permission android:name="android.permission.SCHEDULE_EXACT_ALARM" /> -->
  <!-- mobiler:exact-alarms-end -->
  ```
  `exact_alarms = true` uncomments it; `false` or no key comments it out. This reuses `deep_links::toggle`, keeps the
  CLI from inserting lines into a template file (the ADR-0070 rule), and an existing app gets the markers through
  `mobiler upgrade`. On Android 14+ (API 34), an app targeting 33+ gets the permission denied on a new install until the user grants it.
  On API 31–33 it is granted at install.
  `SCHEDULE_EXACT_ALARM` with `android:maxSdkVersion` is not needed: below API 31, exact alarms need no permission.
- `exact_alarms = true` while the `notifications` plugin is not installed: write the line anyway (harmless) and warn
  once, "`[notifications] exact_alarms` is set but the notifications plugin is not installed".
- Missing markers (an app that hasn't upgraded): warn and write nothing, like local_network.

### Plugin contract (Android)

- `schedule` accepts `"precision": "inexact" | "exact"` (default `"inexact"`; anything else is `invalid_input`).
- **Reply:** when the call passes `precision`, `schedule` answers `ok:true` with the timing actually used, `"exact"`
  or `"inexact"`. That one word is easier to explain than an `inexact_fallback` code. A call without `precision`
  still answers `""`. That keeps ADR-0073 §5's "same success answers" for existing calls and the anti-goal that
  apps not using this see no change.
- The registry stores the requested precision (`"precision"` field; a missing field reads as `"inexact"`).
- `armAlarm(ctx, r)`: if `r.precision == exact` and (API < 31 or `canScheduleExactAlarms()`), call
  `setExactAndAllowWhileIdle(RTC_WAKEUP, …)`, else `setAndAllowWhileIdle` as today. It returns the timing used, and
  `schedule` passes it back. Every arm path (schedule, re-arm, snooze) goes through it, so each one re-checks.
- `SecurityException` from `setExactAndAllowWhileIdle` (the permission was revoked between check and call): fall back
  to inexact. Never fail the op over it.
- New op `exactAlarmStatus: ""` → `ok:true` with one of:
  - `"allowed"`: API 31+ and `canScheduleExactAlarms()`,
  - `"denied"`: API 31+, the permission is declared, but the user hasn't granted it (opening settings helps),
  - `"not_declared"`: API 31+ and the manifest lacks the permission (`[notifications] exact_alarms` is off, so
    opening settings won't help; checked via `PackageManager.getPackageInfo(…, GET_PERMISSIONS)`),
  - `"not_needed"`: below API 31 (exact alarms need no permission).
- `openSettings` accepts `{"page":"exact_alarms"}` and opens `ACTION_REQUEST_SCHEDULE_EXACT_ALARM` with
  `package:<app>` on API 31+. If that activity is missing, it falls back to the app details page. Below API 31 it
  answers `ok:false "unsupported"`. `""` or `{}` keeps today's notification-settings behaviour.
- **On grant:** a **new** receiver, `NotificationExactAlarmReceiver`, declared as its own `manifest_application`
  entry and filtering `AlarmManager.ACTION_SCHEDULE_EXACT_ALARM_PERMISSION_STATE_CHANGED`, calls `rearmAll` on the
  lane. `rearmDecision` already returns `ARM` for every future reminder whether its alarm is alive or not
  (`ReminderRegistry.kt:224`), so re-setting the same PendingIntent replaces each inexact alarm with an exact one. No
  second re-arm path is needed. It is a new receiver rather than a new action on `NotificationRearmReceiver` because
  `plugin add` matches manifest entries by `android:name`: an action added to an existing receiver would never reach
  an app that already has the plugin, but a new name is inserted.
- **Drift check covers manifest entries** (my call; a gap the review found): `mobiler`'s plugin-drift warning today
  compares sources and permissions only. It also reports a `manifest_application` entry whose `android:name` is
  missing from the app's manifest, so an app with the new Kotlin but without the new receiver is told to re-run
  `mobiler plugin add notifications`. This is generic and helps every plugin.
- **On revoke** (accepted, my call): Android kills the app and cancels its exact alarms. A stopped app gets no
  broadcasts, so those reminders **don't fire at all until the app is next opened**. Plugin init then re-arms them
  inexactly, and `late_minutes` covers the missed ones. Revoking is a deliberate user action and the gap ends at the
  next launch, so we accept it. It goes in the ADR's consequences and the README. Arming a backup inexact alarm
  next to every exact one would close the gap, but it doubles every alarm and needs de-duplication when both fire.
  That isn't worth it before a real user hits the problem.
- All of this runs on `ReminderLane` as ADR-0074 requires.

### Plugin contract (iOS, web)

- iOS accepts `precision` (same validation), and `schedule` answers `"exact"` for every reminder, since its calendar
  and interval triggers fire on time. `exactAlarmStatus` answers `"not_needed"`. `openSettings {"page":"exact_alarms"}`
  answers `ok:false "unsupported"`.
- Web: unchanged (`notifications` is not available there, ADR-0067).

### Docs and records

- New **ADR-0075** (next free number; check at write time): exact timing is opt-in per reminder and per app
  (`[notifications] exact_alarms`); the reply always names the timing used; the plugin never claims exact when it
  isn't; `USE_EXACT_ALARM` is not offered; the revoke gap is accepted. It **supersedes ADR-0074 for one clause
  only**. That clause is ADR-0073's "One place arms an alarm: `armAlarm`, `setAndAllowWhileIdle(RTC_WAKEUP)`,
  inexact, so no `SCHEDULE_EXACT_ALARM`", which ADR-0074 keeps in force, and 0073's Option G (exact alarms as a
  non-goal). It is the same supersede-for-clauses pattern 0074 used, so `adr_docs.rs` sees an ordinary single
  chain: 0074 becomes `Superseded by ADR-0075`, and 0075 declares `Supersedes: ADR-0074`. Everything else in
  0073/0074 stays in force. `armAlarm` stays the one place that arms an alarm, and the replies of calls without
  `precision` don't change, so 0073 §5's "same success answers" still holds.
  > *Amended 2026-11-28 (planning): the first draft called 0075 additive. ADR-0073 l.69 names inexact and no
  > `SCHEDULE_EXACT_ALARM` explicitly, and `adr_0073_plugin_declares_rearm_and_marks_every_request` asserts it, so
  > this is a supersede.* Conformance tests (mutation-proved, recorded in §4):
  the template ships the block switched off, and the plugin's arm function is the only `setAndAllowWhileIdle` /
  `setExactAndAllowWhileIdle` call site.
- Plugin `README.md`, the `mobiler-plugin.toml` header comment, `capabilities.json` (`gen-readme`), the site's
  notifications page and the `mobiler.toml` reference: grep for `notifications`, `openSettings` and `late_minutes`
  and update every match.
- `CLAUDE.md` rule: run `mobiler upgrade --apply` in each CLI-managed demo (ADR-0063), since the template manifest
  changes.

### Verification

- Rust unit tests for the sync (on, off, unknown key, missing markers, plugin not installed), like
  `local_network.rs`.
- JVM tests for the precision parsing and the registry round trip, mutation-proved.
- **Device-check buttons planned in up front** (a lesson from 0.76): the barbershop notifications card gets
  "Schedule exact in 2 min", "Exact alarm status" and "Open exact-alarm settings".
- Emulators: API 34 with `exact_alarms = true`. Grant with `adb shell cmd appops set <pkg> SCHEDULE_EXACT_ALARM allow`,
  check that `dumpsys alarm` shows `window=0` and that the reminder fires within a minute with the screen locked and
  the app killed. Revoke, relaunch, and check that the reply and `dumpsys` show inexact. Grant again and check that
  existing reminders turn exact without relaunching. API 26: `"exact"` is used with no permission, status
  `"not_needed"`. An app with the switch off: manifest unchanged, status `"not_declared"`, reply `"inexact"`.
- iPhone: `schedule` answers `"exact"`, status `"not_needed"` (TestFlight barbershop build).
- Quit Sitting's Samsung A32 is the real-device check on their side.

## Release shape

CLI-only (plugin + template + sync code). No ABI item and no lib publish, so one CLI PR and a minor bump (0.77.0).

## Left to the builder

- Exact names of the sync command and the Kotlin helpers.
- Whether `exactAlarmStatus` reads declared permissions via `PackageManager` or by catching the absence another way,
  as long as `"not_declared"` and `"denied"` are told apart reliably on API 31–35.
