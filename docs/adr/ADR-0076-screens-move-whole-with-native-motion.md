# ADR-0076: In a push or pop the whole screen moves, its bars included, with each platform's native motion (Android: Material shared axis X with fade-through, a full unfaded slide when a WebView is involved; iOS: the navigation push, a crossfade under Reduce Motion), no frame shows one screen's content through another, and one snackbar is drawn outside the moving screens

Status:        Accepted
Date decided:  2026-11-29
Deciding PRs:  #330 (CLI 0.79.0)
Supersedes:    none
Code anchor:   mobiler/templates/Android/app/src/main/java/__PACKAGE_PATH__/MainActivity.kt (`ScreenUnit`, `TabbedUnit`, `TabSlots`, `navMotion`, `NavMotion`, `NavMove`, `navKey`, `navTransition`, the `Widget.Scaffold` arm of `Render`), mobiler/templates/iOS/Sources/Render.swift (`ScaffoldView`, `ScreenUnit`, `TabbedUnit`, `TabSlots`, `TabScreen`, `NavShift`, `SnackbarSpot`, `SnackbarSpotKey`), and the same in demos/barbershop (ADR-0015)
Conformance:   xtask/tests/adr_conformance.rs::adr_0076_screens_move_whole_with_native_motion, .github/workflows/ci.yml job "iOS build (${{ matrix.app }})"

## 1. Context (The Problem)

Quit Sitting recorded a pop on a Samsung A32 (Android 13), from a pushed screen with a one-button `bottom_bar` back
to a tab root. For a few frames the root's title, back arrow and tab bar framed the pushed screen's body. Then both
bodies were half-transparent on top of each other for about half a second. Users read it as broken.

There were two causes, both in the shells:

- **Only the body animated.** Android's M3 `Scaffold` drew the current widget's top bar, bottom bar, tabs and FAB
  directly, with only the body in `AnimatedContent`. iOS's `ScaffoldView.mainColumn` did the same with its header,
  bottom bar and tab bar. So the bars switched at once.
- **Android faded both screens together.** For push/pop it moved the outgoing body a third of the width while both
  faded over the whole 280 ms. The WebView path already slid both a full width with no fade, because a WebView
  drawn into an off-screen layer crashes Samsung's renderer (CLI 0.70.2).

The maintainer's rule for the fix: **follow what the native platforms already do**, on Android and iOS.

## 2. Hypothesis

If each shell animates whole screen *units* (bars, body, FAB, and the tab bar where the screen owns it) with its
platform's native push/pop motion, and keeps one snackbar outside the units, then:

- no frame shows one screen's bars over another's body;
- no frame shows two screens' content through each other;
- tab switching, kept tab slots and same-route updates behave as before (ADR-0057/0058).

### 2.1. Refutation Conditions

- **Condition 1 — the bars are inside the moving unit.** Android draws the top bar only in `ScreenUnit`, and the
  tab bar and rail only in `TabbedUnit`. Nothing beside the route `AnimatedContent` draws a bar. iOS draws the
  header in `ScreenUnit`, and `.transition(navTransition)` sits only on a `ScreenUnit` or `TabbedUnit`. A tab slot
  renders a whole `ScreenUnit`.
  - **Validation Metric:** `adr_0076_screens_move_whole_with_native_motion` (template and barbershop, both shells).
- **Condition 2 — Android never draws both screens.** The non-WebView motion is a fade-through: the outgoing has
  faded out (105 ms) before the incoming starts fading in (delay 105 ms). A WebView on either side slides a full
  width with no alpha, and a lateral WebView move is instant.
  - **Validation Metric:** the plain JVM `NavMotionTest` in
    `demos/barbershop/Android/app/src/test/…/NavMotionTest.kt` (values, run by hand: CI runs no Android JVM tests),
    and `navTransition` takes them from `navMotion`, which is byte-identical in the template and barbershop (the
    conformance test).
- **Condition 3 — iOS honours Reduce Motion and has one snackbar.** `navTransition` reads `reduceMotion`, and
  `SnackbarView(` appears once. On Android, `SnackbarHost(` appears once and is composed only in the screen being
  navigated to.
  - **Validation Metric:** the conformance test.
- **Condition 4 — a push without tabs and back keeps the bars right.** The pushed screen shows its title and bottom
  bar without tabs, and the root's tabs return on Done.
  - **Validation Metric:** `testPushWithoutTabsAndBackRestoresTabs` in barbershop's `FadehouseUITests` (the CI
    step "UI test (behavioral — in-body back button)" runs the whole target), plus the
    maintainer's frame-by-frame recordings (Android emulator, TestFlight iPhone).

## 3. Considered Options & Rationale for Refutation

- **Option A — each screen owns its bars inside the animation** `[recorded: maintainer's choice, 2026-11-29; docs/superpowers/specs/2026-11-29-nav-screen-transitions-design.md]`
  Chosen. Each screen keeps its own layout (padding, tab height, keyboard behaviour) for the whole transition.
- **Option B — one set of bars, animated in step with the body** `[recorded: same spec, Approaches]`
  The body's padding jumps when the bottom chrome's height changes (a wide button vs tabs), and three synchronized
  animations are fragile.
- **Option C — bars fixed, body slid without a fade** `[recorded: same spec, Approaches]`
  The root's bars still frame the old body, which fails the requester's acceptance check.
