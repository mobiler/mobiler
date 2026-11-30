# Push/Pop Screen Transitions Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** In a push/pop, a screen's bars move with it, and each shell uses its platform's native motion: Android shared axis X with fade-through, iOS navigation push. No frame shows one screen's content through another.

**Architecture:** Both template shells, and barbershop's hand-maintained copies, animate whole screen *units* instead of bodies. A tabbed unit draws the tab bar or rail beside its kept slots (ADR-0057/0058). One snackbar sits outside the units. Android's motion values come from a pure `navMotion()` function covered by JVM tests. Static checks in `xtask` pin the structure (ADR-0076).

**Tech Stack:** Kotlin/Compose (AnimatedContent), SwiftUI, Rust (barbershop core and `xtask` conformance tests). iOS builds only on CI (this machine is Linux).

**Spec:** `docs/superpowers/specs/2026-11-29-nav-screen-transitions-design.md`

## Global Constraints

- Android non-WebView push/pop: 300 ms, both screens shift 30dp; the outgoing fades out over 0–105 ms, and the incoming fades in over 105–300 ms. Lateral: the same fade-through with no shift. WebView on either side: full-width slide, no alpha, 300 ms.
- iOS: `.easeOut(duration: 0.35)`. Push: the incoming comes from +width, on top. The outgoing goes to −width/3 under a black overlay at 0.1. Pop is mirrored, with the deeper screen on top (`zIndex(depth)`). Lateral: `.opacity`. Reduce Motion: `.opacity` always.
- Tab switch is instant. A same-route update doesn't animate. A slot rebuilt after a route change shows no transition. ADR-0057/0058 slot rules unchanged.
- The tab bar and rail belong to the tabbed unit: they move with it when the other side is untabbed, and stay put for a push inside a tab.
- Exactly one snackbar host per shell, outside the animated units. The sheet stays outside the units.
- No navigation state in a shell (ADR-0032): direction comes from `depth`, identity from `route` / tab key.
- Template first, then the identical change in barbershop (`demos/barbershop/Android/.../MainActivity.kt`, `demos/barbershop/iOS/Sources/Render.swift`). CLI-managed demos take it through `mobiler upgrade --apply` (ADR-0063).

## Review Focus

