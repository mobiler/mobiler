# Notifications: exact alarms (opt-in) Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** A reminder can ask for `"precision": "exact"`. On Android it is armed with `setExactAndAllowWhileIdle` when the app
declares and holds `SCHEDULE_EXACT_ALARM` (opted in with `mobiler.toml [notifications] exact_alarms = true`), otherwise
inexact as today, and the reply names the timing used.

**Architecture:** A CLI sync, `exact_alarms.rs` (cloned from `local_network.rs`), toggles one permission line between
template-manifest markers. The Android plugin stores the requested precision in the registry and decides exact or
inexact in `armAlarm` on every arm. That covers schedule, re-arm and snooze. A new receiver re-arms everything when
the user grants the permission. iOS accepts the field and reports `"exact"`. ADR-0075 supersedes ADR-0074 for the
"inexact, no SCHEDULE_EXACT_ALARM" clause.

**Tech Stack:** Rust (CLI, xtask tests), Kotlin (Android plugin, JVM unit tests in barbershop), Swift (iOS plugin), Markdown/Astro docs.

**Spec:** `docs/superpowers/specs/2026-11-28-notifications-exact-alarms-design.md`

## Global Constraints

- Constrained by ADR-0072, ADR-0073 + ADR-0074, ADR-0051/0064 (switch-synced markers), ADR-0068 (codes added, never renamed), ADR-0063 (CLI-managed demos upgraded), ADR-0015 (barbershop = reference shell, carries the same plugin files).
- **No change for apps that don't use it:** a `schedule` without `precision` replies `""` (unchanged), and the template ships the permission line **commented out**.
- `precision` values: `"inexact"` (default) | `"exact"`; any other value → `invalid_input: \`precision\` must be "inexact" or "exact"`.
- Reply when `precision` is present: `"exact"` or `"inexact"`, the timing **actually used**. Never claim exact when inexact was armed.
- `exactAlarmStatus` outputs exactly: `"allowed"`, `"denied"`, `"not_declared"`, `"not_needed"`.
- `openSettings` input `{"page":"exact_alarms"}`; below API 31 and on iOS → `ok:false "unsupported"`. Input `""` or `{}` → today's behaviour.
- `armAlarm` stays the **only** place that arms an alarm (ADR-0073 clause kept). All Android registry/alarm work runs on `ReminderLane` (ADR-0074).
- No `USE_EXACT_ALARM` anywhere. No `"window"` precision.
- Markers: `<!-- mobiler:exact-alarms-begin -->` / `<!-- mobiler:exact-alarms-end -->`; off form uses deep_links' `XML_OFF` (`<!-- off: … -->`).
- CLI-only release: bump to **0.77.0**, no lib publish.
- Commit messages with backticks: use `git commit -F <file>` (never `-m "…`…`"`).
- Builds: per-demo `CARGO_TARGET_DIR` on `/media/zmilan/data2` (root disk is full). Subagents must not poll with `pgrep -f` or file markers.

## Review Focus

1. **Exact asked, permission not declared (switch off) on API 31+:** armed inexact, reply `"inexact"`, status `"not_declared"`, never a `SecurityException` crash. Test: Task 4 `armAlarm` falls back. Device check in Task 8.
2. **Permission revoked between check and `setExactAndAllowWhileIdle`:** caught `SecurityException` → inexact, op still `ok:true "inexact"`. Pinned in Task 4 (code + conformance assertion in Task 6 that the exact call sits inside a `try`).
3. **Registry entries written by 0.76 (no `precision` key)** read as not-asked, re-arm inexact, `listPending` unchanged. Test: Task 3 `fromJson_without_precision_is_null`.
4. **Snooze of an exact reminder** stays exact (snoozed copy keeps `precision`). Test: Task 3 `snoozed_copy_keeps_precision` (the copy is made via `r.copy(...)`, so it holds if the data class field exists; assert it).
5. **`exact_alarms = true` in an app without the markers** (not upgraded): warn and write nothing, never insert into the manifest. Test: Task 1 `missing_markers_refuse_and_write_nothing`.

---

