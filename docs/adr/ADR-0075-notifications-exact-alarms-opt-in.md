# ADR-0075: The `notifications` plugin keeps ADR-0074's contract, except that a reminder may ask for `"precision": "exact"`, which Android arms with `setExactAndAllowWhileIdle` in `armAlarm` only while the app declares (through `mobiler.toml` `[notifications] exact_alarms`, shipped off) and holds `SCHEDULE_EXACT_ALARM`, else inexact; the reply names the timing used, never claims exact falsely, and `USE_EXACT_ALARM` is never declared

Status:        Accepted
Date decided:  2026-11-28
Deciding PRs:  #327 (CLI 0.77.0)
Supersedes:    ADR-0074
Code anchor:   mobiler/plugins/notifications/android/NotificationReceivers.kt (`armAlarm`, `exactAllowed`, `exactAlarmStatus`, `NotificationExactAlarmReceiver`), mobiler/plugins/notifications/android/NotificationsPlugin.kt (`schedule`, `openSettings`, `handle`), mobiler/plugins/notifications/android/ReminderRegistry.kt (`Precision`, `Reminder.precision`, `parseSchedule`, `settingsPage`), mobiler/plugins/notifications/ios/NotificationsPlugin.swift, mobiler/plugins/notifications/ios/NotificationsInput.swift, mobiler/plugins/notifications/mobiler-plugin.toml, mobiler/src/exact_alarms.rs, mobiler/src/plugin.rs (`missing_manifest_entries`, `manifest_entry_needle`), mobiler/templates/Android/app/src/main/AndroidManifest.xml (`mobiler:exact-alarms` markers), demos/barbershop (the same plugin, ADR-0015); everything else as listed in ADR-0074's and ADR-0073's `Code anchor:`
Conformance:   xtask/tests/adr_conformance.rs::adr_0075_exact_alarms_are_opt_in_and_honest, xtask/tests/adr_conformance.rs::adr_0073_plugin_declares_rearm_and_marks_every_request, xtask/tests/adr_conformance.rs::adr_0074_android_registry_ops_run_on_the_lane, mobiler/src/exact_alarms.rs::the_template_ships_exact_alarms_off, mobiler/src/exact_alarms.rs::on_declares_the_permission_and_off_restores_the_template, mobiler/src/exact_alarms.rs::missing_markers_refuse_and_write_nothing, mobiler/src/exact_alarms.rs::an_app_with_plugin_permissions_takes_the_block_without_a_conflict, mobiler/src/plugin.rs::drifted_reports_a_missing_manifest_entry, mobiler/src/plugin.rs::add_notifications_inserts_receivers_boot_permission_and_app_launch

## 1. Context (The Problem)

ADR-0073 §2 ("Android: alarms and markers") fixed how a reminder is armed, and ADR-0074 kept that clause in force:

> One place arms an alarm: `armAlarm`, `setAndAllowWhileIdle(RTC_WAKEUP)`, inexact, so no `SCHEDULE_EXACT_ALARM`
> (minSdk 26, ADR-0039).

ADR-0073's Option G listed exact alarms as a non-goal. The first app on the plugin, Quit Sitting (pre-release, no
users yet), then measured what inexact costs. On a Samsung SM-A325F (Android 13), a reminder armed at 15:32 for 16:00
showed `origWhen=2026-11-28 16:00:00.000 window=+19m56s` in `dumpsys alarm`. Android may deliver an inexact alarm up
to about 75% of the time until it fires, so a 16:00 reminder can arrive at 16:19. A "stand up every 30 minutes",
medication or appointment reminder loses its point at that delay. The same reminder fires on time on iOS. The app
asked for an opt-in, per-reminder precision that keeps today's behaviour as the default
(`docs/superpowers/specs/2026-11-28-notifications-exact-alarms-design.md`).

Exact alarms come with platform rules that shape the design:
- **Below Android 12 (API 31),** `setExactAndAllowWhileIdle` needs no permission.
- **On API 31+,** it needs `SCHEDULE_EXACT_ALARM`. This is granted at install on API 31–33. On Android 14+ (API 34)
  it is denied at install for an app targeting 33+ (the template targets 36), and the user grants it in Settings
  ("Alarms & reminders").
- **Revoking it** kills the app and cancels its exact alarms. **Granting it** sends
  `ACTION_SCHEDULE_EXACT_ALARM_PERMISSION_STATE_CHANGED`.