- The snackbar during a transition: shown once, above the target screen's bottom bar, tab bar or FAB; never duplicated by both units.
- The keyboard open on a screen with a pinned `bottom_bar` above tabs: the bar still rides on the keyboard (today's `WindowInsets.ime.exclude(tabsHeight)` rule), now per unit.
- A pop whose target is a tab slot that was let go (`keptWhenHidden` false) or rebuilt: no flash of the old slot, no transition inside the slot.
- iOS glass tabs (ADR-0059): the capsule moves with the tab root, the body's `clearance` is still right, and the FAB/snackbar stay clear of the capsule.
- Wide screens: the rail leaves with the tab root; neither screen changes width mid-animation.

---

### Task 1: barbershop device-check screens

**Files:** `demos/barbershop/app-core/src/lib.rs` (Model, Msg, update, view, tests)

**Interfaces:**
- Produces: `Msg::OpenNavCheck`, `Msg::OpenNavCheckInTab`, `Msg::CloseNavCheck`; `Model.nav_check: NavCheck` with `enum NavCheck { Off, Pushed, InTab }`.
  - Pushed: `scaffold_back("Transition check", …, vec![] /* no tabs */, body, Msg::CloseNavCheck)` (depth 2, route `"Transition check"`), with `with_bottom_bar` holding one wide `"Done"` button → `Msg::CloseNavCheck`. The body has a few text rows.
  - InTab: the same tabs as the root (Profile selected), depth 2, route `"Transition check (tab)"`, back → `CloseNavCheck`.
  - The Profile screen gets a "Transitions" card with two buttons: "Push without tabs" → `OpenNavCheck`, "Push inside tab" → `OpenNavCheckInTab`.

- [ ] **Step 1: Failing tests** in the app-core `mod tests`:
  - `nav_check_pushed_screen_has_no_tabs_and_a_bottom_bar`: after `OpenNavCheck`, `view` is a `Widget::Scaffold` with `depth == 2`, `tabs.is_empty()`, `route == "Transition check"`, `back.is_some()`, and `bottom_bar` holding exactly 1 widget. After `CloseNavCheck`, depth is 1 and tabs are non-empty.
  - `nav_check_in_tab_keeps_tabs`: after `OpenNavCheckInTab`, depth 2, `route == "Transition check (tab)"`, tabs non-empty with Profile selected.
- [ ] **Step 2: Run** `cd demos/barbershop && cargo test -p app-core nav_check 2>&1 | tail -5`. Expected: compile error (no `OpenNavCheck`).
- [ ] **Step 3: Implement.**
- [ ] **Step 4: Run** `cd demos/barbershop && cargo test -p app-core 2>&1 | tail -3`. Expected: all pass.
- [ ] **Step 5: Commit** `test(barbershop): transition device-check screens`

### Task 2: ADR-0076 conformance tests (RED)

**Files:** `xtask/tests/adr_conformance.rs`, `docs/adr/ADR-0076-screens-move-whole-with-native-motion.md` (written in Task 5; its conformance path is named here).

**Interfaces (names the shells must use):**
- Android, in both MainActivity copies: `@Composable private fun ScreenUnit(screen: Widget.Scaffold, …)` draws `CenterAlignedTopAppBar`, the body, the pinned bar and the FAB. `@Composable private fun TabbedUnit(screen: Widget.Scaffold, …)` draws `NavigationBar` / `NavigationRail` and `TabSlots`. `internal fun navMotion(fromDepth: UInt, toDepth: UInt, webView: Boolean): NavMotion`, with `internal data class NavMotion(val move: NavMove, val fadeThrough: Boolean, val fullWidth: Boolean, val durationMs: Int, val shiftDp: Int, val outFadeMs: Int, val inFadeDelayMs: Int)` and `internal enum class NavMove { PUSH, POP, LATERAL }`.
- iOS, in both Render.swift copies: `private struct ScreenUnit: View` holds the header row, body and bottom bar. `private struct TabbedUnit: View` holds the tab buttons or rail and `TabSlots`. `navTransition` reads `accessibilityReduceMotion`.

- [ ] **Step 1: Write the test** `adr_0076_screens_move_whole_with_native_motion`. For each of the template and barbershop copies:
  - Android:
    - the body of `fun ScreenUnit(` contains `CenterAlignedTopAppBar(`;
    - no function containing `label = "nav"` contains `CenterAlignedTopAppBar(` or `NavigationBar(`;
    - `NavigationBar(` and `NavigationRail(` occur only inside `fun TabbedUnit(`;
    - `SnackbarHost(` occurs exactly once;
    - `navTransition` calls `navMotion(`;
    - the text of `fun navMotion(` through its closing brace is identical in template and barbershop.
  - iOS:
    - the `struct ScreenUnit` body contains the header title `Text(title)` and `PaletteDivider()`;
    - `.transition(navTransition)` is applied to `ScreenUnit` / `TabbedUnit` (and to nothing else);
    - `SnackbarView(` occurs exactly once;
    - `navTransition` contains `reduceMotion`.

  Reuse the function-body extraction helpers already used by `adr_0057_*` / `adr_0058_*`.
- [ ] **Step 2: Run** `cargo test -p xtask --test adr_conformance adr_0076 2>&1 | tail -5`. Expected: FAIL (no `ScreenUnit`).
- [ ] **Step 3: Commit** with the test `#[ignore = "ADR-0076: enabled in Task 4"]`, so the branch stays green: `test(xtask): ADR-0076 conformance (ignored until the shells land)`.

### Task 3: Android shell

**Files:** `mobiler/templates/Android/app/src/main/java/__PACKAGE_PATH__/MainActivity.kt`, `demos/barbershop/Android/app/src/main/java/dev/mobiler/barbershop/MainActivity.kt`, test `demos/barbershop/Android/app/src/test/java/dev/mobiler/barbershop/NavMotionTest.kt`

**Interfaces:** consumes Task 2's names. `navTransition()` maps `NavMotion` to Compose: fade-through = `fadeOut(tween(outFadeMs))` with `fadeIn(tween(durationMs - inFadeDelayMs, delayMillis = inFadeDelayMs))`; shift = `slideIn/OutHorizontally(tween(durationMs)) { ±shiftPx }`; fullWidth = slides of `±it` with no fade; lateral = fade-through only.

- [ ] **Step 1: Failing JVM test** `NavMotionTest`:

```kotlin
@Test fun pushIsFadeThroughWithA30dpShift() {
    val m = navMotion(1u, 2u, webView = false)
    assertEquals(NavMove.PUSH, m.move); assertTrue(m.fadeThrough); assertFalse(m.fullWidth)
    assertEquals(300, m.durationMs); assertEquals(30, m.shiftDp)
    assertEquals(105, m.outFadeMs); assertEquals(105, m.inFadeDelayMs)
    assertTrue("never both visible", m.outFadeMs <= m.inFadeDelayMs)
}
@Test fun popMirrorsPush() { assertEquals(NavMove.POP, navMotion(2u, 1u, false).move) }
@Test fun lateralFadesThroughWithoutShift() { val m = navMotion(2u, 2u, false); assertEquals(NavMove.LATERAL, m.move); assertEquals(0, m.shiftDp); assertTrue(m.fadeThrough) }
@Test fun webViewSlidesFullWidthWithoutFade() { val m = navMotion(1u, 2u, true); assertFalse(m.fadeThrough); assertTrue(m.fullWidth) }
```

- [ ] **Step 2: Run** `cd demos/barbershop/Android && JAVA_HOME=/usr/lib/jvm/java-21-openjdk-amd64 ./gradlew :app:testDebugUnitTest --tests '*NavMotionTest*' 2>&1 | tail -15`. Expected: compile failure (no `navMotion`).
- [ ] **Step 3: Implement in the template:**
  - `navMotion` / `NavMotion` / `NavMove`, and `navTransition()` built from them.
  - `ScreenUnit`: today's `topBar`, `bottomBar` (the pinned bar only, plus the tabs height passed in for the keyboard rule), FAB and `ScreenBody`, as its own M3 `Scaffold` with no snackbar host, or an equivalent `Column`.
  - `TabbedUnit`: the tab bar (phone) or rail (wide, `maxWidth >= 600.dp`), and `TabSlots`, whose slot `AnimatedContent` now animates `ScreenUnit`s.
  - The outer `AnimatedContent(targetState = widget, contentKey = …, label = "nav")` chooses `TabbedUnit` or `ScreenUnit`.
  - One `SnackbarHost` in a `Box` over the animated content, padded by the target screen's bottom chrome (Review Focus 1).
  - `BackHandler` and the sheet stay where they are.
- [ ] **Step 4: Port the identical change to barbershop's MainActivity** (its package and placeholders differ; diff the two files after porting and check that only the known template placeholders differ).
- [ ] **Step 5: Run** the JVM tests (all of `testDebugUnitTest`, expect PASS), then `cd demos/barbershop && mobiler build android` (expect an APK), and `cargo test -p xtask --test adr_conformance adr_0057 2>&1 | tail -3` (expect PASS).
- [ ] **Step 6: Commit** `feat(android): screens move whole with Material shared axis X (ADR-0076)`

### Task 4: iOS shell, conformance on

**Files:** `mobiler/templates/iOS/Sources/Render.swift`, `demos/barbershop/iOS/Sources/Render.swift`, `demos/barbershop/iOS/UITests/FadehouseUITests.swift`, `xtask/tests/adr_conformance.rs`

- [ ] **Step 1: Failing UI test** `testPushWithoutTabsAndBackRestoresTabs`: open Profile, tap "Push without tabs". Assert `app.staticTexts["Transition check"]` exists, `app.buttons["Done"]` exists, and the "Profile" tab button doesn't exist. Tap Done. Assert the "Profile" tab button exists again. It fails today only if the Task 1 screen is missing, so run it after Step 3 too. This test guards against the restructure losing the bars, not the motion.
- [ ] **Step 2: Implement in the template:**
  - `ScreenUnit` (header row + `PaletteDivider` + body + pinned bar + FAB overlay, glass `clearance` passed in).
  - `TabbedUnit` (tab buttons or glass capsule, or rail when `hSize == .regular`, beside `TabSlots`, whose slots render `ScreenUnit`).
  - `navTransition` per Global Constraints: a custom `ViewModifier` transition for offset + dim. Width comes from `onGeometryChange` on the container; `zIndex(Double(depth))`; `@Environment(\.accessibilityReduceMotion)`.
  - `.animation(.easeOut(duration: 0.35), value: route)`.
  - The snackbar overlay, sheet, edge swipe and host count stay on `ScaffoldView`.
- [ ] **Step 3: Port to barbershop's Render.swift.** Remove the `#[ignore]` from `adr_0076_*`.
- [ ] **Step 4: Run** `cargo test -p xtask --test adr_conformance 2>&1 | tail -3`. Expected: PASS, including `adr_0058`. iOS compile and UI tests run on CI (`iOS build (demos/barbershop)` and the template lane).
- [ ] **Step 5: Commit** `feat(ios): screens move whole with the native push (ADR-0076)`

### Task 5: ADR, docs, demos, version, device checks

**Files:**
- `docs/adr/ADR-0076-screens-move-whole-with-native-motion.md` (from `docs/adr/TEMPLATE.md`; Constrained by 0032/0057/0058/0059; §4 mutation proofs)
- `docs/adr/index.md`
- READMEs and site pages found by `git grep -n -i -E 'slide|transition|push/pop' -- '*.md' site/src/content/docs`
- `mobiler/Cargo.toml` → `0.79.0`
- the CLI-managed demos (`mobiler upgrade --apply` in saldo, coffee, todo, fullstack-todo/mobile)

- [ ] **Step 1: Mutation-prove `adr_0076`.** Each mutation must fail the test; restore after each, and record each mutation and its failure line in ADR §4:
  - (a) move `CenterAlignedTopAppBar` back outside `ScreenUnit`;
  - (b) add a second `SnackbarHost(`;
  - (c) change barbershop's `navMotion` `outFadeMs` to 200 (the copies differ);
  - (d) iOS: put `.transition(navTransition)` back on the body only;
  - (e) drop `reduceMotion` from `navTransition`.
- [ ] **Step 2:** ADR + index + docs + version + demo upgrades. Run `cargo test --workspace 2>&1 | tail -3`; expect PASS.
- [ ] **Step 3: Android emulator check** (spec Verification):
  - `adb shell settings put global animator_duration_scale 10` (slow motion);
  - record with `adb shell screenrecord` while doing the pop from "Transition check" (Done), a push, and a push/pop inside the tab;
  - pull the frames with `ffmpeg -i rec.mp4 -vf fps=30 f%03d.png` and inspect them: no frame shows the root's bars over the pushed body, and none shows two bodies;
  - repeat on a wide emulator (rail);
  - a snackbar during a transition shows once; a tab switch is instant.
- [ ] **Step 4: Commit**, then final whole-branch review (Fable), fix pass, ship-pr. After the merge, a TestFlight barbershop build for the maintainer's iPhone check (push/pop, in-tab, Reduce Motion, glass tabs, landscape rail), then release-cli 0.79.0 (with confirmation) and post-release.
