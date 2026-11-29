# Push/pop transitions: the whole screen moves, with each platform's native motion

Date: 2026-11-29
Requested by: Quit Sitting (`docs/requests/2026-11-29-android-nav-transition-overlap.md`, recorded on a Samsung A32,
Android 13)
Constrained by: ADR-0032 (the shell holds no navigation state, only layout and animation bookkeeping), ADR-0057 and
ADR-0058 (kept tab slots; a tab switch is instant; push/pop inside a slot animates), ADR-0059 (iOS glass tabs),
ADR-0063 (CLI-managed demos take template changes through `mobiler upgrade`); the WebView rule in Android's
`navTransition` (no fade on a screen holding a WebView: Samsung renderer crash, CLI 0.70.2)

## Intent

Going back from a pushed screen to a tab root on Android shows two screens at once. The root's title, back arrow and
tab bar appear while the pushed screen's body is still on screen, and then both bodies fade over each other. Users
read it as broken. The maintainer's rule for the fix: **follow what the native platforms already do**, on Android
and iOS both.

## Today

- **Android** (`MainActivity.kt`): one M3 `Scaffold`. Its `topBar`, `bottomBar` (pinned `bottom_bar` plus tabs) and
  FAB render the *current* widget directly. Only the body is in `AnimatedContent` (`navTransition()`), and so is
  each tab slot's body inside `TabSlots`. Push/pop moves the incoming body a full width and the outgoing a third,
  and **both fade at the same time** (`behind = 3`). A WebView screen slides both bodies a full width with no fade.
- **iOS** (`Render.swift`, `ScaffoldView.mainColumn`): the header, bottom bar and tab bar are outside the
  transition, so they switch at once. The body (or `TabSlots`) is keyed by `route` with
  `.move(edge:) + .opacity` for both screens, so the bodies never overlap, but the bars do the same thing as
  Android's.
- **Web**: the new body fades in over 28px and the old one is dropped at once. No overlap. Out of scope.

## Goals

1. **A screen's bars move with the screen.** The top bar (title, back arrow), the pinned `bottom_bar`, the FAB and
   the body animate as one unit. The **tab bar** belongs to the unit when the other side of the move has no tabs
   (it slides away with the tab root, as iOS does with `hidesBottomBarWhenPushed`). It **stays put** for a push or
   pop between two screens that both show tabs (inside one tab slot).
   **The wide-screen navigation rail is the tab bar's other form and follows the same rule** (my call, from the
   builder check): it belongs to the tabbed unit, so it moves with the tab root when the other side has no tabs and
   stays put inside a tab. The `wide` / `useRail` decision moves into the tabbed unit; no rail appears or vanishes
   while both screens keep their width.