- **`USE_EXACT_ALARM`** is granted without asking, but Play allows it only for apps whose core function is an alarm
  clock or a calendar.

## 2. Hypothesis

**ADR-0074 (and, through it, ADR-0073) stays in force unchanged, except for the alarm clause quoted in §1 and
ADR-0073's Option G rejection of exact alarms.** Everything else still applies: the lane, the registry, re-arms,
`late_minutes`, markers, the events stream and the failure codes. In particular, `armAlarm` is still the one place
that arms an alarm, and every call without `precision` gets the same answer as before (ADR-0073 §5).

The alarm clause is replaced by:

- **Per reminder.** `schedule` accepts `"precision": "inexact" | "exact"`. If absent, the reminder is armed inexact
  as before. Any other value fails with `invalid_input: \`precision\` must be "inexact" or "exact"`, the same on both
  platforms.
- **The registry** stores the requested precision (`"precision"` key; absent means not asked). The snooze button
  carries the reminder's JSON, so a snooze keeps it. Every arm (schedule, every re-arm, snooze) goes through
  `armAlarm(ctx, r): Precision`:
  - an `exact` reminder gets `setExactAndAllowWhileIdle(RTC_WAKEUP, …)` only while `exactAllowed(ctx)` holds
    (API < 31, or `canScheduleExactAlarms()`), inside `try { … } catch (e: SecurityException)`;
  - otherwise, and when that call throws, it falls back to today's `setAndAllowWhileIdle`;
  - it returns the timing actually used.
- **The reply.** `schedule` answers `ok:true ""` when the call had no `precision`. With `precision`, it answers the
  timing used, `"exact"` or `"inexact"`, never `"exact"` for an inexact alarm. On iOS, calendar and interval
  triggers already fire on time, so iOS answers `"exact"`.
- **Status.** `exactAlarmStatus` answers `ok:true` with one of:
  - `"not_needed"`: below API 31, and on iOS;
  - `"allowed"`: the user has granted it;
  - `"denied"`: declared but not granted, so the settings page helps;
  - `"not_declared"`: the manifest lacks the permission, so the settings page doesn't help.
- **Settings page.** `openSettings` with `{"page":"exact_alarms"}` opens `ACTION_REQUEST_SCHEDULE_EXACT_ALARM` for
  the app, falling back to the app details page. Below API 31, on iOS, and when the manifest doesn't declare the
  permission (the page would have no toggle for the app) it answers `ok:false "unsupported"` (with a detail in the
  last case). Any other `page` is `invalid_input: unknown page`. An input with no `page`, including one that isn't
  a JSON object, keeps today's notification page, since 0.76 ignored the input (`settingsPage`).
- **The permission is opt-in per app.** The plugin manifest does not declare `SCHEDULE_EXACT_ALARM`. The template
  manifest ships it switched off between `<!-- mobiler:exact-alarms-begin -->` and
  `<!-- mobiler:exact-alarms-end -->`, **below** the `mobiler:permissions` anchor. `plugin add` inserts
  permissions right above that anchor, so a block placed there too would give every app with a plugin
  permission an upgrade conflict on its manifest. `mobiler.toml` `[notifications] exact_alarms = true` switches it on, and
  `false` or no key switches it off. `mobiler exact-alarms sync`, `build` and `dev` apply the setting, as ADR-0051
  and ADR-0064 do for theirs. An app without the markers gets a warning and nothing written when on, and silence
  when off.
- **`USE_EXACT_ALARM` is never declared** by the template, the plugin or the CLI.
- **On grant,** a new receiver, `NotificationExactAlarmReceiver` (exported only for
  `android.app.action.SCHEDULE_EXACT_ALARM_PERMISSION_STATE_CHANGED`), calls `rearmAll`. Below Android 12 it
  returns at once: the action is a protected, system-only broadcast only from API 31, so on older releases any app
  could otherwise send it to force a re-arm pass. `rearmDecision` arms every
  future reminder whether its alarm is alive or not, so each reminder that asked for exact timing replaces its
  inexact alarm. It is a new receiver, not an action on `NotificationRearmReceiver`, because `plugin add` matches
  manifest entries by `android:name`: an action added to an existing entry would never reach an app that already
  has the plugin.
- **Plugin drift.** A newly declared manifest entry reaches an app only through `plugin add`. `mobiler upgrade`'s
  drift report now also counts a `manifest_application` entry missing from the app's manifest
  (`missing_manifest_entries`), so such an app is told to re-run `mobiler plugin add notifications`. "Missing" is
  exactly the test `plugin add` inserts by (`manifest_entry_needle`: the entry's `android:name` value in live
  text), so an entry the app rewrote (a fully qualified name, other quoting) counts as present, and following the
  advice never duplicates one.