- **Option D — an app-level style switch (`mobiler.toml` `slide`/`fade`/`none`)** `[recorded: the request's optional item; maintainer, 2026-11-29]`
  Not now. Turning animation off is an OS setting on both platforms ("Remove animations", Reduce Motion), which
  the shells follow.

## 4. Decision & Rationale for Corroboration

Option A, with native motion per platform:

- **Android:** Material shared axis X, 300 ms. Both screens shift 30dp; the outgoing fades out over the first 105 ms
  and the incoming fades in over the remaining 195 ms. A lateral move is the same fade-through without the shift.
  A WebView on either side slides both screens a full width with no alpha, and a lateral move is instant. The
  values live in the pure `navMotion()`, so they are unit-tested.
- **iOS:** the navigation push, `.easeOut(0.35)`. The incoming slides in from the trailing edge on top, opaque. The
  outgoing moves a third toward the leading edge under a 10% black dim. A pop is the reverse, with the deeper
  screen on top (`zIndex(depth)`). A lateral move, or any move under Reduce Motion, crossfades. SwiftUI removes a
  view with the transition of its last render, made while nothing moved, so the direction is not baked into the
  view: `NavPush` (an iOS 17 `Transition`) reads it from a shared `NavDirection`, set once per route change, when
  its phase changes.
- **The tab bar and rail belong to the tabbed unit.** They move with it when the other side has no tabs (as iOS's
  `hidesBottomBarWhenPushed`), and stay put for a push inside a tab, which animates in the slot. Every screen with
  tabs is a tabbed unit, even with no tab (or not one) selected: it then shows its screen beside the tabs, with no
  kept slots. On iOS the rail is opaque and drawn over the slot, so an in-tab push slides under it.
- **One snackbar:**
  - Android composes its `SnackbarHost` only in the target unit's `Scaffold`, so M3 still places it above that
    screen's bottom bar and FAB.
  - iOS draws `SnackbarView` once on `ScaffoldView`, placed over the current screen's body through
    `SnackbarSpotKey` anchors keyed by route. Only the shown tab slot publishes its anchor. The anchor follows the
    current screen, so during a push the snackbar arrives with it.

ADR-0057/0058 stay in force: the slot cache, hidden-slot gating, focus and `keptWhenHidden` are unchanged, and a
tab switch is still instant. Their "push/pop inside a tab keeps the existing slide" described the motion of the
time; this record now sets that motion. ADR-0032 holds: direction comes from `depth`, identity from `route` and the
tab key, both from the core's widgets.

**Mutation proof:** `adr_0076_screens_move_whole_with_native_motion` was broken five times on purpose in the
template shells (one at a time, restored after each), and it failed every time:

- (a) The top bar was renamed out of `ScreenUnit` → `ScreenUnit must draw the top bar`.
- (b) A second `SnackbarHost(` was added in `ScreenUnit` → `must have exactly one SnackbarHost`.
- (c) The template's `navMotion` `outFadeMs` was changed to 200 → `navMotion differs between barbershop and the
  template`.
- (d) iOS's untabbed unit was put back to a bare `ScreenBody` under `.transition(navTransition)` →
  `.transition(navTransition) must sit on a ScreenUnit or TabbedUnit`.
- (e) `reduceMotion` was dropped from iOS's `navTransition` → `navTransition must honour Reduce Motion`.

After the final review, the test gained assertions, each broken on purpose in the template (one at a time,
restored after each) and seen failing:

- (f) `delayMillis = m.inFadeDelayMs` → `0` → `the incoming fade must wait inFadeDelayMs`.
- (g) A `fadeIn()` added to the full-width slide → `the full-width (WebView) slide must not fade`.
- (h) Android `navKey` back to `tabSlotOf(s) != null` → `every screen with tabs must share the tabbed key`.
- (i) iOS `if !tabs.isEmpty` back to `if tabSlotOf(tabs) != nil` → `every screen with tabs must go to TabbedUnit`.
- (j) The rail's `.zIndex(1)` removed → `the rail must be drawn over the moving slot`.
- (k) The hidden slot's `transformPreference(SnackbarSpotKey.self)` removed → `a hidden slot must not place the
  snackbar`.
- (l) iOS `navTransition` back to a plain `.opacity` → `navTransition must be the NavPush transition`.

`NavMotionTest` was seen failing first (no `navMotion`), then passing 5/5.

## 5. Consequences (Positive and Negative Predictions)

- **Positive:** a push/pop reads like the platform's own apps. The requester's overlap is gone on both shells.
- **Positive:** each screen keeps its own keyboard and inset layout during a transition, so no padding jumps.
- **Negative:** each screen now has its own M3 `Scaffold` (Android) and its own opaque background (both shells).
  During a transition two screens are composed with their bars, slightly more work than one body.
- **Negative:** iOS's pop direction relies on SwiftUI evaluating a removed view's `Transition` body when its phase
  changes (so it reads the current `NavDirection`). The TestFlight check of a pop covers this.
- **Negative:** offsets are not mirrored for right-to-left layouts, on either shell (as before).
- **Negative:** no interactive back preview (Android predictive back, an iOS edge-swipe that tracks the finger).
  The edge swipe still fires `back` on release.
- **Rules out:** drawing a screen's bar outside its unit, a second snackbar host, and fading a WebView screen.