2. **Native motion per platform:**
   - **Android, Material shared axis X.** 300 ms, standard easing. Both screens shift 30dp along the axis (push:
     the outgoing moves −30dp and the incoming comes from +30dp; pop: mirrored). The outgoing **fades out over the
     first 35%**, and the incoming **fades in over the remaining 65%** (fade-through), so they are never visible at
     the same time. A lateral move (same depth, new route) is a plain fade-through with no shift (Material "fade
     through").
   - **Android, a WebView on either side:** no alpha (the renderer crash). Both screens slide a full width with no
     fade, as today, now including their bars.
   - **iOS, navigation push.** About 350 ms, ease out. Push: the incoming slides in from the trailing edge, fully
     opaque and drawn **above** the outgoing, while the outgoing moves a third of the width toward the leading edge
     and dims slightly (about 10% black). Pop: the reverse, with the leaving screen still on top. Lateral move: a
     crossfade.
   - **iOS, Reduce Motion on:** every route change is a crossfade (what UIKit does).
   - **Android, "Remove animations":** Compose already finishes animations at once; nothing to add.
3. **No frame shows one screen's content through another.** On Android the two never draw together (fade-through)
   or never overlap (WebView slide). On iOS the only overlap is under an opaque screen on top.
4. Everything that isn't a push/pop stays as it is: a tab switch is instant (ADR-0057/0058), a same-route update
   doesn't animate, and a slot rebuilt after a route change while hidden shows no transition.

## Non-goals

- An app-level setting for the animation style (`mobiler.toml` `slide`/`fade`/`none`, the request's optional item).
  The maintainer's call: turning animation off is an OS setting on both platforms, which the shells follow.
- Android predictive back (the gesture-driven preview) and an interactive iOS edge-swipe preview. The edge swipe
  keeps firing `back` on release, as today.
- Web.
- Shared-element transitions (a title moving from one bar to the other, as UIKit's navigation bar does). The whole
  bar moves with its screen.

## Anti-goals

- No navigation state in a shell (ADR-0032). The transition direction still comes only from `depth` and `route` in
  the widgets the core sent.
- ADR-0057/0058 behaviour must not regress: hidden tabs stay composed but unmeasured or invisible, send nothing,
  hold no focus, and are let go by the same rules.
- One snackbar, never two. It is drawn once, above whichever screen is current, clear of that screen's bottom bar,
  tab bar and FAB.
- A sheet (`with_sheet`) is not part of the screen transition; it keeps its own scrim and slide.

## Approaches

1. **Each screen owns its bars inside the animation** (chosen by the maintainer). The animated unit is the screen:
   top bar, body, bottom bar, FAB, plus the tab bar where goal 1 says so. Each screen keeps its own layout for the
   whole transition (its padding, tab-bar height, keyboard behaviour), so nothing jumps.
2. One set of bars, animated in step with the body by three animations with the same timing. Rejected: the body's
   padding jumps when the bottom bar's height changes (a wide button vs tabs), and three synchronized animations
   are fragile.
3. Bars fixed and switching at once, only the body animated without a fade. Rejected: the root's bars would still
   frame the old body, which fails the requester's acceptance check.

## Design

### Android

- **Structure (builder's call on names):** a screen-unit composable draws one screen's top bar, body, pinned
  `bottom_bar`, FAB and, for an untabbed screen, nothing below. The outer `AnimatedContent` (keyed as today:
  `TABS_KEY` for any screen with exactly one selected tab, else `route`) animates **units**, not bodies. The
  `TABS_KEY` unit draws the tab bar at its own level, *outside* the slots, and each slot's inner `AnimatedContent`
  animates that slot's unit of top bar, body, bottom bar and FAB. So a push inside a tab keeps the tab bar still,
  and a move between a tabbed and an untabbed screen carries the tab bar with the tab root.
- The M3 `Scaffold` either becomes per unit (each unit its own `Scaffold`) or is replaced by an equivalent layout.
  Either way: `SnackbarHost` exists **once**, outside the animated units, placed above the *target* screen's bottom
  chrome (the builder may measure the target unit's bottom-bar, tab-bar and FAB height and pad the host with it).
  The host-count bookkeeping (`SnackbarBus.hosts`) counts that one host.
- Insets: the keyboard and navigation-bar padding of the pinned bar and tabs keep today's rules (the bar rides on
  the keyboard above tabs; without tabs it clears the system bar and rises with the keyboard), per unit.
- `navTransition()` returns goal 2's Android specs. The 30dp shift is `with(density) { 30.dp.roundToPx() }`. The
  WebView rule (`holdsWebView` on either state) picks the full-width no-fade slide. Both the outer and the slot
  `AnimatedContent` use it.
- `BackHandler`, the sheet and the snackbar stay outside the units. The `NavigationRail` is drawn by the
  `TABS_KEY` unit beside its slots (the rail form of the tab bar, goal 1); the outer `Row` around the rail goes.

### iOS

- **Structure:** `ScaffoldView.mainColumn` moves the header (title row and divider), body, bottom bar and the
  non-floating tab bar into a per-screen view keyed like today's body (`TabSlots.key` for a tabbed screen, else
  `route`), carrying `.transition(navTransition)`. The tab bar is inside the tabbed unit at its level, outside the
  slots. Inside `TabSlots`, each slot's keyed content becomes that slot's header, body and bottom bar, so a push
  inside a tab keeps the tab bar still.
- The glass capsule (`with_ios_glass_tabs`, ADR-0059) is the tab bar of the tabbed unit, so it moves with the tab
  root and stays put for an in-slot push.
- `navTransition`: an asymmetric transition with custom modifiers. Push insertion = offset from +width to 0; push
  removal = offset to −width/3 plus a black overlay to about 0.1 opacity. Pop insertion = from −width/3 with the
  overlay fading out; pop removal = offset to +width. The deeper screen gets the higher `zIndex` (`depth`), so the
  pushed screen is on top both ways. Width comes from the container (a `GeometryReader` or
  `onGeometryChange`). Lateral = `.opacity`. With `accessibilityReduceMotion`, always `.opacity`.
- The animation is `.easeOut(duration: 0.35)` on `route`, replacing today's `.easeInOut(duration: 0.28)`.
- The rail (`useRail`) is drawn by the tabbed unit beside its slots, like the tab bar, so the `if useRail` branch no
  longer swaps the whole column's identity. The snackbar overlay, sheet overlay, edge-swipe gesture and the
  snackbar host count stay at `ScaffoldView` level, outside the transition. The snackbar's bottom padding follows the current screen.

### Both shells, and the barbershop demo

- The template shells are the source. Barbershop's hand-maintained `MainActivity.kt` and `Render.swift` get the same
  change (ADR-0057/0058's conformance tests read barbershop's code, so it has to keep passing). The CLI-managed
  demos take it through `mobiler upgrade --apply` (ADR-0063).
- **Device-check screen planned up front:** barbershop gets a pushed, untabbed screen with a `bottom_bar` (one wide
  button) reached from a tab root, plus a push inside a tab. That is exactly the requester's case and the in-slot
  case.

## Records

- **New ADR-0076:** a screen's chrome moves with the screen in a push/pop; each shell uses its platform's native
  motion (Android shared axis X with fade-through and the WebView exception, iOS navigation push with Reduce Motion);
  no frame shows one screen's content through another; one snackbar outside the transition. It doesn't supersede
  ADR-0057/0058: their "push/pop inside a tab keeps the existing slide" describes the behaviour of the time, and
  the slot rules stay in force.
- **Conformance (mutation-proved, recorded in ADR-0076 §4):**
  - Android template and barbershop: the top bar is drawn inside the animated unit, not in a `Scaffold` that also
    hosts the route `AnimatedContent`.
  - The non-WebView `navTransition` never runs `fadeIn` and `fadeOut` over the same interval: the incoming fade is
    delayed until the outgoing has finished.
  - iOS template and barbershop: the header is inside the view that carries `.transition(navTransition)`.
  - Exactly one `SnackbarHost` / `SnackbarView` per shell.
- READMEs and site pages: grep for `transition`, `push`, `pop`, `slide`, `bottom_bar`, `tab bar`, and update what
  describes the motion.

## Verification

- Android emulator: screen-record the requester's case (pop from the pushed bottom-bar screen to a tab root), a push,
  and a push/pop inside a tab, at 1× and at 0.1× animation scale. Step through the frames: no frame shows the root's
  bars over the pushed body, and none shows two bodies at once. A WebView screen push still slides without fading.
  The snackbar shows once, above the bottom bar, during and after a transition. Tab switches stay instant, and a
  hidden tab still sends nothing (the ADR-0057 checks).
- Android wide (an emulator over 600dp, or landscape): the same cases with the rail; the rail leaves and returns with
  the tab root, and stays put inside a tab.
- iPhone (TestFlight barbershop): the same three cases, Reduce Motion on and off, with and without glass tabs, and
  in landscape on a large iPhone (the rail).
- Quit Sitting's A32 recording is the real-device check on their side.

## Release shape

CLI-only: template shells plus barbershop, no ABI change, no library release. CLI 0.79.0.

## Left to the builder

- Composable and view names, and whether Android keeps a per-unit M3 `Scaffold` or uses its own layout.
- How the snackbar host learns the target screen's bottom clearance.
- The exact iOS dim amount and easing curve, within "about".