### 2.1. Refutation Conditions

- **Condition 1 — opt-in.** An app that never sets `exact_alarms` declares no exact-alarm permission. The plugin
  manifest doesn't declare it, and `USE_EXACT_ALARM` appears nowhere.
  - **Validation Metric:** `adr_0075_exact_alarms_are_opt_in_and_honest` (template live text, plugin permissions,
    every plugin source), `the_template_ships_exact_alarms_off`,
    `on_declares_the_permission_and_off_restores_the_template` (on/off round trip back to the template bytes),
    `missing_markers_refuse_and_write_nothing`, `an_app_with_plugin_permissions_takes_the_block_without_a_conflict`
    (a pre-0.77 manifest with plugin permissions 3-way merges the block cleanly).
- **Condition 2 — honest timing.** `armAlarm` arms exact only for an exact reminder while allowed, inside a
  `SecurityException` catch, with the inexact alarm as the fallback that returns `INEXACT`. `schedule` replies `""`
  without precision and the timing used with it. iOS replies the same way.
  - **Validation Metric:** `adr_0075_exact_alarms_are_opt_in_and_honest`; ADR-0073's
    `adr_0073_plugin_declares_rearm_and_marks_every_request`, which now allows exactly one
    `setExactAndAllowWhileIdle(` and one `setAndAllowWhileIdle(`, both in `armAlarm` with `alarmPendingIntent`;
    the JVM tests in `ReminderLogicTest` (`precision*`, `fromJsonWithoutPrecisionIsNull`,
    `snoozedCopyKeepsPrecision`), run by hand with Gradle.
- **Condition 3 — grant re-arms.** The plugin manifest declares `NotificationExactAlarmReceiver` filtering the grant
  broadcast, and its body calls `rearmAll`. `plugin add` inserts it, and drift reports its absence.
  - **Validation Metric:** `adr_0075_exact_alarms_are_opt_in_and_honest`,
    `add_notifications_inserts_receivers_boot_permission_and_app_launch`,
    `drifted_reports_a_missing_manifest_entry`.
- **Condition 4 — the rest of ADR-0074 and ADR-0073 holds.**
  - **Validation Metric:** `adr_0074_android_registry_ops_run_on_the_lane` and
    `adr_0073_plugin_declares_rearm_and_marks_every_request`. The 0074 test now expects `openSettings(input)` on the
    main dispatcher: the op gained an input, and it still runs off the lane.

## 3. Considered Options & Rationale for Refutation

- **Option A — keep inexact only (ADR-0073 Option G)** `[recorded: docs/requests (Quit Sitting), 2026-11-28]`
  Rejected: a measured window of `+19m56s` on a real phone defeats short-interval reminders, and iOS is already on
  time.
- **Option B — a `"window"` precision (`setWindow` with a short window)** `[recorded: the request; rejected in the design]`
  Rejected. While the device is idle, `setWindow` is deferred to the next maintenance window, so it can arrive later
  than today's `setAndAllowWhileIdle`. It would be a worse middle ground, not a better one.
- **Option C — declare `USE_EXACT_ALARM`** `[recorded: the design §Non-goals]`
  Rejected. Play allows it only for alarm-clock and calendar apps, and a framework switch would invite rejections.
  An app that qualifies can add the line by hand, and `exactAllowed` still sees the grant.
- **Option D — `mobiler plugin add notifications --exact`** `[recorded: the design §Approaches]`
  Rejected. An app that already has the plugin would have to re-add it, and there is no clean way to switch it off.
- **Option E — no CLI change; the README says to add the line by hand** `[recorded: the design §Approaches]`
  Rejected: nothing would check the line, and it is easy to forget or leave behind.
- **Option F — the plugin's own manifest declares `SCHEDULE_EXACT_ALARM`** `[reconstructed]`
  Rejected. Every app using the plugin would carry the permission and Play's exact-alarm declaration, whether or not
  it ever asks for exact timing.
- **Option G — always reply the timing word, even without `precision`** `[recorded: the design, first draft]`
  Rejected. It would change the success answer of existing calls, which ADR-0073 §5 promises stays the same.