### Task 1: CLI `[notifications] exact_alarms` sync + template markers

**Files:**
- Create: `mobiler/src/exact_alarms.rs`
- Modify: `mobiler/templates/Android/app/src/main/AndroidManifest.xml` (marker block right above the `mobiler:permissions` line, with a comment naming ADR-0075 and the switch)
- Modify: `mobiler/src/main.rs` (`mod exact_alarms;`, `Command::ExactAlarms { cmd: ExactAlarmsCmd }` with `Sync`, mirroring `LocalNetwork` at lines 106–109/160/230)
- Modify: `mobiler/src/build.rs:37`, `mobiler/src/dev.rs:36` (call `crate::exact_alarms::sync_for_build(&project.root)` next to local_network; also wherever `watch.rs` calls local_network, if it does)
- Modify: `demos/barbershop/Android/app/src/main/AndroidManifest.xml` (same marker block), `demos/barbershop/mobiler.toml` (add `[notifications]\nexact_alarms = true` with a one-line comment)
- Test: unit tests inside `exact_alarms.rs`

**Interfaces:**
- Consumes: `crate::deep_links::{toggle, ANDROID_MANIFEST}` and the XML off form (make `XML_OFF` `pub(crate)` if it isn't).
- Produces: `pub(crate) const XML_BEGIN/XML_END`; `pub fn sync(root: &Path) -> anyhow::Result<SyncReport>`; `pub fn run_sync_cli() -> anyhow::Result<()>` (CLI `mobiler exact-alarms sync`); `pub fn sync_for_build(root: &Path)`; warning prefix `"warning: exact alarms: "`.

Behaviour: `[notifications]` table with `deny_unknown_fields`, key `exact_alarms: bool` default false. No `mobiler.toml`/no table = off. An app with no `Android/` dir is left alone. When **off** and the markers are missing, write nothing **silently**: an old app with no markers already has no permission. When **on** and the markers are missing, warn `Android/app/src/main/AndroidManifest.xml has no exact-alarm markers — run \`mobiler upgrade --apply\` and merge the manifest to get them; nothing synced` and set `failed`. When on and the manifest has no live `android:name=".NotificationRearmReceiver"`, warn that `[notifications] exact_alarms is set but the notifications plugin is not installed` and still write. Writes go through `crate::fsguard`.

- [ ] **Step 1: Write the failing tests** (copy the `app()`/`live_block` helpers' shape from `local_network.rs` tests):
  - `the_template_ships_exact_alarms_off`: the template manifest's live (comment-stripped) text has no `SCHEDULE_EXACT_ALARM`, and the block between markers contains `<!-- off: <uses-permission android:name="android.permission.SCHEDULE_EXACT_ALARM" /> -->`.
  - `on_declares_the_permission_and_off_restores_the_template`: the app from the template, `exact_alarms = true` → sync → the live manifest contains `android:name="android.permission.SCHEDULE_EXACT_ALARM"` exactly once, and `written == [ANDROID_MANIFEST]`. Then `false` → the file equals the template byte for byte. A second sync writes nothing.
  - `an_unknown_key_refuses_and_writes_nothing`: `[notifications]\nexact = true` → `failed`, the file is unchanged, and the warning mentions `mobiler.toml [notifications]`.
  - `missing_markers_refuse_and_write_nothing`: a manifest without markers, on → `failed`, unchanged; off → not failed, no warnings, unchanged.
  - `on_without_the_plugin_warns_but_writes`: no `NotificationRearmReceiver` → one warning containing `notifications plugin is not installed`, and the file is written.
- [ ] **Step 2: Run them to verify they fail.** Run `cargo test -p mobiler exact_alarms`. Expected: compile error or FAIL (no module).
- [ ] **Step 3: Add the template marker block, then implement `exact_alarms.rs` and wire `main.rs`/`build.rs`/`dev.rs`.**
- [ ] **Step 4: Run the tests.** Run `cargo test -p mobiler exact_alarms` and `cargo test -p mobiler` (whole crate: the template snapshot tests must still pass). Expected: PASS.
- [ ] **Step 5: Add the barbershop manifest block and `mobiler.toml` key.** Run `cargo run -p mobiler -- exact-alarms sync` from `demos/barbershop`. Expected: `wrote Android/app/src/main/AndroidManifest.xml`. A second run prints "up to date".
- [ ] **Step 6: Commit.** `feat(cli): [notifications] exact_alarms syncs SCHEDULE_EXACT_ALARM into the Android manifest`

### Task 2: Plugin drift also reports missing manifest entries

**Files:**
- Modify: `mobiler/src/plugin.rs` (`drifted` ~l.344–412, `missing_permissions` ~l.416)
- Test: `mobiler/src/plugin.rs` tests module

**Interfaces:**
- Produces: `fn missing_manifest_entries(root: &Path, manifest: &Manifest) -> bool`. It is true when any `manifest_application` entry's `manifest_name(xml)` (falling back to the trimmed snippet) is not in the app manifest's live text (`without_comments`) as `android:name="<name>"`. `drifted` treats `missing_permission || missing_manifest_entry` as drift. Replace the tuple's `bool` with both checks OR-ed. The upgrade message already says to re-run `mobiler plugin add <name>`.

- [ ] **Step 1: Write the failing test** `drifted_reports_a_missing_manifest_entry`: use `skeleton()` + `with_local_bridge`, `add_at(&root, "notifications")`, then remove the line containing `android:name=".NotificationActionReceiver"` from the manifest. Assert `drifted(&root, &subs)` contains `"notifications"`. Restore the line and assert it no longer does (sources are fresh).
- [ ] **Step 2: Run it to verify it fails.** Run `cargo test -p mobiler drifted_reports_a_missing_manifest_entry`. Expected: FAIL (the first assertion).
- [ ] **Step 3: Implement `missing_manifest_entries` and OR it into `drifted`.** Update the doc comment above `drifted`.
- [ ] **Step 4: Run the tests.** Run `cargo test -p mobiler plugin`. Expected: PASS, including `drifted_reports_only_installed_and_stale_plugins`.
- [ ] **Step 5: Commit.** `fix(cli): plugin drift reports a manifest receiver the app lacks`

### Task 3: Android `precision`: parse + registry (pure logic)

**Files:**
- Modify: `mobiler/plugins/notifications/android/ReminderRegistry.kt` (header comment l.22, `Reminder`, `toJson`/`fromJson`, `parseScheduleOrThrow`)
- Test: `demos/barbershop/Android/app/src/test/java/dev/mobiler/barbershop/ReminderLogicTest.kt`
- Then: copy the plugin's Android sources into barbershop by running `cargo run -p mobiler -- plugin add notifications` in `demos/barbershop`. The ADR-0074 conformance requires identical files. Check `git diff` touches only the plugin files.

**Interfaces:**
- Produces: `enum class Precision(val wire: String) { INEXACT("inexact"), EXACT("exact") }` with `companion fun fromWire(s: String): Precision?`. `Reminder` gets a new **last** field, `val precision: Precision? = null`, where null means not asked. `toJson` writes `"precision": wire` only when non-null. `fromJson` reads it with `Precision.fromWire`; an absent or unknown value is null. `parseScheduleOrThrow`: absent/null → null, a non-string or unknown value → `invalid("\`precision\` must be \"inexact\" or \"exact\"")`.

- [ ] **Step 1: Write the failing tests** in `ReminderLogicTest`:
  - `precision_parses_exact_and_inexact`: `parse("""{"id":1,"after_seconds":60,"precision":"exact"}""").getOrThrow().precision == Precision.EXACT`, `"inexact"` → `INEXACT`, and absent → `null`.
  - `precision_rejects_unknown_values`: `error("""{"id":1,"after_seconds":60,"precision":"window"}""") == "invalid_input: \`precision\` must be \"inexact\" or \"exact\""`, and the same for `"precision":1`.
  - `precision_round_trips_through_the_registry_json`: `Reminder.fromJson(r.toJson())!!.precision == Precision.EXACT`. For a null precision, `toJson()` doesn't contain `"precision"`.
  - `fromJson_without_precision_is_null`: a 0.76-shaped JSON string (copy one from an existing test) → `precision == null`.
  - `snoozed_copy_keeps_precision`: `r.copy(snoozed = true, fireAtMs = r.fireAtMs + 60_000).precision == Precision.EXACT`.
- [ ] **Step 2: Run them to verify they fail.** Run `cd demos/barbershop/Android && ./gradlew :app:testDebugUnitTest --tests '*ReminderLogicTest*'`. Expected: compile failure (`Precision` unresolved).
- [ ] **Step 3: Implement in the plugin source, then copy it into barbershop** (`mobiler plugin add notifications`).
- [ ] **Step 4: Run the tests.** Same command. Expected: PASS. Then **mutation-prove one**: make `fromJson` ignore `precision`, confirm `precision_round_trips…` fails, then revert.
- [ ] **Step 5: Commit.** `feat(notifications): Android schedule accepts precision, kept in the registry`

### Task 4: Android exact arming, reply, status op, settings page, grant receiver

**Files:**
- Modify: `mobiler/plugins/notifications/android/NotificationReceivers.kt` (`armAlarm` l.81, add `NotificationExactAlarmReceiver`)
- Modify: `mobiler/plugins/notifications/android/NotificationsPlugin.kt` (header comment l.30–49, `handle`, `schedule` l.172–190, `openSettings` l.151, new `exactAlarmStatus`)
- Modify: `mobiler/plugins/notifications/mobiler-plugin.toml` (`sources` unchanged; add the `manifest_application` entry and update the header comment)
- Modify: `mobiler/src/plugin.rs` test `add_notifications_inserts_receivers_boot_permission_and_app_launch` (add `"NotificationExactAlarmReceiver"` to its list)
- Then: `mobiler plugin add notifications` in `demos/barbershop` (copies sources and inserts the receiver)

**Interfaces:**
- Consumes: `Precision`, `Reminder.precision` (Task 3).
- Produces:
  - `fun exactAllowed(ctx: Context): Boolean`: `Build.VERSION.SDK_INT < 31 || alarmManager.canScheduleExactAlarms()`.
  - `fun armAlarm(ctx: Context, r: Reminder): Precision`: if `r.precision == Precision.EXACT && exactAllowed(ctx)`, call `alarm.setExactAndAllowWhileIdle(AlarmManager.RTC_WAKEUP, r.fireAtMs, alarmPendingIntent(ctx, r.id))` inside `try { … ; return Precision.EXACT } catch (e: SecurityException) { /* revoked between check and call */ }`. Otherwise fall through to the existing `setAndAllowWhileIdle` line, unchanged text, and return `Precision.INEXACT`. Callers at `NotificationReceivers.kt:182,273` ignore the return.
  - `schedule` → `PluginResponse(true, if (r.precision == null) "" else used.wire)`.
  - `fun exactAlarmStatus(ctx: Context): String` in NotificationReceivers.kt (pure enough to share): `SDK_INT < 31` → `"not_needed"`. Otherwise, `canScheduleExactAlarms()` → `"allowed"`. Otherwise, the permission is declared (`packageManager.getPackageInfo(pkg, PackageManager.GET_PERMISSIONS).requestedPermissions` contains `android.permission.SCHEDULE_EXACT_ALARM`; use `PackageInfoFlags.of(...)` on API 33+) → `"denied"`, else `"not_declared"`.
  - `handle`: `"exactAlarmStatus" -> PluginResponse(true, exactAlarmStatus(application))` (main dispatcher, like `permissionStatus`).
  - `openSettings(input)`: parse `input`. Blank or `{}` or no `page` → today's code path. `page == "exact_alarms"`: `SDK_INT < 31` → `PluginResponse(false, "unsupported")`. Else try `Intent(Settings.ACTION_REQUEST_SCHEDULE_EXACT_ALARM, Uri.fromParts("package", pkg, null))`, then the app-details intent, with the same NEW_TASK rule and loop as today. Any other `page` value → `invalid_input: unknown page`. Non-JSON input → `invalid_input: not a JSON object`.
  - `class NotificationExactAlarmReceiver : BroadcastReceiver()`: on `AlarmManager.ACTION_SCHEDULE_EXACT_ALARM_PERMISSION_STATE_CHANGED`, `goAsync()` and `ReminderLane.post { runCatching { rearmAll(context, System.currentTimeMillis()) }; pending.finish() }`. Match how `NotificationRearmReceiver` reaches the lane today. If it calls `rearmAll` directly, do the same for consistency and note it.
  - Manifest entry: `'<receiver android:name=".NotificationExactAlarmReceiver" android:exported="true"><intent-filter><action android:name="android.app.action.SCHEDULE_EXACT_ALARM_PERMISSION_STATE_CHANGED"/></intent-filter></receiver>'`. It must be exported: the broadcast is sent by the system to the app explicitly, and an exported receiver accepts only that protected action.

- [ ] **Step 1: Update the plugin.rs test** (add the receiver name). Run `cargo test -p mobiler add_notifications_inserts`. Expected: FAIL.
- [ ] **Step 2: Implement the Kotlin + the manifest entry.** Run `cargo test -p mobiler add_notifications_inserts`. Expected: PASS.
- [ ] **Step 3: Copy into barbershop and compile.** Run `mobiler plugin add notifications` in `demos/barbershop`, then `cd demos/barbershop/Android && ./gradlew :app:assembleDebug :app:testDebugUnitTest`. Expected: BUILD SUCCESSFUL. Also run `./gradlew :app:lintDebug` and confirm no new `ExactAlarm`/`ScheduleExactAlarm` lint **errors** (lint requires the `canScheduleExactAlarms` guard, which the code has).
- [ ] **Step 4: Commit.** `feat(notifications): Android exact alarms when allowed, exactAlarmStatus, exact-alarm settings page, re-arm on grant`

### Task 5: iOS `precision`, reply, status, settings page

**Files:**
- Modify: `mobiler/plugins/notifications/ios/NotificationsInput.swift` (`ReminderSpec`, parse ~l.93)
- Modify: `mobiler/plugins/notifications/ios/NotificationsPlugin.swift` (header comment l.11–23, op switch ~l.35, `openSettings` l.107, `schedule` reply l.166)
- Then: `mobiler plugin add notifications` in `demos/barbershop` (iOS copies)

**Interfaces:**
- Produces: `ReminderSpec.precision: String?` ("inexact"/"exact"/nil), validated with the same error text as Android. `schedule` success → `NotifReply(true, spec.precision == nil ? "" : "exact")`. Op `"exactAlarmStatus"` → `NotifReply(true, "not_needed")`. `openSettings(input:)`: `{"page":"exact_alarms"}` → `NotifReply(false, "unsupported")`; blank/`{}` → today; another page → `invalid_input: unknown page`.

- [ ] **Step 1: Implement.** Swift isn't unit-tested off-device here, so compile in Step 2.
- [ ] **Step 2: Compile.** If on macOS CI only, push the branch and rely on the iOS lane. Locally, run `swiftc -parse` on the three files: `swiftc -parse mobiler/plugins/notifications/ios/*.swift`. Expected: no errors.
- [ ] **Step 3: Commit.** `feat(notifications): iOS accepts precision (always exact), exactAlarmStatus not_needed`

### Task 6: ADR-0075 + conformance

**Files:**
- Create: `docs/adr/ADR-0075-notifications-exact-alarms-opt-in.md` (from `docs/adr/TEMPLATE.md`)
- Modify: `docs/adr/ADR-0074-…md` **`Status:` line only** → `Superseded by ADR-0075`
- Modify: `docs/adr/index.md` (0074's row status and "superseded by" column; new 0075 row)
- Modify: `xtask/tests/adr_conformance.rs` (`adr_0073_plugin_declares_rearm_and_marks_every_request`: the alarm-setter block ~l.2003–2020; add `adr_0075_exact_alarms_are_opt_in_and_honest`)

ADR-0075 claim: *The `notifications` plugin keeps ADR-0074's contract, except that a reminder may ask for `"precision": "exact"`, which Android arms with `setExactAndAllowWhileIdle` in `armAlarm` only when the app declares (via `mobiler.toml [notifications] exact_alarms`, shipped off) and holds `SCHEDULE_EXACT_ALARM`, else inexact; the reply names the timing used and never claims exact falsely; `USE_EXACT_ALARM` is never declared.* `Supersedes: ADR-0074`. §3 options: window (rejected, Doze), USE_EXACT_ALARM (Play policy), `plugin add --exact`, manual line, backup-alarm-for-revoke. §5 negatives: the revoke gap (no fire until the next launch), dead-app re-arms after reboot are exact only if still allowed, Android 14+ users must grant in Settings. Conformance: the new test, the updated 0073 test, the Task 1 sync tests, and `plugin.rs::drifted_reports_a_missing_manifest_entry`.

- [ ] **Step 1: Write `adr_0075_exact_alarms_are_opt_in_and_honest`.** It asserts:
  1. The template manifest's live text (`xml_without_comments`) has no `SCHEDULE_EXACT_ALARM`, and the text between the exact-alarms markers contains the off line.
  2. No file under `mobiler/plugins/notifications/` and no template file names `USE_EXACT_ALARM`.
  3. The plugin's `permissions` don't include `SCHEDULE_EXACT_ALARM`.
  4. `armAlarm`'s squashed body contains `canScheduleExactAlarms` (via `exactAllowed`), and `setExactAndAllowWhileIdle(AlarmManager.RTC_WAKEUP, r.fireAtMs, alarmPendingIntent(ctx, r.id))` appears inside a `try` with `catch (e: SecurityException)`, followed by the inexact line.
  5. `schedule` replies `""` when `r.precision == null` (assert the squashed body contains `if (r.precision == null) "" else`).
  6. The manifest declares `NotificationExactAlarmReceiver` filtering `android.app.action.SCHEDULE_EXACT_ALARM_PERMISSION_STATE_CHANGED`, and its Kotlin body calls `rearmAll`.
- [ ] **Step 2: Update the 0073 test's setter loop.** Allow exactly one `setExactAndAllowWhileIdle(` in `NotificationReceivers.kt`, still none elsewhere. Keep `alarm_calls == 1` for `setAndAllowWhileIdle(`. Replace the `armAlarm must set the inexact alarm` assertion with one that the inexact line is still present in `armAlarm`.
- [ ] **Step 3: Run.** Run `cargo test -p xtask --test adr_conformance adr_007 && cargo test -p xtask --test adr_docs`. Expected: PASS.
- [ ] **Step 4: Mutation proof** (record each in ADR-0075 §4 as `Mutation proof:`):
  - (a) Uncomment the template line → assertion 1 fails.
  - (b) Remove the `try/catch SecurityException` → assertion 4 fails.
  - (c) Change the schedule reply to always `used.wire` → assertion 5 fails.

  Revert each.
- [ ] **Step 5: Commit.** `docs(adr): ADR-0075 exact alarms are opt-in and reported honestly (supersedes ADR-0074 for the inexact clause)`

### Task 7: Barbershop device-check buttons

**Files:**
- Modify: `demos/barbershop/app-core/src/lib.rs` (`Msg` near l.212–240, `update` near l.1110–1200, `reminders_card` l.2090)

**Interfaces:**
- Produces: three `Msg`s:
  - `ReminderExactIn2Min`: like `ReminderIn2Min`, via `cx.now`. Add a `precision: Option<&str>` param to `reminder_input` (serde_json; existing callers pass `None`) and label the ack `exact #{id} at {at}`. The ack shows the reply word.
  - `ReminderExactStatus`: `exactAlarmStatus` → `ReminderAck("exact status")`.
  - `ReminderExactSettings`: `openSettings` with `{"page":"exact_alarms"}` → `ReminderAck("exact settings")`.

  Add a `row` under "Device checks": `Exact in 2 min` (Outlined), `Exact status` (Text), `Exact settings` (Text).

- [ ] **Step 1: Write the failing test** next to the existing one at l.3350: `exact_in_2_min_schedules_with_precision_exact`. Drive `ReminderExactIn2Min`, then `ReminderNow` with a fixed time. Assert the plugin effect is `("notifications","schedule")` and its input JSON has `"precision":"exact"`.
- [ ] **Step 2: Run it to verify it fails.** Run `cd demos/barbershop && CARGO_TARGET_DIR=/media/zmilan/data2/targets/barbershop cargo test -p app-core exact_in_2_min`. Expected: FAIL (no variant).
- [ ] **Step 3: Implement.**
- [ ] **Step 4: Run.** Same command, then the full `cargo test -p app-core`. Expected: PASS. If `Msg` codegen types changed, run the barbershop's codegen step as the repo does.
- [ ] **Step 5: Commit.** `test(barbershop): exact-alarm device-check buttons`

### Task 8: Docs, demos, version, device verification

**Files:**
- Modify: `mobiler/plugins/notifications/README.md`: precision, the reply, `exactAlarmStatus`, `openSettings` page, the `[notifications] exact_alarms` switch, the Android 14+ grant flow, the revoke gap, "USE_EXACT_ALARM not offered", Doze's ~9-min floor between exact alarms per app.
- Modify: `mobiler/README.md` (command list near l.54; `mobiler.toml` example near l.331), `site/src/content/docs/guides/configuration.md` (`[notifications]` section after `[ios]`, near l.104), `site/src/content/docs/reference/cli.md` (row `mobiler exact-alarms sync`), `site/src/content/docs/reference/plugins.md` (notifications ops). Grep for more matches: `git grep -n 'openSettings\|late_minutes\|local-network sync' -- '*.md' site/src/content/docs docs/tutorial`.
- Modify: `mobiler/Cargo.toml` version → `0.77.0` (and `Cargo.lock`)
- Run: `cargo run -p xtask -- gen-readme` (capabilities.json + READMEs)
- Run: `mobiler upgrade --apply` in each CLI-managed demo (Saldo, coffee, todo, fullstack-todo mobile; ADR-0063), using the built CLI. Commit the manifest marker blocks it brings.

- [ ] **Step 1: Write the docs; run `gen-readme`.** Expected: a clean `git diff --stat` limited to docs + capabilities.
- [ ] **Step 2: Run the demo upgrades.** Run `cargo test -p xtask` (the ADR-0063 conformance passes only once the demos equal the template). Expected: PASS.
- [ ] **Step 3: Run the full workspace tests.** Run `cargo test --workspace`. Expected: PASS.
- [ ] **Step 4: Emulator verification** (barbershop, `mobiler_verify_p7`-style AVDs on data2):
  - **API 34, switch on.** `adb shell cmd appops set dev.mobiler.barbershop SCHEDULE_EXACT_ALARM allow` → "Exact status" = `allowed`. "Exact in 2 min" → ack `exact`. `adb shell dumpsys alarm | grep -A3 barbershop` shows `window=0`. Lock the screen and `am kill` the app: it fires within 1 min of `at`.
  - **Revoke** (`… deny`; the app is killed). Relaunch → status `denied`, the next exact schedule acks `inexact`, `dumpsys` shows a non-zero window.
  - **Grant again** with the app in the background → the pending reminder's `dumpsys` entry turns `window=0` with no relaunch.
  - **API 26:** status `not_needed`, ack `exact`, `window=0`.
  - **Switch off** (temporarily set `exact_alarms = false` in barbershop and rebuild): status `not_declared`, ack `inexact`, and the plain "Remind me in 2 min" ack is still `""`.

  Record the results in the PR body.
- [ ] **Step 5: iPhone** (TestFlight barbershop build, by the maintainer): "Exact status" = `not_needed`, "Exact in 2 min" acks `exact` and fires, "Exact settings" → `unsupported`.
- [ ] **Step 6: Commit.** `docs+chore: exact alarms docs, demos upgraded, CLI 0.77.0`. Then a fresh Fable code + security review of the whole branch, then `ship-pr`, then `release-cli`. The maintainer confirms the publish.