- **Option H — arm a backup inexact alarm next to each exact one** `[recorded: the design §On revoke]`
  This would close the revoke gap (§5). Rejected for now: it doubles every alarm, and needs de-duplication when both
  fire.
- **Option I — add the grant action to `NotificationRearmReceiver`** `[recorded: the design builder review, 2026-11-28]`
  Rejected. `plugin add` matches manifest entries by `android:name` and skips one already present, so an app with
  the plugin installed would never get the new action, and nothing would report it.

## 4. Decision & Rationale for Corroboration

The replacement in §2, with everything else from ADR-0074 and ADR-0073 unchanged. Barbershop opts in
(`demos/barbershop/mobiler.toml`) and carries the device-check buttons "Exact in 2 min", "Exact status" and
"Exact settings".

**Mutation proof** (2026-11-28; each mutation reverted after it was seen to fail, then the suite was green):
- Uncommenting the template's permission line failed `adr_0075_exact_alarms_are_opt_in_and_honest` ("the template
  declares SCHEDULE_EXACT_ALARM live").
- Replacing `catch (e: SecurityException) { … }` in `armAlarm` with `finally {}` failed it ("armAlarm must arm exact
  only for an exact reminder while allowed, inside try/catch SecurityException").
- Dropping `&& exactAllowed(ctx)` from `armAlarm` failed it (same message).
- Making `schedule` reply `used.wire` always failed it ("schedule must reply \"\" without precision and the timing
  used with it").
- Before `openSettings` refused the exact-alarm page for an undeclared permission, the guard assertion in
  `adr_0075_exact_alarms_are_opt_in_and_honest` failed ("must refuse the exact-alarm page when SCHEDULE_EXACT_ALARM
  isn't declared").
- Matching drift by the literal `android:name="<name>"` instead of `manifest_entry_needle` failed
  `drifted_reports_a_missing_manifest_entry` ("a rewritten entry is not drift").
- (JVM, by hand) Making `settingsPage` refuse an input that isn't a JSON object failed `ReminderLogicTest`.
- Before the API 31 guard in `NotificationExactAlarmReceiver` existed (the final review found an app on Android
  8–11 could send the unprotected action), the test's guard assertion failed ("must ignore the broadcast below
  Android 12, where any app can send it").
- Removing the `rearmAll` call from `NotificationExactAlarmReceiver` failed it ("a granted permission must re-arm
  the registry").
- `sync` returning an empty report failed every `exact_alarms.rs` test except `no_android_shell_is_left_alone`
  (written before the implementation: RED, then GREEN).
- Placing the block right after the `VIBRATE` line (above the anchor, its first position on this branch) failed
  `an_app_with_plugin_permissions_takes_the_block_without_a_conflict` (the merge conflicted). It was found when
  `mobiler upgrade --apply` left `demos/coffee`, which has the notifications plugin, with a manifest conflict.
- Before `missing_manifest_entries` existed, `drifted_reports_a_missing_manifest_entry` failed ("a missing receiver
  is drift").
- (JVM, by hand) Making `Reminder.fromJson` ignore `precision` failed `ReminderLogicTest`.

## 5. Consequences (Positive and Negative Predictions)

- **Positive:** a reminder that asks for exact timing fires on time on Android while the user allows exact alarms,
  as on iOS. An app that never asks sees no change: same manifest, same alarm call, same replies.
- **Positive:** the app always learns the timing it got, and can explain a fallback with `exactAlarmStatus` and open
  the right settings page.
- **Positive:** a plugin receiver added in a later release no longer goes missing silently: drift reports it.
- **Negative:** on Android 14+, a new install starts with exact alarms denied. Until the user grants them in
  Settings, exact reminders are armed inexact (the reply says `"inexact"`).
- **Negative (accepted revoke gap):** revoking the permission kills the app and cancels its exact alarms. A stopped
  app gets no broadcasts, so those reminders don't fire at all until the app is next opened. Plugin init then
  re-arms them inexactly, and `late_minutes` covers the ones missed. Option H would close the gap at a cost not yet
  worth paying.
- **Negative:** re-arms that run with the app dead (after a reboot, an update, a time change) are exact only if the
  permission is still granted. Each arm re-checks, so this is correct, but an app can't tell after the fact which
  timing a re-arm used.
- **Negative:** Doze still limits an app to about one exact alarm every 9 minutes while idle. Reminders closer
  together than that can be delayed even when exact.
- **Negative:** three records now describe one plugin. A reader applies ADR-0074's replacements to ADR-0073, then
  this record's.
