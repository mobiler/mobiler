//! Fade House — a barbershop/grooming booking app. A Mobiler showcase for the broader UI
//! vocabulary: an icon bottom-tab bar, a floating action button, the expanded icon set, and
//! the theming engine (a warm brass brand on a dark shell). Logic + UI in Rust; rendered by
//! the generic shells on web (here) and native.

use mobiler_core::{
    Photo, PhotoError, PhotoOptions,
    A11yRole, a11y, with_a11y_hint, with_a11y_role, Appearance, with_appearance, scaffold_back, display, headline, FamilyRole, TypeScale, TypeSpec, Radius, Shapes,
    map, marker_titled, with_markers, with_extended_fab, with_icon, with_initials, with_avatar_size, avatar, with_columns, steps, with_step_caption, with_bottom_bar, with_ios_glass_tabs,
    BoxAlign, ButtonOpts, ButtonStyle, Caption, CardStyle, ChartLegendItem, ChartRefLine, ChartRegion,
    ChartSeries, ChartTick, Confirm, Corner, Cx, Density, FontFamily, Icon, ImageRatio,
    ImageShape, InputValue, MobilerApp, MobilerShell, Palette, ColorRoles, Picker, PluginResponse, Snackbar, Rgb, Rgba, ShellLabels, TonePair, Spacing, Theme, Tone, Widget, avatar_status,
    badge, button, button_with, calendar_in, caption, card, card_button, chip, column, divider, donut_chart,
    email_field, emphasis,
    gauge_chart, grid, icon_button, image, lazy_list, multiline_field, phone_field, progress, rating,
    rating_input, region_chart, rings_chart,
    pdf_view, row, scaffold, scroller, scroller_hinted, search_field, secure_field, segment, segmented, skeleton,
    spacer, split, stack, video_player, video_playlist, web_view,
    stacked_bar_chart, subtitle, swipe_action, tab_icon, text, text_field, title, toggle, with_captions, with_end_label, with_error,
    with_fill, with_labels, with_long_press, with_muted, with_pip, with_poster, with_rate, with_refresh, with_seek_index, with_sheet, with_start_at, with_tab_count, with_tab_dot, with_theme,
    TransferEvent,
};
use mobiler_core::format::{self, Currency, Locale};
use serde::{Deserialize, Serialize};

const HERO: &str = "https://images.unsplash.com/photo-1503951914875-452162b0f3f1?w=1200&q=80";

// --- "Send a file" card: streaming upload/download demo endpoints (Release B, cx.upload/download).
// httpbin.org is a public, dependency-free echo service — no server of our own to stand up.
/// Parses a `multipart/form-data` POST and echoes the parsed parts back as JSON (`files`/`form`
/// keys) — a real endpoint to prove the multipart wire (Task 3), not just a byte sink.
const UPLOAD_URL: &str = "https://httpbin.org/post";
/// A fixed 64KB byte stream — large enough to show a handful of progress ticks on a normal
/// connection; used as the "download it back" leg of the round trip.
const DOWNLOAD_URL: &str = "https://httpbin.org/bytes/65536";

#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
pub enum Tab {
    Home,
    Services,
    Bookings,
    Feed,
    Profile,
}

#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
pub enum Audience {
    Men,
    Women,
    Kids,
}

/// The shop's poster: a PNG at a public https URL, shared and saved without downloading it first.
const POSTER_URL: &str = "https://raw.githubusercontent.com/mobiler/mobiler/main/demos/barbershop/screenshots/bookings.png";
const POSTER_NAME: &str = "fadehouse.png";

#[derive(Serialize, Deserialize, Clone, Debug)]
pub enum Msg {
    SelectTab(Tab),
    /// Profile "Transitions" card (device check for ADR-0076): push an untabbed screen with a bottom bar,
    /// or push a screen inside the Profile tab, and come back.
    OpenNavCheck,
    OpenNavCheckInTab,
    /// From the pushed check screen, one level deeper (depth 3, no WebView on either side): Android's
    /// fade-through path, which the tab root (it holds a WebView card) can't show.
    OpenNavCheckDeeper,
    CloseNavCheck,
    SelectCategory(String),
    SelectAudience(Audience),
    /// Services tab master-detail (Widget::Split): select a service → show its detail pane.
    SelectService(u32),
    DeselectService,
    OpenService(u32),
    CloseSheet,
    Rate(u8),
    ConfirmBooking,
    Notifications,
    Book,
    /// The date picked for a booking (empty string = the user cancelled the picker).
    DatePicked(String),
    /// The time picked for a booking (empty string = the user cancelled the picker).
    TimePicked(String),
    /// The result of the final confirm dialog (`true` = confirmed).
    BookingDone(bool),
    /// The "Reschedule" button on Bookings — a plain `cx.confirm` (no per-call labels), so the
    /// scaffold's `ShellLabels.ok`/`cancel` show up on the dialog buttons.
    AskReschedule,
    /// The result of the reschedule confirm (`true` = confirmed; behaves like `Msg::Book`).
    RescheduleAnswered(bool),

    // --- Native capability demos (free bundled plugins via `mobiler plugin add`) ---
    /// Pick a client for the booking from the system contact picker (`contacts` plugin).
    PickClient,
    GotClient(String),
    /// Add the booking to the device calendar via the system editor (`calendar` plugin).
    AddToCalendar,
    CalendarDone(String),
    /// Find the nearest shop using the device location (`geolocation` plugin).
    FindNearest,
    GotLocation(String),
    /// --- Home "Places & background" card: geofence + background-fetch plugins ---
    /// Register a geofence around the shop + subscribe to enter/exit events (`geofence` plugin).
    EnableGeofence,
    /// Schedule a periodic background refresh (`background-fetch` plugin).
    EnableBackgroundFetch,
    /// A geofence enter/exit / coarse-location event, or a periodic background wake (both streams).
    BackgroundEvent(PluginResponse),
    /// Thin ack from a geofence/background-fetch op launch (surfaces permission/availability hints).
    BackgroundAck(PluginResponse),
    /// Check network connectivity (`connectivity` plugin).
    CheckSignal,
    GotSignal(String),
    /// Read the accelerometer (`sensors` plugin).
    ReadMotion,
    GotMotion(String),
    /// Record 3s from the mic then play it back (`audio` plugin).
    RecordAudio,
    Recorded(String),
    PlayAudio,
    Played(String),

    // --- "Get in touch" + share/voice/review (composer / tts / review / sharefile / video) ---
    /// Email the shop via the system mail composer (`composer` plugin).
    EmailShop,
    /// Call the shop via the system dialer (`composer` plugin).
    CallShop,
    /// The pinned bar's "Call": `tel:` through `cx.open_url_then`, which reports when nothing can
    /// place calls (a tablet, an emulator without a dialer).
    DialShop,
    /// `DialShop`'s result: whether a dialer took it, and the shell's reason when not.
    Dialed(bool, String),
    /// A result the app doesn't act on (an action-less snackbar closing).
    Dismissed,
    /// Speak the next-booking summary aloud (`tts` plugin).
    SpeakBooking,
    /// Ask for an App Store / Play review (`review` plugin).
    RequestReview,
    /// Record a short video with the camera (`video` plugin).
    RecordVideo,
    VideoRecorded(String),
    /// Share the last recorded clip via the system share sheet (`sharefile` plugin).
    ShareClip,
    Shared(String),
    /// Share the shop's poster image straight from its https URL, with a line of text (`sharefile` plugin).
    SharePoster,
    /// Save the shop's poster image to Photos / the gallery (`saveimage` plugin).
    SavePoster,
    /// What a share or save of the poster did: `ok`, then the reply (a word or a code, ADR-0068).
    PosterDone(bool, String),
    /// Show a transient toast (feedback for the fire-and-forget capability demos above).
    Notify(String),

    // --- Bookings tab: new widgets (Chart, Calendar, SwipeAction, pull-to-refresh) ---
    /// Pull-to-refresh on the Bookings tab (`Scaffold.on_refresh`) — reload availability.
    RefreshBookings,
    BookingsRefreshed,
    /// Tap a day in the inline `Calendar`.
    PickDay(u8),
    /// Swipe a booking row and tap "Cancel" (`SwipeAction`).
    CancelBooking(u32),
    /// A cancel snackbar resolved (`cx.snackbar`): `undo` = its Undo was tapped. Carries the booking,
    /// its old position and the booking that followed it, so a snackbar replaced by a newer cancel
    /// resolves on its own and Undo restores it next to its old neighbour.
    UndoCancel { undo: bool, index: usize, booking: String, next: Option<String> },
    /// The destructive "Cancel next booking" button — asks first (`cx.confirm_with`).
    AskCancelNext,
    /// The result of the "Cancel next booking" confirm (`true` = confirmed).
    CancelNextAnswered(bool),

    // --- Profile "Notes & devices": sqlite / speech / bluetooth ---
    /// Persist the note to on-device SQLite (`sqlite` plugin).
    SaveNote,
    /// Load the saved note back from SQLite.
    LoadNote,
    NoteLoaded(String),
    /// Dictate the note via speech-to-text (`speech` plugin).
    DictateNote,
    Dictated(String),
    /// Scan for nearby Bluetooth LE devices (`bluetooth` plugin).
    ScanBt,
    BtScanned(String),
    /// Deep-link to the app's iOS Settings page (to re-enable a denied permission).
    OpenAppSettings,

    // --- Profile "Sign in": OAuth login flow (`oauth` plugin) ---
    /// Start an OAuth login in the system auth browser (`oauth` plugin).
    OAuthLogin,
    /// OAuth result: (ok, redirect-URL-or-error).
    OAuthDone(bool, String),

    /// The device's preferred locale tag (built-in `device` "locale" capability).
    GotDeviceLocale(String),
    /// `cx.device_info` → the Profile tab's "Device:" line (empty until the shell answers).
    GotDeviceInfo(String),
    /// Home Light · Dark · System control.
    SetAppearance(Appearance),
    /// The OS light/dark setting, from the `appearance` stream (current value, then each change).
    SystemAppearance(String),
    /// Toggle the "Live" ticker subscription on/off (the streaming primitive demo).
    ToggleLive,
    /// A streamed tick from the `ticker` subscription (the counter value as a string).
    Tick(String),
    /// Connect/disconnect the "Echo WS" row (the `websocket` plugin over the streaming primitive).
    ToggleWs,
    /// A frame streamed from the echo WebSocket (`ok` false = closed).
    WsFrame(PluginResponse),
    /// The `LazyList` Feed scrolled near the end — append the next page.
    FeedLoadMore,
    /// The Feed was pulled-to-refresh — reset to page 1.
    FeedRefresh,

    /// --- Profile "Push" card: remote push (`push` plugin) ---
    /// Register for a device token + subscribe to inbound push events.
    EnablePush,
    /// The device token (or error) returned by `push` register.
    PushRegistered(PluginResponse),
    /// An inbound push payload (tagged `"mobiler_push":"received"|"opened"`) or a `{"type":"token_refresh",…}` event.
    PushEvent(PluginResponse),

    /// --- Profile "Reminders" card: local scheduled notifications (`notifications` plugin) ---
    /// Ask for notification permission (Android 13+ / iOS prompt).
    ReminderRequestPermission,
    /// Read the permission state without prompting.
    ReminderStatus,
    /// Schedule a reminder 2 minutes from now: first read the local clock (`cx.now`) …
    ReminderIn2Min,
    /// … then schedule at that wall-clock time + 2 min (`after_seconds` when the shell has no clock).
    ReminderNow(PluginResponse),
    /// "Exact in 2 min": like ReminderIn2Min, but asks for `"precision": "exact"` (ADR-0075) …
    ReminderExactIn2Min,
    /// … scheduled from the shell's clock; the ack shows the timing the plugin used ("exact" | "inexact").
    ReminderExactNow(PluginResponse),
    /// `exactAlarmStatus`: allowed | denied | not_declared | not_needed.
    ReminderExactStatus,
    /// `openSettings` on the exact-alarm page (Android 12+; "unsupported" elsewhere).
    ReminderExactSettings,
    /// List the pending reminders (JSON).
    ReminderListPending,
    /// Cancel every reminder this plugin created.
    ReminderCancelAll,
    /// The reply of a one-shot op: shown on the card's status line, prefixed with the op name.
    ReminderAck(String, PluginResponse),
    /// One emission of the `events` stream (opened / snoozed / dismissed / action).
    ReminderEvent(PluginResponse),
    /// "Device checks" group (needs a real phone): each drives the plugin and reports on the card.
    /// Payload round-trip: schedule in 20 s with a payload full of quotes, a newline, `\/` and an emoji.
    ReminderCheckPayload,
    /// `cancelAll`, then 64 far-future reminders and a 65th that must fail with `pending_limit`.
    ReminderCheckFill,
    /// `cancelAll` immediately followed by 40 schedules: none may hit `pending_limit`.
    ReminderCheckReplan,
    /// Schedule 02:30 on the fall-back night (2027-10-31, Europe/Belgrade has two 02:30s).
    ReminderCheckOverlap,
    /// `cancelAll` and forget the last check.
    ReminderCheckClear,
    /// One reply of a running check: its run number, then the reminder id it was for (0 = the
    /// leading `cancelAll`). A reply of an earlier run is ignored.
    ReminderCheckStep(u32, u32, PluginResponse),
    /// The `listPending` before a check's `cancelAll` (run number, reply).
    ReminderCheckBefore(u32, PluginResponse),
    /// The closing `listPending` of a check (run number, reply).
    ReminderCheckListed(u32, PluginResponse),

    /// --- Profile "Analytics" card: product analytics + crash reporting (`analytics` plugin) ---
    /// Log a sample analytics event (+ set a user property).
    SendTestEvent,
    /// Force a crash to verify Crashlytics wiring (dev only).
    TestCrash,
    /// Ack from an analytics op (surfaces availability — degrades gracefully without the plugin/config).
    AnalyticsAck(PluginResponse),

    /// --- Profile "Store" card: in-app purchase (`iap` plugin) ---
    /// Buy a product (launches the native purchase sheet).
    BuyProduct(String),
    /// Restore prior purchases.
    RestorePurchases,
    /// Product metadata JSON from `iap` products.
    StoreProducts(PluginResponse),
    /// Thin ack from a purchase/restore launch.
    StoreStarted(PluginResponse),
    /// A transaction from the `iap` transactions stream (purchase / restore / renewal).
    StoreTxn(PluginResponse),

    /// --- Profile "Intro video" card: the controllable `Widget::Video` player ---
    VideoPlay,
    VideoPause,
    VideoRestart,
    /// The clip finished (`on_ended`).
    VideoEnded,
    /// v2 controls: cycle speed (1×→1.5×→2×), mute, captions, Picture-in-Picture.
    VideoCycleRate,
    VideoToggleMute,
    VideoToggleCaptions,
    VideoTogglePip,
    /// --- Profile "Playlist" card: an auto-advancing `video_playlist` ---
    PlaylistPlay,
    PlaylistPause,
    PlaylistJump(i64),
    PlaylistEnded,
    /// --- Profile "Deep links & lifecycle" card: the built-in `system` stream ---
    SystemEvent(PluginResponse),
    /// --- Profile "Files" card: the `files` plugin (read/write/list/download/export) ---
    FilesWrite,
    FilesRead,
    FilesList,
    FilesDownload,
    FilesExport,
    FilesResult(PluginResponse),

    /// --- Home "Send a file" card: streaming upload+download (`cx.upload`/`cx.download`, the
    /// Release B streaming-transfer primitive) ---
    /// Pick a photo to send (the bundled `photo` plugin — a real file/blob handle on every shell).
    PickForUpload,
    /// The picked source handle (empty string = the user cancelled the picker).
    /// `cx.pick_photo_with`: the re-encoded photo to upload, or why there is none.
    Picked(Result<Photo, PhotoError>),
    /// An upload progress tick (`cx.upload(..).start(..)`).
    UpProgress { transferred: u64, total: Option<u64> },
    /// The upload finished — the HTTP status (0 = transport error).
    /// An upload finished: its status and how many bytes the server replied with (httpbin echoes JSON).
    UpDone(u16, usize),
    /// A download progress tick for the "fetch it back" leg (`cx.download(..).start(..)`).
    DlProgress { transferred: u64, total: Option<u64> },
    /// The download finished — the destination handle (sandbox path / `blob:` URL) + HTTP status.
    DlDone { handle: Option<String>, status: u16 },
}

#[derive(Clone)]
struct Service {
    name: &'static str,
    price: &'static str,
    rating: &'static str,
    category: &'static str,
    image: &'static str,
}

#[derive(Clone)]
struct Barber {
    name: &'static str,
    specialty: &'static str,
    rating: &'static str,
    image: &'static str,
}

/// Which transition device-check screen is pushed (ADR-0076).
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum NavCheck {
    #[default]
    Off,
    /// Depth 2, no tabs, one wide bottom-bar button: the case Quit Sitting recorded.
    Pushed,
    /// Depth 2 inside the Profile tab: the tab bar stays put.
    InTab,
    /// Depth 3 over `Pushed`, no tabs; back returns to `Pushed`.
    Deeper,
}

pub struct Model {
    tab: Tab,
    nav_check: NavCheck,
    category: String,
    audience: Audience,
    search: String,
    services: Vec<Service>,
    barbers: Vec<Barber>,
    /// Index of the service whose booking sheet is open (`None` = closed).
    open_service: Option<usize>,
    selected_service: Option<u32>,
    /// Stars the user tapped in the booking sheet, in tenths (0 = unrated).
    user_rating: u32,
    /// Date chosen during the FAB "book a cut" flow (`cx.pick_date` → `cx.pick_time`).
    pending_date: Option<String>,
    /// Time chosen during the FAB "book a cut" flow.
    pending_time: Option<String>,
    /// Client picked from contacts ("name|phone"), shown in the booking sheet.
    client: String,
    /// Nearest-shop location ("lat,lng") from geolocation.
    location: String,
    /// "Places & background" card — whether geofence monitoring is on + the last background event
    /// (a geofence enter/exit or a periodic background-fetch wake). Both ride the streaming primitive
    /// and are buffered launch-from-dead; without `mobiler plugin add geofence`/`background-fetch`
    /// they degrade gracefully (the ops report unavailable).
    background_on: bool,
    background_last: String,
    /// "Find us" Map card — the last map/marker tap (Widget::Map → input "shop-map.tap"/".marker").
    map_last: String,
    /// Network status from the connectivity plugin.
    signal: String,
    /// Last result line for the Profile "Device & capabilities" panel (sensors/audio).
    device: String,
    /// URI of the last recorded clip (enables Play).
    last_audio: Option<String>,
    /// URI of the last recorded video (enables Share).
    last_video: Option<String>,
    /// Bookings-tab pull-to-refresh in flight (`Scaffold.refreshing`).
    refreshing: bool,
    /// Sample upcoming bookings (swipe a row to cancel).
    bookings: Vec<String>,
    /// Day tapped in the inline calendar.
    picked_day: Option<u8>,
    /// Profile "Large controls" toggle → `Theme.density = Density::Large`.
    large_controls: bool,
    /// Profile "Glass tabs (iOS)" toggle → `with_ios_glass_tabs` on the root scaffold (ADR-0059).
    glass_tabs: bool,
    /// Home Light · Dark · System control → `with_appearance` (Dark is the default; System follows the OS).
    appearance: Appearance,
    /// The OS setting as the `appearance` stream last reported it (shown under the control).
    system_appearance: String,
    /// Bookings "Serbian calendar" toggle → `calendar_in(Locale::SrLatn, …)`, Monday-first September 2026.
    serbian_calendar: bool,
    /// Note text (edited in Profile; saved/loaded via SQLite, dictated via speech).
    note: String,
    /// Last note loaded back from SQLite.
    saved_note: String,
    /// Bluetooth scan status / result line.
    bt_status: String,
    /// Bluetooth permission was denied — offer an "Open Settings" affordance.
    bt_denied: bool,
    /// "Sign in" showcase form — exercises the form-field kinds + inline validation.
    email: String,
    phone: String,
    password: String,
    bio: String,
    /// Status line for the OAuth sign-in demo.
    oauth_status: String,
    /// Device locale tag detected at startup (e.g. "de-CH").
    device_locale: String,
    /// "Android 13 · samsung SM-A325F" from `cx.device_info` (Profile tab).
    device_info: String,
    /// "Live" streaming demo (cx.subscribe to the built-in `ticker`): whether the
    /// subscription is active, how many events have streamed in, and the last value.
    live_on: bool,
    live_count: u32,
    live_last: String,
    /// "Echo WS" row of the Live card — a real WebSocket (the `websocket` plugin) over the same
    /// streaming primitive: subscribed state + the last frame received from the echo server.
    ws_on: bool,
    ws_last: String,
    /// "Push" card — remote push (`push` plugin): the device token (after register) + the last
    /// inbound payload. Needs `mobiler plugin add push` + your Firebase/APNs config to actually
    /// deliver; without it, register reports "unavailable" (graceful degrade).
    push_token: String,
    push_last: String,
    /// "Analytics" card (`analytics` plugin): last status line. Needs `mobiler plugin add analytics` +
    /// a Firebase config to actually report; without it the ops degrade to "unavailable".
    analytics_status: String,
    /// "Reminders" card (`notifications` plugin): the last op's reply, the last `listPending`
    /// output, and the last 10 `events` emissions (newest first).
    reminders_status: String,
    reminders_pending: String,
    reminders_log: Vec<String>,
    /// Fallback reminder ids when the shell has no clock (1, 2, 3, … per launch).
    reminders_seq: u32,
    /// The running "Device checks" tally.
    reminders_check: Check,
    /// The run number of the latest check; replies carry it so an older run's replies are dropped.
    reminders_gen: u32,
    /// "Store" card — in-app purchase (`iap` plugin): the loaded products JSON + the last transaction.
    /// Needs `mobiler plugin add iap` + store products (or an iOS `.storekit` file) to actually transact.
    store_products: String,
    store_last: String,
    /// "Intro video" card — the controllable `Widget::Video`: app-driven play/pause + restart, and the
    /// current position (ms) the shell reports ~1/sec via `input`.
    video_playing: bool,
    video_seek_ms: i64,
    video_pos_ms: i64,
    video_ended: bool,
    video_rate: f32,
    video_muted: bool,
    video_captions: bool,
    video_pip: bool,
    video_duration_ms: i64,
    video_state: i64,
    playlist_playing: bool,
    playlist_seek_index: i64,
    playlist_index: i64,
    last_deeplink: String,
    app_state: String,
    fg_count: u32,
    files_status: String,
    /// "Feed" card — a long paged list demoing `LazyList` (pull-to-refresh + load-more). The app
    /// owns the items; load-more appends a page (up to 60), refresh resets to page 1.
    feed: Vec<String>,
    feed_refreshing: bool,
    /// "Send a file" card — streaming upload+download (`cx.upload`/`cx.download`). Percent complete
    /// of whichever leg is in flight; `None` when idle (hides the progress bar).
    transfer_pct: Option<u8>,
    /// Status line for the "Send a file" card.
    transfer_note: String,
}

/// One page (10 items) of synthetic feed rows starting at item `start` (1-based).
fn feed_page(start: usize) -> Vec<String> {
    (start..start + 10).map(|i| format!("Booking #{i}")).collect()
}

impl Model {
    /// How many bookings are upcoming (the Bookings tab's count badge).
    fn upcoming_count(&self) -> u32 {
        u32::try_from(self.bookings.len()).unwrap_or(u32::MAX)
    }
}

impl Default for Model {
    fn default() -> Self {
        Self {
            tab: Tab::Home,
            nav_check: NavCheck::Off,
            category: "All".to_string(),
            audience: Audience::Men,
            search: String::new(),
            services: vec![
                Service { name: "Classic Cut", price: "$28", rating: "4.9", category: "Hair", image: "https://picsum.photos/seed/haircut-1/400/400" },
                Service { name: "Skin Fade", price: "$32", rating: "4.8", category: "Hair", image: "https://picsum.photos/seed/barber-2/400/400" },
                Service { name: "Beard Trim", price: "$18", rating: "4.7", category: "Beard", image: "https://picsum.photos/seed/beard-3/400/400" },
                Service { name: "Hot Towel Shave", price: "$24", rating: "4.9", category: "Beard", image: "https://picsum.photos/seed/shave-4/400/400" },
                Service { name: "Cut + Beard", price: "$42", rating: "5.0", category: "Combo", image: "https://picsum.photos/seed/grooming-5/400/400" },
                Service { name: "Kids Cut", price: "$20", rating: "4.6", category: "Hair", image: "https://picsum.photos/seed/kidshaircut-6/400/400" },
            ],
            barbers: vec![
                Barber { name: "Marco", specialty: "Fades & tapers", rating: "4.9", image: "https://picsum.photos/seed/barber-11/200/200" },
                Barber { name: "Dev", specialty: "Beard sculpting", rating: "4.8", image: "https://picsum.photos/seed/man-12/200/200" },
                Barber { name: "Iris", specialty: "Classic cuts", rating: "5.0", image: "https://picsum.photos/seed/hairstylist-13/200/200" },
                Barber { name: "Theo", specialty: "Hot shaves", rating: "4.7", image: "https://picsum.photos/seed/barbershop-14/200/200" },
            ],
            open_service: None,
            selected_service: None,
            user_rating: 0,
            pending_date: None,
            pending_time: None,
            client: String::new(),
            location: String::new(),
            background_on: false,
            background_last: String::new(),
            map_last: String::new(),
            signal: String::new(),
            device: String::new(),
            last_audio: None,
            last_video: None,
            refreshing: false,
            bookings: vec![
                "Skin Fade · Fri 10:00".to_string(),
                "Beard Trim · Sat 14:30".to_string(),
                "Hot Towel Shave · Mon 09:15".to_string(),
            ],
            picked_day: None,
            large_controls: false,
            glass_tabs: false,
            appearance: Appearance::Dark,
            system_appearance: String::new(),
            serbian_calendar: false,
            note: String::new(),
            saved_note: String::new(),
            bt_status: String::new(),
            bt_denied: false,
            email: String::new(),
            phone: String::new(),
            password: String::new(),
            bio: String::new(),
            oauth_status: String::new(),
            device_locale: String::new(),
            device_info: String::new(),
            live_on: false,
            live_count: 0,
            live_last: String::new(),
            ws_on: false,
            ws_last: String::new(),
            push_token: String::new(),
            push_last: String::new(),
            analytics_status: String::new(),
            reminders_status: String::new(),
            reminders_pending: String::new(),
            reminders_log: Vec::new(),
            reminders_seq: 0,
            reminders_check: Check::default(),
            reminders_gen: 0,
            store_products: String::new(),
            store_last: String::new(),
            video_playing: false,
            video_seek_ms: -1,
            video_pos_ms: 0,
            video_ended: false,
            video_rate: 1.0,
            video_muted: false,
            video_captions: false,
            video_pip: false,
            video_duration_ms: 0,
            video_state: 0,
            playlist_playing: false,
            playlist_seek_index: -1,
            playlist_index: 0,
            last_deeplink: String::new(),
            app_state: "active".to_string(),
            fg_count: 0,
            files_status: String::new(),
            feed: feed_page(1),
            feed_refreshing: false,
            transfer_pct: None,
            transfer_note: String::new(),
        }
    }
}

/// Parse a "4.8"-style rating into tenths (48) for the `rating` widget.
fn tenths(s: &str) -> u32 {
    (s.parse::<f32>().unwrap_or(0.0) * 10.0).round() as u32
}

/// Percent complete for a transfer tick — `None` when the total size is unknown (hides the
/// progress bar rather than showing a misleading/indeterminate one for this demo).
fn transfer_pct(transferred: u64, total: Option<u64>) -> Option<u8> {
    total.map(|t| transferred.saturating_mul(100).checked_div(t).map_or(100, |p| p.min(100) as u8))
}

/// Status line for an in-flight transfer tick.
fn transfer_note(verb: &str, transferred: u64, total: Option<u64>) -> String {
    match total {
        Some(t) => format!("{verb}… {transferred}/{t} bytes"),
        None => format!("{verb}… {transferred} bytes"),
    }
}

/// Pull a query parameter out of a redirect URL (tiny, dependency-free) — used to read the
/// OAuth `code` from the redirect the `oauth` plugin returns.
fn query_param(url: &str, key: &str) -> Option<String> {
    let query = url.split_once('?').map(|(_, q)| q)?;
    query.split('&').find_map(|pair| {
        let (k, v) = pair.split_once('=')?;
        (k == key).then(|| v.to_string())
    })
}

#[derive(Default)]
pub struct FadeHouse;

impl MobilerApp for FadeHouse {
    type Event = Msg;
    type Model = Model;

    fn update(&self, msg: Msg, model: &mut Model, cx: &mut Cx<Msg>) {
        match msg {
            Msg::SelectTab(t) => model.tab = t,
            Msg::OpenNavCheck => model.nav_check = NavCheck::Pushed,
            Msg::OpenNavCheckInTab => model.nav_check = NavCheck::InTab,
            Msg::OpenNavCheckDeeper => model.nav_check = NavCheck::Deeper,
            Msg::CloseNavCheck => model.nav_check = NavCheck::Off,
            Msg::SelectCategory(c) => model.category = c,
            Msg::SelectAudience(a) => model.audience = a,
            Msg::SelectService(i) => model.selected_service = Some(i),
            Msg::DeselectService => model.selected_service = None,
            Msg::OpenService(i) => {
                model.open_service = Some(i as usize);
                model.user_rating = 0;
            }
            Msg::CloseSheet => model.open_service = None,
            Msg::Rate(stars) => model.user_rating = u32::from(stars) * 10,
            Msg::ConfirmBooking => {
                let name = model.open_service.and_then(|i| model.services.get(i)).map(|s| s.name).unwrap_or("");
                cx.toast(format!("Booked “{name}” ✓"));
                model.open_service = None;
            }
            Msg::Notifications => cx.toast("No new notifications"),
            // The FAB "book a cut" flow: native date picker → native time picker →
            // confirm dialog. Each step is a request/response capability; the response
            // comes back as the next Msg, and an empty string means the user cancelled.
            Msg::Book => {
                model.pending_date = None;
                model.pending_time = None;
                // Keeps its own per-call "Next" (overriding the scaffold's `done`) to show
                // precedence: a label on the specific call always wins over `ShellLabels`.
                cx.pick_date_with(
                    Picker::new().title("Pick a day").confirm_label("Next").cancel_label("Not now"),
                    |r| Msg::DatePicked(if r.ok { r.as_text().unwrap_or_default().to_string() } else { String::new() }),
                );
            }
            Msg::DatePicked(date) => {
                if date.is_empty() {
                    return; // cancelled the date picker
                }
                model.pending_date = Some(date);
                // No per-call confirm_label here: the scaffold's `ShellLabels.done` ("Pick")
                // shows on the accept button instead.
                cx.pick_time_with(
                    Picker::new().title("Pick a time").cancel_label("Back"),
                    |r| Msg::TimePicked(if r.ok { r.as_text().unwrap_or_default().to_string() } else { String::new() }),
                );
            }
            Msg::TimePicked(time) => {
                if time.is_empty() {
                    model.pending_date = None; // cancelled the time picker
                    return;
                }
                model.pending_time = Some(time.clone());
                let date = model.pending_date.clone().unwrap_or_default();
                cx.confirm_with(
                    Confirm::new("Confirm booking", format!("Book your visit for {date} at {time}?"))
                        .confirm_label("Book it")
                        .cancel_label("Not yet"),
                    |r| Msg::BookingDone(r.ok),
                );
            }
            Msg::BookingDone(ok) => {
                if ok {
                    let date = model.pending_date.clone().unwrap_or_default();
                    let time = model.pending_time.clone().unwrap_or_default();
                    cx.toast(format!("Booked for {date} at {time} ✓"));
                }
                model.pending_date = None;
                model.pending_time = None;
            }
            // A plain cx.confirm — no per-call labels, so the buttons come from the scaffold's
            // ShellLabels ("Sure" / "No thanks") in the shell.
            Msg::AskReschedule => cx.confirm("Reschedule?", "We'll open the booking flow.", |r| Msg::RescheduleAnswered(r.ok)),
            Msg::RescheduleAnswered(ok) => {
                if ok {
                    self.update(Msg::Book, model, cx);
                }
            }

            // --- Native capability demos ---
            Msg::PickClient => cx.plugin("contacts", "pick", "", |r| {
                Msg::GotClient(if r.ok { r.as_text().unwrap_or_default().to_string() } else { String::new() })
            }),
            Msg::GotClient(c) => {
                if !c.is_empty() {
                    model.client = c;
                }
            }
            Msg::AddToCalendar => {
                let title = model.open_service.and_then(|i| model.services.get(i)).map_or_else(
                    || "Fade House appointment".to_string(),
                    |s| format!("Fade House — {}", s.name),
                );
                let notes = if model.client.is_empty() {
                    "Booked via Fade House".to_string()
                } else {
                    format!("Client: {}", model.client)
                };
                let input = serde_json::json!({ "title": title, "notes": notes }).to_string();
                cx.plugin("calendar", "add", input, |r| Msg::CalendarDone(r.as_text().unwrap_or_default().to_string()));
            }
            Msg::CalendarDone(s) => cx.toast(match s.as_str() {
                "saved" | "opened" => "Added to your calendar ✓".to_string(),
                _ => "Calendar not updated".to_string(),
            }),
            Msg::FindNearest => cx.plugin("geolocation", "get", "", |r| {
                Msg::GotLocation(if r.ok { r.as_text().unwrap_or_default().to_string() } else { String::new() })
            }),
            Msg::GotLocation(loc) => {
                if loc.is_empty() {
                    cx.toast("Location unavailable — grant permission and retry");
                } else {
                    model.location = loc;
                    cx.toast("Found shops near you ✓");
                }
            }
            // Register a geofence around the shop + subscribe to enter/exit events. The shell posts a
            // local notification on a crossing AND buffers the event (launch-from-dead); we subscribe
            // here so a crossing that woke a dead process still reaches the core. No-ops gracefully
            // until `mobiler plugin add geofence`.
            Msg::EnableGeofence => {
                model.background_on = true;
                cx.plugin("geofence", "requestPermission", "", Msg::BackgroundAck);
                cx.plugin(
                    "geofence",
                    "add",
                    r#"{"id":"shop","lat":47.3769,"lng":8.5417,"radius":150,"notify_title":"Near Fade House","notify_body":"You're near the shop — drop in for a fresh cut"}"#,
                    Msg::BackgroundAck,
                );
                cx.subscribe("geofence", "geofence", "events", "", Msg::BackgroundEvent);
            }
            // Schedule a periodic background wake + subscribe to it. OS-throttled (best-effort).
            Msg::EnableBackgroundFetch => {
                cx.plugin(
                    "background-fetch",
                    "schedule",
                    r#"{"id":"availability","min_interval_seconds":3600,"notify_title":"Fade House","notify_body":"New slots may be available"}"#,
                    Msg::BackgroundAck,
                );
                cx.subscribe("background-fetch", "background-fetch", "events", "", Msg::BackgroundEvent);
            }
            Msg::BackgroundAck(resp) => {
                // Surface a hint when an op can't proceed (e.g. "permission requested — try again",
                // "enable Allow all the time", or "plugin not available" on web / before plugin add).
                if !resp.ok {
                    if let Some(text) = resp.as_text().filter(|t| !t.is_empty()) {
                        cx.toast(text.to_string());
                    }
                }
            }
            Msg::BackgroundEvent(resp) => {
                // {"type":"geofence","id":..,"event":"enter"|"exit"} / {"type":"location",..} / {"type":"fetch",..}
                if resp.ok {
                    model.background_last = resp.as_text().unwrap_or_default().to_string();
                }
            }
            Msg::CheckSignal => cx.plugin("connectivity", "status", "", |r| Msg::GotSignal(r.as_text().unwrap_or_default().to_string())),
            Msg::GotSignal(s) => model.signal = s,
            Msg::ReadMotion => cx.plugin("sensors", "read", "accelerometer", |r| {
                Msg::GotMotion(if r.ok { r.as_text().unwrap_or_default().to_string() } else { String::new() })
            }),
            Msg::GotMotion(m) => {
                model.device = if m.is_empty() { "accelerometer: unavailable".into() } else { format!("accelerometer: {m}") };
            }
            Msg::RecordAudio => {
                model.device = "Recording 3s…".into();
                cx.plugin("audio", "record", "3", |r| {
                    Msg::Recorded(if r.ok { r.as_text().unwrap_or_default().to_string() } else { String::new() })
                });
            }
            Msg::Recorded(uri) => {
                if uri.is_empty() {
                    model.device = "Record failed (grant mic permission, then retry)".into();
                } else {
                    model.last_audio = Some(uri);
                    model.device = "Recorded 3s ✓ — tap Play".into();
                }
            }
            Msg::PlayAudio => {
                if let Some(uri) = model.last_audio.clone() {
                    cx.plugin("audio", "play", uri, |r| Msg::Played(r.as_text().unwrap_or_default().to_string()));
                } else {
                    cx.toast("Record something first");
                }
            }
            Msg::Played(s) => model.device = format!("Playback: {s}"),

            // --- Get in touch / voice / review / share (composer, tts, review, sharefile, video) ---
            Msg::EmailShop => {
                let input = serde_json::json!({
                    "to": "hello@fadehouse.example",
                    "subject": "Booking enquiry",
                    "body": "Hi Fade House,\n\nI'd like to book an appointment.",
                })
                .to_string();
                cx.plugin("composer", "email", input, |r| {
                    Msg::Notify(if r.ok {
                        "Opening your mail app…".into()
                    } else {
                        "No mail app set up to handle email on this device".into()
                    })
                });
            }
            Msg::Dismissed => {}
            Msg::DialShop => cx.open_url_then("tel:+15551234567", |r| Msg::Dialed(r.ok, r.as_text().unwrap_or_default().to_string())),
            Msg::Dialed(ok, reason) => {
                // Say why only when it's the device (or the browser), not when the user cancelled.
                let text = match (ok, reason.as_str()) {
                    (true, _) | (false, "cancelled") => None,
                    (false, "blocked") => Some("Allow pop-ups to place calls"),
                    (false, _) => Some("This device can't place calls"),
                };
                if let Some(t) = text {
                    cx.snackbar(Snackbar::new(t), |_| Msg::Dismissed);
                }
            }
            Msg::CallShop => {
                let input = serde_json::json!({ "number": "+15551234567" }).to_string();
                cx.plugin("composer", "call", input, |r| {
                    Msg::Notify(if r.ok { "Opening the dialer…".into() } else { "Can't place a call on this device".into() })
                });
            }
            Msg::SpeakBooking => {
                let text = match (model.pending_date.as_deref(), model.pending_time.as_deref()) {
                    (Some(d), Some(t)) => format!("Your next visit is on {d} at {t}."),
                    _ => "You have no upcoming bookings. Tap the calendar button to book a cut.".to_string(),
                };
                cx.plugin("tts", "speak", text, |r| {
                    Msg::Notify(if r.ok { "Speaking your booking aloud 🔊".into() } else { "Couldn't speak right now".into() })
                });
            }
            // The StoreKit / Play review prompt is system rate-limited and is suppressed in
            // TestFlight / dev builds — it only appears in store-distributed builds.
            Msg::RequestReview => cx.plugin("review", "request", "", |r| {
                Msg::Notify(if r.ok {
                    "Review requested (the prompt only shows in App Store builds)".into()
                } else {
                    "Review unavailable".into()
                })
            }),
            Msg::RecordVideo => {
                model.device = "Opening camera…".into();
                cx.plugin("video", "record", "", |r| {
                    Msg::VideoRecorded(if r.ok { r.as_text().unwrap_or_default().to_string() } else { String::new() })
                });
            }
            Msg::VideoRecorded(uri) => {
                if uri.is_empty() {
                    model.device = "No video recorded".into();
                } else {
                    model.last_video = Some(uri);
                    model.device = "Recorded a clip ✓ — tap Share clip".into();
                }
            }
            Msg::ShareClip => {
                if let Some(uri) = model.last_video.clone().or_else(|| model.last_audio.clone()) {
                    cx.plugin("sharefile", "file", uri, |r| Msg::Shared(r.as_text().unwrap_or_default().to_string()));
                } else {
                    cx.toast("Record a video or audio clip first");
                }
            }
            Msg::SharePoster => {
                let input = serde_json::json!({ "source": POSTER_URL, "mime": "image/png", "name": POSTER_NAME, "text": "Book at Fade House" });
                cx.plugin("sharefile", "file", input.to_string(), |r| Msg::PosterDone(r.ok, r.as_text().unwrap_or_default().to_string()));
            }
            Msg::SavePoster => {
                let input = serde_json::json!({ "source": POSTER_URL, "name": POSTER_NAME });
                cx.plugin("saveimage", "save", input.to_string(), |r| Msg::PosterDone(r.ok, r.as_text().unwrap_or_default().to_string()));
            }
            Msg::PosterDone(ok, reply) => cx.toast(match (ok, reply.as_str()) {
                (true, "saved") => "Saved to Photos ✓".to_string(),
                (true, "downloaded") => "Downloaded ✓".to_string(),
                (true, _) => "Shared ✓".to_string(),
                (false, "cancelled") => "Share cancelled".to_string(),
                (false, r) if r.starts_with("denied") => "Allow photo access in Settings to save".to_string(),
                (false, r) => format!("Couldn't do that ({})", r.split(':').next().unwrap_or(r)),
            }),
            Msg::Shared(s) => cx.toast(match s.as_str() {
                "shared" => "Shared ✓".to_string(),
                _ => "Share cancelled".to_string(),
            }),
            Msg::Notify(s) => cx.toast(s),

            // --- Bookings tab: Chart / Calendar / SwipeAction / pull-to-refresh ---
            Msg::RefreshBookings => {
                model.refreshing = true;
                // No real backend — simulate a reload that clears the flag (a real app would
                // resolve `BookingsRefreshed` from an http/plugin response).
                cx.plugin("connectivity", "status", "", |_| Msg::BookingsRefreshed);
            }
            Msg::BookingsRefreshed => {
                model.refreshing = false;
                cx.toast("Bookings up to date ✓");
            }
            Msg::PickDay(d) => {
                model.picked_day = Some(d);
                cx.toast(format!("Selected day {d}"));
            }
            Msg::CancelBooking(i) => {
                let i = i as usize;
                if i < model.bookings.len() {
                    let b = model.bookings.remove(i);
                    let next = model.bookings.get(i).cloned();
                    // A snackbar with Undo (cx.snackbar), above the tab bar and the FAB.
                    let text = format!("Cancelled {b}");
                    cx.snackbar(Snackbar::new(text).action("Undo"), move |r| Msg::UndoCancel { undo: r.ok, index: i, booking: b, next });
                }
            }
            Msg::UndoCancel { undo, index, booking, next } => {
                if undo {
                    // Back before the booking that followed it, if that's still there; else its old slot.
                    let at = next
                        .and_then(|n| model.bookings.iter().position(|x| *x == n))
                        .unwrap_or_else(|| index.min(model.bookings.len()));
                    model.bookings.insert(at, booking);
                }
            }
            // The destructive "Cancel next booking" button asks first, naming the action on the
            // confirm button (cx.confirm_with) instead of a generic OK / Cancel.
            Msg::AskCancelNext => cx.confirm_with(
                Confirm::new("Cancel your next booking?", "Your barber will be notified.")
                    .confirm_label("Cancel booking")
                    .cancel_label("Keep it")
                    .destructive(),
                |r| Msg::CancelNextAnswered(r.ok),
            ),
            Msg::CancelNextAnswered(ok) => {
                if ok && !model.bookings.is_empty() {
                    let b = model.bookings.remove(0);
                    cx.toast(format!("Cancelled {b}"));
                }
            }

            // --- Profile "Notes & devices": sqlite / speech / bluetooth ---
            Msg::SaveNote => {
                let input = serde_json::json!({
                    "sql": "INSERT OR REPLACE INTO note(id, body) VALUES (1, ?)",
                    "args": [model.note],
                })
                .to_string();
                cx.plugin("sqlite", "exec", input, |r| {
                    Msg::Notify(if r.ok { "Note saved to SQLite ✓".into() } else { format!("Save failed: {}", r.as_text().unwrap_or_default()) })
                });
            }
            Msg::LoadNote => cx.plugin("sqlite", "query", "SELECT body FROM note WHERE id = 1", |r| {
                Msg::NoteLoaded(if r.ok { r.as_text().unwrap_or_default().to_string() } else { String::new() })
            }),
            Msg::NoteLoaded(json) => {
                // The sqlite plugin returns rows as a JSON array of {column: value} objects.
                let body = serde_json::from_str::<serde_json::Value>(&json)
                    .ok()
                    .and_then(|v| v.get(0).and_then(|r| r.get("body")).and_then(|b| b.as_str().map(String::from)));
                if let Some(b) = body {
                    model.saved_note = b.clone();
                    // Pre-fill the editable field too (so a restart shows the persisted note).
                    if model.note.is_empty() {
                        model.note = b;
                    }
                } else {
                    model.saved_note = "(no saved note yet)".to_string();
                }
            }
            Msg::DictateNote => cx.plugin("speech", "listen", "", |r| {
                Msg::Dictated(if r.ok { r.as_text().unwrap_or_default().to_string() } else { String::new() })
            }),
            Msg::Dictated(text) => {
                if text.is_empty() {
                    cx.toast("Didn't catch that");
                } else {
                    model.note = text;
                    cx.toast("Dictated ✓ — tap Save");
                }
            }
            Msg::ScanBt => {
                model.bt_status = "Scanning…".into();
                model.bt_denied = false;
                // Pass the plugin's output through on failure too, so the real reason shows.
                cx.plugin("bluetooth", "scan", "", |r| Msg::BtScanned(r.as_text().unwrap_or_default().to_string()));
            }
            Msg::BtScanned(out) => {
                if let Ok(serde_json::Value::Array(devs)) = serde_json::from_str::<serde_json::Value>(&out) {
                    model.bt_denied = false;
                    model.bt_status = format!("Found {} nearby device(s)", devs.len());
                } else {
                    // A failure message from the plugin (denied / off / unavailable).
                    model.bt_denied = out.contains("denied");
                    model.bt_status = match out.as_str() {
                        "denied" => "Bluetooth denied — re-enable it in Settings, then scan again.".into(),
                        "bluetooth off" => "Bluetooth is off — turn it on, then scan again.".into(),
                        "" => "Bluetooth unavailable (use a real device).".into(),
                        other => other.to_string(),
                    };
                }
            }
            // iOS won't re-show the permission prompt once denied — deep-link to the app's Settings.
            Msg::OpenAppSettings => cx.notify("browser", "open", "app-settings:"),

            // OAuth sign-in demo. A real flow points `url` at the provider's authorize endpoint;
            // here we use an httpbin 302 → our custom scheme, so the full redirect round-trip
            // (open browser → redirect → capture → return) runs end-to-end without an IdP. The
            // app's id (= redirect scheme on both platforms) is dev.mobiler.barbershop.
            Msg::OAuthLogin => {
                model.oauth_status = "Opening sign-in…".into();
                let url = "https://httpbin.org/redirect-to?url=dev.mobiler.barbershop%3A%2F%2Foauth%3Fcode%3Ddemo123&status_code=302";
                let input = format!(r#"{{"url":"{url}","scheme":"dev.mobiler.barbershop"}}"#);
                cx.plugin("oauth", "login", input, |r| Msg::OAuthDone(r.ok, r.as_text().unwrap_or_default().to_string()));
            }
            Msg::GotDeviceLocale(tag) => model.device_locale = tag,
            Msg::GotDeviceInfo(line) => model.device_info = line,
            Msg::SetAppearance(a) => model.appearance = a,
            Msg::SystemAppearance(v) => model.system_appearance = v,
            Msg::ToggleLive => {
                model.live_on = !model.live_on;
                if model.live_on {
                    model.live_count = 0;
                    // Subscribe to the built-in `ticker` stream: one event/second, each
                    // re-entering update as Msg::Tick — the streaming primitive in action.
                    cx.subscribe("ticker", "ticker", "start", "1000", |r| Msg::Tick(r.as_text().unwrap_or_default().to_string()));
                } else {
                    cx.unsubscribe("ticker");
                }
            }
            Msg::Tick(value) => {
                model.live_count += 1;
                model.live_last = value;
            }
            Msg::ToggleWs => {
                model.ws_on = !model.ws_on;
                if model.ws_on {
                    model.ws_last = "connecting…".to_string();
                    // Subscribe to a real echo WebSocket via the `websocket` plugin (streaming):
                    // the server greets on connect, then echoes — each frame re-enters as WsFrame.
                    cx.subscribe("ws", "websocket", "stream", "wss://echo.websocket.org", Msg::WsFrame);
                } else {
                    cx.unsubscribe("ws");
                }
            }
            Msg::WsFrame(resp) => {
                if resp.ok {
                    model.ws_last = resp.as_text().unwrap_or_default().to_string();
                } else {
                    model.ws_on = false;
                    // Surface the real close reason (the shell sends the error text) so a failure
                    // is diagnosable on-device, not just a generic "disconnected".
                    let text = resp.as_text().unwrap_or_default();
                    model.ws_last = if text.is_empty() || text == "closed" {
                        "disconnected".to_string()
                    } else {
                        format!("closed: {text}")
                    };
                }
            }
            Msg::FeedLoadMore => {
                // Append the next page until we hit the cap (6 pages = 60 items), then `has_more`
                // goes false and the shell stops firing.
                if model.feed.len() < 60 {
                    model.feed.extend(feed_page(model.feed.len() + 1));
                }
            }
            Msg::FeedRefresh => {
                model.feed = feed_page(1);
                model.feed.insert(0, "↻ refreshed".to_string());
                model.feed_refreshing = false;
            }
            Msg::EnablePush => {
                // Ask the OS for a device token AND subscribe to inbound pushes (a real app
                // subscribes at startup so a tap that launched the app isn't missed). Both no-op
                // gracefully until `mobiler plugin add push` + Firebase/APNs config are in place.
                model.push_token = "registering…".to_string();
                cx.plugin("push", "register", "", Msg::PushRegistered);
                cx.subscribe("push", "push", "events", "", Msg::PushEvent);
            }
            Msg::PushRegistered(resp) => {
                model.push_token = if resp.ok {
                    resp.as_text().unwrap_or_default().to_string() // {"token":"…","platform":"apns"|"fcm"} — POST to your backend
                } else {
                    format!("unavailable: {} (run `mobiler plugin add push`)", resp.as_text().unwrap_or_default())
                };
            }
            Msg::PushEvent(resp) => {
                if resp.ok {
                    model.push_last = resp.as_text().unwrap_or_default().to_string();
                }
            }
            // Analytics: identify the user + log a sample event. No-ops gracefully until
            // `mobiler plugin add analytics` + a Firebase config are in place.
            Msg::SendTestEvent => {
                model.analytics_status = "sending…".to_string();
                cx.plugin("analytics", "setUserProperty", r#"{"name":"audience","value":"men"}"#, Msg::AnalyticsAck);
                cx.plugin(
                    "analytics",
                    "logEvent",
                    r#"{"name":"demo_event","params":{"screen":"profile","value":1}}"#,
                    Msg::AnalyticsAck,
                );
            }
            Msg::TestCrash => cx.plugin("analytics", "testCrash", "", Msg::AnalyticsAck),
            Msg::AnalyticsAck(resp) => {
                model.analytics_status = if resp.ok {
                    "Event sent ✓".to_string()
                } else {
                    format!("unavailable: {} (run `mobiler plugin add analytics`)", resp.as_text().unwrap_or_default())
                };
            }
            // Reminders: local notifications that fire while the app is closed. Every op degrades
            // gracefully ("plugin not available" on web or before `mobiler plugin add notifications`).
            Msg::ReminderRequestPermission => {
                cx.plugin("notifications", "requestPermission", "", |r| Msg::ReminderAck("permission".into(), r))
            }
            Msg::ReminderStatus => {
                cx.plugin("notifications", "permissionStatus", "", |r| Msg::ReminderAck("status".into(), r))
            }
            // The core can't read the clock, so ask the shell for local wall time first (`cx.now`).
            Msg::ReminderIn2Min => cx.now(Msg::ReminderNow),
            Msg::ReminderNow(resp) => schedule_demo_reminder(model, &resp, None, cx),
            Msg::ReminderExactIn2Min => cx.now(Msg::ReminderExactNow),
            Msg::ReminderExactNow(resp) => schedule_demo_reminder(model, &resp, Some("exact"), cx),
            Msg::ReminderExactStatus => {
                cx.plugin("notifications", "exactAlarmStatus", "", |r| Msg::ReminderAck("exact status".into(), r))
            }
            Msg::ReminderExactSettings => cx.plugin("notifications", "openSettings", r#"{"page":"exact_alarms"}"#, |r| {
                Msg::ReminderAck("exact settings".into(), r)
            }),
            Msg::ReminderListPending => {
                cx.plugin("notifications", "listPending", "", |r| Msg::ReminderAck("pending".into(), r))
            }
            Msg::ReminderCancelAll => {
                cx.plugin("notifications", "cancelAll", "", |r| Msg::ReminderAck("cancel all".into(), r))
            }
            Msg::ReminderAck(what, resp) => {
                let mut text = resp.as_text().unwrap_or_default().to_string();
                if what == "pending" && resp.ok {
                    // Keep the card short: the count on the status line, the JSON cut at ~160 chars.
                    let count = serde_json::from_str::<Vec<serde_json::Value>>(&text).map(|v| v.len()).unwrap_or(0);
                    model.reminders_pending = match text.char_indices().nth(160) {
                        Some((cut, _)) => format!("{}…", &text[..cut]),
                        None => text.clone(),
                    };
                    text = count.to_string();
                }
                model.reminders_status = match (resp.ok, text.is_empty()) {
                    (true, true) => format!("{what} ✓"),
                    (true, false) => format!("{what}: {text}"),
                    (false, _) => format!("{what} failed: {text}"),
                };
            }
            Msg::ReminderCheckPayload => {
                // The Ack's label keeps the instructions on the status line (it appends " ✓" or the error).
                cx.plugin("notifications", "schedule", payload_check_input(), |r| {
                    Msg::ReminderAck(format!("payload check #{PAYLOAD_CHECK_ID} in 20 s: background the app"), r)
                });
            }
            Msg::ReminderCheckFill => {
                let gen = model.start_check("fill to 64", 65, Some(FILL_BASE + 65));
                cancel_all_step(cx, gen);
                (1..=65).for_each(|i| schedule_far(cx, gen, FILL_BASE, i));
            }
            Msg::ReminderCheckReplan => {
                let gen = model.start_check("re-plan 40", 40, None);
                // In order: how many are pending now (the near-limit condition), cancelAll, 40 schedules.
                cx.plugin("notifications", "listPending", "", move |r| Msg::ReminderCheckBefore(gen, r));
                cancel_all_step(cx, gen);
                (1..=40).for_each(|i| schedule_far(cx, gen, REPLAN_BASE, i));
            }
            Msg::ReminderCheckOverlap => {
                let gen = model.start_check("overlap hour", 1, None);
                let input = serde_json::json!({
                    "id": OVERLAP_ID, "title": "Overlap hour", "body": "02:30 on the fall-back night",
                    "at": OVERLAP_AT, "payload": "overlap-check"
                });
                cx.plugin("notifications", "schedule", input.to_string(), move |r| Msg::ReminderCheckStep(gen, OVERLAP_ID, r));
            }
            Msg::ReminderCheckClear => {
                model.reminders_gen += 1;
                model.reminders_check = Check::default();
                cx.plugin("notifications", "cancelAll", "", |r| Msg::ReminderAck("clear checks".into(), r));
            }
            Msg::ReminderCheckStep(gen, id, resp) if gen == model.reminders_check.gen => {
                let text = resp.as_text().unwrap_or_default();
                let was_done = model.reminders_check.left == 0;
                if model.reminders_check.record(id, resp.ok, text) {
                    cx.plugin("notifications", "listPending", "", move |r| Msg::ReminderCheckListed(gen, r));
                } else if id == 0 && !resp.ok && was_done {
                    // The cancelAll reply came after the last schedule reply: add it to the shown result.
                    model.reminders_status.push_str(&format!("; cancelAll failed: {text}"));
                }
            }
            Msg::ReminderCheckBefore(gen, resp) if gen == model.reminders_check.gen => {
                let listed = serde_json::from_slice::<Vec<serde_json::Value>>(&resp.output).ok();
                model.reminders_check.before = Some(listed.filter(|_| resp.ok).map_or("?".to_string(), |v| v.len().to_string()));
            }
            Msg::ReminderCheckListed(gen, resp) if gen == model.reminders_check.gen => {
                let text = resp.as_text().unwrap_or_default();
                let entries = serde_json::from_str::<Vec<serde_json::Value>>(text).ok();
                let check = &model.reminders_check;
                let tail = match (&entries, resp.ok) {
                    (Some(v), true) if check.name == "overlap hour" => {
                        let entry = v.iter().find(|e| e["id"] == OVERLAP_ID);
                        format!("pending entry {}", entry.map_or("MISSING".to_string(), |e| e.to_string()))
                    }
                    (Some(v), true) => format!("pending: {}", v.len()),
                    _ => format!("listPending failed: {text}"),
                };
                model.reminders_status = format!("{}: {}; {tail}", check.name, check.summary());
            }
            // A reply of an earlier check run: ignore.
            Msg::ReminderCheckStep(..) | Msg::ReminderCheckBefore(..) | Msg::ReminderCheckListed(..) => {}
            Msg::ReminderEvent(resp) => {
                let line = if resp.ok {
                    reminder_event_line(resp.as_text().unwrap_or_default())
                } else {
                    format!("stream: {}", resp.as_text().unwrap_or_default())
                };
                model.reminders_log.insert(0, line);
                model.reminders_log.truncate(10);
            }
            Msg::BuyProduct(id) => cx.plugin("iap", "purchase", &id, Msg::StoreStarted),
            Msg::RestorePurchases => cx.plugin("iap", "restore", "", Msg::StoreStarted),
            Msg::StoreProducts(resp) => {
                if resp.ok {
                    model.store_products = resp.as_text().unwrap_or_default().to_string(); // JSON array: [{id,title,price,type},…]
                }
            }
            Msg::StoreStarted(_) => {} // thin ack — the real transaction arrives on StoreTxn
            Msg::StoreTxn(resp) => {
                if resp.ok {
                    // A real app POSTs resp.output's signed `payload` to its backend, then grants +
                    // finishes. Here we just surface the transaction.
                    model.store_last = resp.as_text().unwrap_or_default().to_string();
                }
            }
            // Drive the controllable Widget::Video (play/pause via the app-owned `playing` field;
            // seek by setting `video_seek_ms`; position arrives in `fn input`).
            Msg::VideoPlay => { model.video_playing = true; model.video_ended = false; }
            Msg::VideoPause => model.video_playing = false,
            Msg::VideoRestart => { model.video_seek_ms = 0; model.video_playing = true; model.video_ended = false; }
            Msg::VideoEnded => { model.video_playing = false; model.video_ended = true; }
            Msg::VideoCycleRate => {
                model.video_rate = if model.video_rate < 1.25 { 1.5 } else if model.video_rate < 1.75 { 2.0 } else { 1.0 };
            }
            Msg::VideoToggleMute => model.video_muted = !model.video_muted,
            Msg::VideoToggleCaptions => model.video_captions = !model.video_captions,
            Msg::VideoTogglePip => model.video_pip = !model.video_pip,
            Msg::PlaylistPlay => model.playlist_playing = true,
            Msg::PlaylistPause => model.playlist_playing = false,
            // Select a track without auto-playing — Play/Pause control playback.
            Msg::PlaylistJump(i) => model.playlist_seek_index = i,
            Msg::PlaylistEnded => model.playlist_playing = false,
            Msg::SystemEvent(resp) => {
                if let Ok(v) = serde_json::from_str::<serde_json::Value>(resp.as_text().unwrap_or_default()) {
                    match v.get("type").and_then(|t| t.as_str()) {
                        Some("deeplink") => {
                            if let Some(url) = v.get("url").and_then(|u| u.as_str()) {
                                model.last_deeplink = url.to_string();
                                // Minimal routing: a "promo" deep link jumps to the Profile tab (where
                                // this card lives). Gated on the path so a plain web page-load (whose
                                // URL is also delivered here) doesn't force-navigate. Real apps route
                                // by the URL's full path/query.
                                if url.contains("promo") { model.tab = Tab::Profile; }
                            }
                        }
                        Some("lifecycle") => {
                            if let Some(state) = v.get("state").and_then(|s| s.as_str()) {
                                model.app_state = state.to_string();
                                if state == "active" { model.fg_count += 1; }
                            }
                        }
                        _ => {}
                    }
                }
            }
            // `files` plugin round-trip: write a note → read it back → list → download a sample →
            // export to the system save picker. One result handler updates the status line.
            Msg::FilesWrite => cx.plugin("files", "write", r#"{"path":"demo/note.txt","content":"Hello from Fade House"}"#, Msg::FilesResult),
            Msg::FilesRead => cx.plugin("files", "read", r#"{"path":"demo/note.txt"}"#, Msg::FilesResult),
            Msg::FilesList => cx.plugin("files", "list", r#"{"dir":"demo"}"#, Msg::FilesResult),
            Msg::FilesDownload => cx.plugin("files", "download", r#"{"url":"https://www.w3.org/robots.txt","path":"demo/robots.txt"}"#, Msg::FilesResult),
            Msg::FilesExport => cx.plugin("files", "export", r#"{"path":"demo/note.txt","name":"FadeHouse.txt"}"#, Msg::FilesResult),
            Msg::FilesResult(r) => {
                model.files_status = if r.ok {
                    let text = r.as_text().unwrap_or_default();
                    let out = if text.len() > 80 { format!("{}…", &text[..80]) } else { text.to_string() };
                    format!("ok — {out}")
                } else {
                    format!("error — {}", r.as_text().unwrap_or_default())
                };
            }
            Msg::OAuthDone(ok, output) => {
                model.oauth_status = if ok {
                    match query_param(&output, "code") {
                        Some(code) => format!("Signed in ✓ — got auth code: {code}"),
                        None => format!("Redirected: {output}"),
                    }
                } else {
                    format!("Sign-in cancelled/failed: {output}")
                };
            }

            // --- "Send a file" card: streaming upload + download round trip ---
            // Pick a photo (the bundled `photo` plugin — a real file handle on every shell: a
            // `blob:` URL on web, a local file/content URI on iOS/Android).
            Msg::PickForUpload => {
                // `Cx::subscribe` must be called once per key — a transfer already in flight
                // (`transfer_pct` is `Some` from `Picked` until the terminal `UpDone`/`DlDone`)
                // owns "bx-up"/"bx-dl" already, so ignore a repeat tap rather than starting a
                // second source that would abandon the live one and stomp its progress events.
                if model.transfer_pct.is_some() {
                    return;
                }
                model.transfer_note = "Choose a photo…".to_string();
                // A server-friendly upload (ADR-0045): JPEG, longest side 2048 px, at most 4 MB, no GPS.
                cx.pick_photo_with(PhotoOptions::new().jpeg().max_dimension(2048).max_bytes(4 * 1024 * 1024), Msg::Picked);
            }
            Msg::Picked(picked) => {
                let photo = match picked {
                    Ok(p) => p,
                    Err(e) => {
                        model.transfer_note = match e {
                            PhotoError::Cancelled => "Cancelled.".to_string(),
                            PhotoError::TooLarge => "That photo can't be made small enough to send.".to_string(),
                            PhotoError::UnsupportedImage => "That image format isn't supported on this device.".to_string(),
                            PhotoError::Unavailable => "No photo picker on this device.".to_string(),
                            PhotoError::Failed(why) => format!("Couldn't prepare the photo ({why})."),
                        };
                        return;
                    }
                };
                model.transfer_pct = Some(0);
                model.transfer_note = format!("Uploading {}×{} {} ({:.1} MB)…", photo.width, photo.height, photo.mime, photo.bytes as f64 / 1_048_576.0);
                let ext = match photo.mime.as_str() { "image/png" => "png", "image/webp" => "webp", _ => "jpg" };
                // `cx.upload` streams progress + a final status over the `transfer` primitive via the
                // native `transfer` plugin on iOS/Android and `FormData` on web. `.multipart("file")`
                // sends this as `multipart/form-data` (flips the default PUT to POST) with a
                // "source" text field. The filename and content type come from the Photo: the inferred
                // default name is useless on every shell (a picker media id on Android, a `blob:` UUID
                // on web, a temp name on iOS).
                cx.upload(UPLOAD_URL, photo.handle).multipart("file").filename(format!("photo.{ext}")).file_content_type(photo.mime).field("source", "barbershop").start("bx-up", |ev| match ev {
                    TransferEvent::Progress { transferred, total } => Msg::UpProgress { transferred, total },
                    TransferEvent::Done { outcome, .. } => Msg::UpDone(outcome.status().unwrap_or(0), outcome.body().len()),
                });
            }
            Msg::UpProgress { transferred, total } => {
                model.transfer_pct = transfer_pct(transferred, total);
                model.transfer_note = transfer_note("Uploading", transferred, total);
            }
            Msg::UpDone(status, reply) => {
                cx.unsubscribe("bx-up");
                if status == 200 {
                    model.transfer_pct = Some(0);
                    model.transfer_note = format!("Uploaded ✓ (server replied {reply} bytes) — fetching it back…");
                    cx.download(DOWNLOAD_URL, "att.bin").start("bx-dl", |ev| match ev {
                        TransferEvent::Progress { transferred, total } => Msg::DlProgress { transferred, total },
                        TransferEvent::Done { outcome, handle } => Msg::DlDone { handle, status: outcome.status().unwrap_or(0) },
                    });
                } else {
                    model.transfer_pct = None;
                    model.transfer_note = format!("Upload failed (status {status}).");
                }
            }
            Msg::DlProgress { transferred, total } => {
                model.transfer_pct = transfer_pct(transferred, total);
                model.transfer_note = transfer_note("Downloading it back", transferred, total);
            }
            Msg::DlDone { handle, status } => {
                cx.unsubscribe("bx-dl");
                model.transfer_pct = None;
                model.transfer_note = if status == 200 {
                    format!("Round trip complete ✓ — saved to {}", handle.as_deref().unwrap_or("(no handle)"))
                } else {
                    format!("Download failed (status {status}).")
                };
            }
        }
    }

    /// Ensure the note table exists, then load any saved note so it shows on launch/restart
    /// (the data persists in SQLite; the model doesn't, so we re-read it at startup).
    fn init(&self, _model: &mut Model, cx: &mut Cx<Msg>) {
        cx.plugin(
            "sqlite",
            "exec",
            "CREATE TABLE IF NOT EXISTS note(id INTEGER PRIMARY KEY, body TEXT)",
            |_| Msg::LoadNote,
        );
        // Detect the device's preferred locale (built-in `device` capability) so the
        // formatting card can show it — works on iOS, Android, and web.
        cx.device_locale(|r| Msg::GotDeviceLocale(r.as_text().unwrap_or_default().to_string()));
        // The phone's OS version and model (a support line, e.g. "Android 13 · samsung SM-A325F").
        cx.device_info(|info| Msg::GotDeviceInfo(info.map(|d| device_line(&d)).unwrap_or_default()));
        // The OS light/dark setting, live (current value first) — shown under Home's appearance control.
        cx.subscribe_appearance("appearance", |r| Msg::SystemAppearance(r.as_text().unwrap_or_default().to_string()));
        // In-app purchase (`iap` plugin): subscribe to the transactions stream at startup (the single
        // source of truth) + load product metadata for the Store card. No-ops gracefully until
        // `mobiler plugin add iap`. iOS sim-tests against demos/barbershop/iOS/Products.storekit.
        cx.subscribe("iap", "iap", "transactions", "", Msg::StoreTxn);
        // Built-in `system` stream: deep-link URLs + app lifecycle (foreground/background). A
        // launch deep-link is buffered and arrives as the first event on subscribe.
        cx.subscribe("system", "system", "events", "", Msg::SystemEvent);
        // Local reminders (`notifications` plugin): subscribe at startup so the tap that launched
        // the app (buffered natively) and snoozes/dismissals made while it was closed arrive.
        cx.subscribe("notifications", "notifications", "events", "", Msg::ReminderEvent);
        cx.plugin("iap", "products", r#"["com.fadehouse.tip","com.fadehouse.pro","com.fadehouse.premium"]"#, Msg::StoreProducts);
    }

    fn input(&self, id: &str, value: InputValue, model: &mut Model, _cx: &mut Cx<Msg>) {
        match value {
            InputValue::Text(t) => match id {
                "search" => model.search = t,
                "note" => model.note = t,
                "email" => model.email = t,
                "phone" => model.phone = t,
                "password" => model.password = t,
                "bio" => model.bio = t,
                // The Map widget reports a map tap as "lat,lng" on "{id}.tap" and a marker tap as the
                // marker id on "{id}.marker".
                "shop-map.tap" => model.map_last = format!("Tapped {t}"),
                "shop-map.marker" => model.map_last = format!("Marker: {t}"),
                _ => {}
            },
            // The Video widget reports its current position (ms) ~1/sec via the input mechanism, plus
            // transport state on suffixed ids ("{id}.duration" / ".state" / ".buffered" / ".index").
            // `seek_to_ms`/`seek_index` are edge-triggered (the shell acts only when the value
            // CHANGES), so clear them back to -1 once consumed — otherwise a second Restart / re-tap
            // of the same track sends an unchanged value and is ignored.
            InputValue::Int(ms) if id == "intro" => {
                model.video_pos_ms = ms;
                if model.video_seek_ms >= 0 { model.video_seek_ms = -1; }
            }
            InputValue::Int(d) if id == "intro.duration" => model.video_duration_ms = d,
            InputValue::Int(s) if id == "intro.state" => model.video_state = s,
            InputValue::Int(i) if id == "playlist.index" => {
                model.playlist_index = i;
                if model.playlist_seek_index >= 0 { model.playlist_seek_index = -1; }
            }
            InputValue::Bool(on) => match id {
                "large_controls" => model.large_controls = on,
                "glass_tabs" => model.glass_tabs = on,
                "serbian_calendar" => model.serbian_calendar = on,
                _ => {}
            },
            _ => {}
        }
    }

    fn view(&self, model: &Model) -> Widget {
        // Brand: warm brass on a dark shell — the classic barbershop look.
        let theme = Theme {
            seed: Rgb::new(0xC8, 0x8A, 0x3C),
            accent: Some(Rgb::new(0xE0, 0x6A, 0x2C)), // warm orange — for the brand gradient
            corner: Corner::Medium,
            density: if model.large_controls { Density::Large } else { Density::Comfortable },
            // Space Grotesk titles + Roboto body, from mobiler.toml [fonts] (synced by the CLI).
            font: FontFamily::Custom,
            palette: Some(moj_termin_palette()),
            type_scale: Some(moj_termin_type_scale()),
            shapes: Some(moj_termin_shapes()),
        };
        let tabs = vec![
            tab_icon("Home", Icon::Home, model.tab == Tab::Home, Msg::SelectTab(Tab::Home)),
            tab_icon("Services", Icon::Scissors, model.tab == Tab::Services, Msg::SelectTab(Tab::Services)),
            with_tab_count(
                tab_icon("Bookings", Icon::Calendar, model.tab == Tab::Bookings, Msg::SelectTab(Tab::Bookings)),
                model.upcoming_count(),
                format!("{} upcoming", model.upcoming_count()),
            ),
            tab_icon("Feed", Icon::Menu, model.tab == Tab::Feed, Msg::SelectTab(Tab::Feed)),
            with_tab_dot(tab_icon("Profile", Icon::Person, model.tab == Tab::Profile, Msg::SelectTab(Tab::Profile)), "New offer"),
        ];
        let (title_text, body) = match model.tab {
            Tab::Home => ("Fade House", home(model)),
            Tab::Services => ("Services", services_screen(model)),
            Tab::Bookings => ("Bookings", bookings_screen(model)),
            Tab::Feed => ("Feed", feed_screen(model)),
            Tab::Profile => ("Profile", profile_screen(model)),
        };
        // Transition device check (ADR-0076): a pushed screen replaces the tab root until Done / back.
        if model.nav_check != NavCheck::Off {
            return with_theme(nav_check_screen(model.nav_check, tabs, model.appearance), theme);
        }
        // Themed Scaffold + icon tab bar + a "book now" floating action button.
        let mut root = with_extended_fab(with_appearance(scaffold(title_text, true, tabs, body), model.appearance), Icon::Calendar, "Book", Msg::Book);
        // The Bookings tab is pull-to-refresh (the app owns `refreshing`).
        if model.tab == Tab::Bookings {
            root = with_refresh(root, model.refreshing, Msg::RefreshBookings);
        }
        // iOS only: the tab bar floats as a glass capsule and the FAB is glass; elsewhere a no-op.
        if model.glass_tabs {
            root = with_ios_glass_tabs(root);
        }
        // A selected service pins its main actions at the bottom (with_bottom_bar): within thumb
        // reach however long the detail is. Wide buttons fill their equal cells on every shell.
        if model.tab == Tab::Services {
            if let Some(i) = model.selected_service {
                let wide = ButtonOpts::default().wide();
                root = with_bottom_bar(root, vec![
                    button_with("Book", ButtonStyle::Filled, Msg::OpenService(i), wide),
                    button_with("Call", ButtonStyle::Tonal, Msg::DialShop, wide),
                ]);
            }
        }
        // Tapping a service opens a booking bottom sheet (Sheet).
        if let Some(s) = model.open_service.and_then(|i| model.services.get(i)) {
            root = with_sheet(root, format!("Book {}", s.name), booking_sheet(s, model.user_rating, &model.client), Msg::CloseSheet);
        }
        // App-wide shell text: Fade House's own wording for text the shells draw themselves
        // (back buttons, web list controls, and the confirm/picker defaults below), in place
        // of the shells' English defaults.
        with_theme(
            with_labels(
                root,
                ShellLabels::new()
                    .back("Back to shop")
                    .load_more("Show more")
                    .refresh("Reload")
                    .ok("Sure")
                    .cancel("No thanks")
                    .done("Pick")
                    .pdf_error("Couldn't open the document")
                    .pdf_title("Shop price list")
                    .web_title("Shop website"),
            ),
            theme,
        )
    }
}

/// The pushed screens of the Profile "Transitions" card. `Pushed` is the requester's case: no tabs and one
/// wide bottom-bar button, popping back to a tab root. `InTab` keeps the tab bar (a push inside a tab).
fn nav_check_screen(which: NavCheck, tabs: Vec<mobiler_core::Tab>, appearance: Appearance) -> Widget {
    let rows = |what: &str| {
        column(
            (1..=8)
                .map(|i| text(format!("{what} row {i}: watch the bars and this text during the transition.")))
                .collect(),
        )
    };
    match which {
        NavCheck::InTab => with_appearance(
            scaffold_back("Transition check (tab)", true, tabs, rows("In-tab"), Msg::CloseNavCheck),
            appearance,
        ),
        NavCheck::Deeper => {
            let mut w = with_appearance(
                scaffold_back("Transition check (deeper)", true, vec![], rows("Deeper"), Msg::OpenNavCheck),
                appearance,
            );
            if let Widget::Scaffold { depth, .. } = &mut w {
                *depth = 3;
            }
            w
        }
        _ => {
            let body = column(vec![button("Push deeper", ButtonStyle::Tonal, Msg::OpenNavCheckDeeper), rows("Pushed")]);
            with_bottom_bar(
                with_appearance(scaffold_back("Transition check", true, vec![], body, Msg::CloseNavCheck), appearance),
                vec![button_with("Done", ButtonStyle::Filled, Msg::CloseNavCheck, ButtonOpts::default().wide())],
            )
        }
    }
}

fn booking_sheet(s: &Service, user_rating: u32, client: &str) -> Widget {
    // Client line: pick from the device contacts (contacts plugin).
    let client_line = if client.is_empty() {
        button("Pick client from contacts", ButtonStyle::Outlined, Msg::PickClient)
    } else {
        row(vec![emphasis(format!("Client: {client}")), button("Change", ButtonStyle::Text, Msg::PickClient)])
    };
    column(vec![
        // Where the user is in the flow: the caption and segments are one element, spoken once as
        // "Step 2 of 3" (with_step_caption, not a separate text).
        with_step_caption(steps(3, 2)),
        // The service photo as a wide banner above its details (in a row, a full-width image
        // pushed the name and price off the edge).
        image(s.image, ImageShape::Rounded, ImageRatio::Wide),
        row(vec![title(s.name), text(s.price), rating(tenths(s.rating), 5)]),
        spacer(Spacing::Sm),
        client_line,
        spacer(Spacing::Sm),
        emphasis("Rate your last visit"),
        // Tappable star rating (Rating with on_rate) — one event per star.
        rating_input(user_rating, 5, vec![Msg::Rate(1), Msg::Rate(2), Msg::Rate(3), Msg::Rate(4), Msg::Rate(5)]),
        spacer(Spacing::Sm),
        row(vec![
            button("Confirm booking", ButtonStyle::Filled, Msg::ConfirmBooking),
            // Add the appointment to the device calendar (calendar plugin).
            button("Add to calendar", ButtonStyle::Outlined, Msg::AddToCalendar),
        ]),
    ])
}

fn barbers_scroller(model: &Model) -> Widget {
    // "Our barbers" — a horizontally-scrolling rail (Scroller) of Avatars.
    scroller(
        model
            .barbers
            .iter()
            .map(|b| {
                column(vec![
                    avatar_status(b.image, Tone::Success),
                    emphasis(b.name),
                    caption(b.specialty),
                    rating(tenths(b.rating), 5),
                ])
            })
            .collect(),
    )
}

fn category_carousel(model: &Model) -> Widget {
    // A horizontally-scrolling chip rail (Scroller) — more categories than fit on one row.
    let categories = ["All", "Hair", "Beard", "Combo", "Shave", "Kids", "Color"];
    scroller_hinted(
        categories
            .iter()
            .map(|c| chip((*c).to_string(), model.category.as_str() == *c, Msg::SelectCategory((*c).to_string())))
            .collect(),
    )
}

fn audience_segmented(model: &Model) -> Widget {
    // A single-choice segmented control (Segmented).
    segmented(vec![
        segment("Men", model.audience == Audience::Men, Msg::SelectAudience(Audience::Men)),
        segment("Women", model.audience == Audience::Women, Msg::SelectAudience(Audience::Women)),
        segment("Kids", model.audience == Audience::Kids, Msg::SelectAudience(Audience::Kids)),
    ])
}

/// The Moj Termin design's colour tokens (the appointments app) — dark is the default set. The light
/// set leaves `on_primary`, `fab`, `on_fab` and `scrim` unset: those keep the shell's own colours.
fn moj_termin_palette() -> Palette {
    let pair = |c: u32, on: u32| Some(TonePair::new(Rgb::hex(c), Rgb::hex(on)));
    let dark = ColorRoles {
        background: Some(Rgb::hex(0x231f20)),
        surface: Some(Rgb::hex(0x2e3434)),
        surface_bar: Some(Rgb::hex(0x2c2828)),
        surface_muted: Some(Rgb::hex(0x3a3534)),
        on_surface: Some(Rgb::hex(0xf4ecd6)),
        on_surface_variant: Some(Rgb::hex(0xb3ab9c)),
        outline: Some(Rgb::hex(0x6a6462)),
        outline_variant: Some(Rgb::hex(0x4a4442)),
        primary: Some(Rgb::hex(0x1f8276)),
        on_primary: Some(Rgb::hex(0xffffff)),
        primary_text: Some(Rgb::hex(0x6fcbbb)),
        secondary_container: Some(Rgb::hex(0x314a48)),
        on_secondary_container: Some(Rgb::hex(0xd6ece8)),
        fab: Some(Rgb::hex(0xb4d5d1)),
        on_fab: Some(Rgb::hex(0x10201e)),
        success: pair(0x233f2e, 0xa6dcb0),
        warning: pair(0x4a3222, 0xffc79e),
        danger: pair(0x4d2626, 0xffb4ab),
        info: pair(0x25324a, 0xc7d8ff),
        scrim: Some(Rgba::new(0, 0, 0, 82)),
        selection: Some(Rgb::hex(0x4fb3a4)),
        error: Some(Rgb::hex(0xff8f85)),
        error_fill: Some(Rgb::hex(0xc0392b)),
        on_error_fill: Some(Rgb::hex(0xffffff)),
        ..Default::default()
    };
    let light = ColorRoles {
        selection: Some(Rgb::hex(0x1f8276)),
        error: Some(Rgb::hex(0xb3261e)),
        error_fill: Some(Rgb::hex(0xb3261e)),
        on_error_fill: Some(Rgb::hex(0xffffff)),
        background: Some(Rgb::hex(0xfaf7f0)),
        surface: Some(Rgb::hex(0xffffff)),
        surface_bar: Some(Rgb::hex(0xf0ebe1)),
        surface_muted: Some(Rgb::hex(0xe7e1d6)),
        on_surface: Some(Rgb::hex(0x231f20)),
        on_surface_variant: Some(Rgb::hex(0x645d55)),
        outline: Some(Rgb::hex(0x8a837b)),
        outline_variant: Some(Rgb::hex(0xd6cfc4)),
        primary: Some(Rgb::hex(0x1f8276)),
        primary_text: Some(Rgb::hex(0x146a60)),
        secondary_container: Some(Rgb::hex(0xd3e8e4)),
        on_secondary_container: Some(Rgb::hex(0x0f2b28)),
        success: pair(0xdcefdd, 0x1b5e20),
        warning: pair(0xffe5d3, 0x8a3a00),
        danger: pair(0xffdad6, 0x93000a),
        info: pair(0xdfe8ff, 0x1a2c52),
        ..Default::default()
    };
    Palette { light, dark }
}

/// The Moj Termin shapes: cards 12, pill buttons, FAB 16, sheet top 28, chips 8, pill badges, inputs 12.
fn moj_termin_shapes() -> Shapes {
    Shapes {
        card: Some(Radius::Dp(12)),
        button: Some(Radius::Pill),
        fab: Some(Radius::Dp(16)),
        sheet_top: Some(Radius::Dp(28)),
        chip: Some(Radius::Dp(8)),
        badge: Some(Radius::Pill),
        input: Some(Radius::Dp(12)),
    }
}

/// The Moj Termin type scale: the big time 36, sheet headings 24, screen titles 22 (display family);
/// body 16, secondary 14, captions 12 (body family).
fn moj_termin_type_scale() -> TypeScale {
    TypeScale {
        display: Some(TypeSpec::new(36, 700, FamilyRole::Display)),
        headline: Some(TypeSpec::new(24, 600, FamilyRole::Display)),
        title: Some(TypeSpec::new(22, 600, FamilyRole::Display)),
        subtitle: Some(TypeSpec::new(14, 500, FamilyRole::Body)),
        body: Some(TypeSpec::new(16, 400, FamilyRole::Body)),
        emphasis: Some(TypeSpec::new(16, 600, FamilyRole::Body)),
        caption: Some(TypeSpec::new(12, 400, FamilyRole::Body)),
    }
}

fn home(model: &Model) -> Widget {
    // Native: nearest-shop (geolocation) + connection status (connectivity).
    let nearby = if model.location.is_empty() && model.signal.is_empty() {
        caption("Find shops near you, or check your connection.")
    } else {
        let mut parts = Vec::new();
        if !model.location.is_empty() {
            parts.push(format!("📍 {}", model.location));
        }
        if !model.signal.is_empty() {
            parts.push(format!("signal: {}", model.signal));
        }
        caption(parts.join("   ·   "))
    };
    let hero = stack(
        BoxAlign::BottomStart,
        true,
        vec![
            with_a11y_role(a11y(image(HERO, ImageShape::Rounded, ImageRatio::Wide), "Barbershop interior"), A11yRole::Image),
            column(vec![
                title("Look sharp."),
                caption("Top barbers near you — book in seconds."),
                button("Book a cut", ButtonStyle::Filled, Msg::Book),
            ]),
        ],
    );
    column(vec![
        // Switches the palette's light/dark set (the Moj Termin design: dark by default).
        // The palette's light/dark set: forced, or following the OS (System).
        segmented(vec![
            segment("Light", model.appearance == Appearance::Light, Msg::SetAppearance(Appearance::Light)),
            segment("Dark", model.appearance == Appearance::Dark, Msg::SetAppearance(Appearance::Dark)),
            segment("System", model.appearance == Appearance::System, Msg::SetAppearance(Appearance::System)),
        ]),
        caption(format!("System: {}", if model.system_appearance.is_empty() { "…" } else { model.system_appearance.as_str() })),
        // The type scale's big display time + a headline (the Moj Termin booking screen).
        headline("Next booking"),
        display("12:00 – 12:45"),
        row(vec![
            column(vec![caption("Welcome back"), emphasis("Marcus")]),
            spacer(Spacing::Md),
            // Accessibility: an icon-only button has no text → give VoiceOver/TalkBack a name, hint, role.
            with_a11y_role(
                with_a11y_hint(a11y(icon_button(Icon::Bell, Msg::Notifications), "Notifications"), "Opens your alerts"),
                A11yRole::Button,
            ),
        ]),
        // Search bar (SearchField) — emits Input { id: "search", … }.
        search_field("search", "Search services…", model.search.as_str()),
        hero,
        // Brand-gradient promo banner (CardStyle::Brand — fills seed → accent).
        card_button(
            column(vec![title("20% off your first cut"), caption("New here? Book today and save.")]),
            CardStyle::Brand,
            Msg::Book,
        ),
        row(vec![
            button("Find nearest", ButtonStyle::Outlined, Msg::FindNearest),
            button("Check signal", ButtonStyle::Text, Msg::CheckSignal),
        ]),
        nearby,
        transfer_card(model),
        background_card(model),
        find_us_card(model),
        audience_segmented(model),
        category_carousel(model),
        subtitle("Our barbers"),
        barbers_scroller(model),
        subtitle("Popular services"),
        services_grid(model),
    ])
}

// "Send a file" card (Home tab) — a streaming upload + download round trip proving the Release B
// transfer primitive (`cx.upload`/`cx.download`) in a real app: pick a photo → POST it as
// `multipart/form-data` (a "file" part + a "source" text field) to a public echo endpoint with a
// live progress bar → GET a fixed payload back to prove the download leg too.
// Native multipart on every shell: iOS/Android move the bytes via the bundled `transfer` plugin
// (CLI 0.50), web builds the multipart body with `FormData`.
fn transfer_card(model: &Model) -> Widget {
    let status = if model.transfer_note.is_empty() {
        caption("Pick a photo, upload it, then fetch it straight back — with a live progress bar.")
    } else {
        caption(model.transfer_note.clone())
    };
    let button_label = if model.transfer_pct.is_some() { "Sending…" } else { "Send a file" };
    let mut items = vec![
        emphasis("Send a file"),
        caption("Streaming upload + download (cx.upload / cx.download) — the Release B transfer primitive."),
        button(button_label, ButtonStyle::Filled, Msg::PickForUpload),
    ];
    if let Some(pct) = model.transfer_pct {
        items.push(progress(Some(f32::from(pct) / 100.0)));
    }
    items.push(status);
    card(column(items), CardStyle::Outlined)
}

// "Places & background" card (Home tab) — background location + periodic wake, both riding the
// streaming primitive (geofence + background-fetch plugins). The core never runs in the background;
// the native shell monitors, posts a local notification, and buffers the event for the next foreground.
fn background_card(model: &Model) -> Widget {
    let status = if !model.background_last.is_empty() {
        emphasis(format!("Last event: {}", model.background_last))
    } else if model.background_on {
        caption("Monitoring — you'll get a notification near the shop.")
    } else {
        caption("Get notified near the shop, or refresh availability in the background.")
    };
    card(
        column(vec![
            subtitle("Places & background"),
            status,
            row(vec![
                button("Notify me near the shop", ButtonStyle::Outlined, Msg::EnableGeofence),
                button("Background refresh", ButtonStyle::Text, Msg::EnableBackgroundFetch),
            ]),
        ]),
        CardStyle::Outlined,
    )
}

// "Find us" — an interactive Widget::Map centered on the shop with a marker (iOS MapKit / Android
// MapLibre / web MapLibre-GL, no key). Tapping the marker or the map updates a status line via `input`.
fn find_us_card(model: &Model) -> Widget {
    let status = if model.map_last.is_empty() {
        caption("Tap the pin (or the map) to see coordinates.")
    } else {
        emphasis(model.map_last.clone())
    };
    card(
        column(vec![
            subtitle("Find us"),
            with_markers(
                map("shop-map", 47.3769, 8.5417, 14.0),
                vec![marker_titled("shop", 47.3769, 8.5417, "Fade House")],
            ),
            status,
        ]),
        CardStyle::Outlined,
    )
}

fn services_screen(model: &Model) -> Widget {
    // Master-detail (Widget::Split): the services list (primary) + the selected service's detail
    // (detail). On a tablet/landscape they sit side-by-side; on a phone, tapping a service shows the
    // detail full-screen with a back chevron. The detail's "Book" opens the existing booking sheet.
    let primary = column(vec![
        search_field("search", "Search services…", model.search.as_str()),
        audience_segmented(model),
        category_carousel(model),
        spacer(Spacing::Sm),
        services_grid(model),
    ]);
    let detail = match model.selected_service.and_then(|i| model.services.get(i as usize).map(|s| (i, s))) {
        Some((i, s)) => service_detail(i, s),
        None => card(caption("Select a service to see details."), CardStyle::Outlined),
    };
    split(primary, detail, model.selected_service.is_some(), Msg::DeselectService)
}

/// The detail pane of the Services master-detail — the selected service, with a Book button that
/// opens the booking sheet (the existing `OpenService` flow).
fn service_detail(index: u32, s: &Service) -> Widget {
    card(
        column(vec![
            image(s.image, ImageShape::Rounded, ImageRatio::Wide),
            title(s.name),
            row(vec![text(s.price), rating(tenths(s.rating), 5)]),
            badge(s.category, Tone::Info),
            caption("A fresh, sharp cut from the Fade House team."),
            button("Book this", ButtonStyle::Filled, Msg::OpenService(index)),
        ]),
        CardStyle::Outlined,
    )
}

fn services_grid(model: &Model) -> Widget {
    let cat = model.category.as_str();
    let q = model.search.to_lowercase();
    let cards: Vec<Widget> = model
        .services
        .iter()
        .enumerate()
        // Kids audience narrows to kids services; Men/Women show the full menu.
        .filter(|(_, s)| model.audience != Audience::Kids || s.name.contains("Kids"))
        .filter(|(_, s)| cat == "All" || s.category == cat)
        .filter(|(_, s)| q.is_empty() || s.name.to_lowercase().contains(&q))
        .map(|(i, s)| service_card(i as u32, s))
        .collect();
    if cards.is_empty() {
        return card(caption("No services match your search."), CardStyle::Outlined);
    }
    grid(cards)
}

fn service_card(index: u32, s: &Service) -> Widget {
    // Tap selects the service (master-detail); long-press is a quick-book shortcut
    // straight to the booking sheet (the `with_long_press` gesture builder).
    with_long_press(
        card_button(
            column(vec![
                image(s.image, ImageShape::Rounded, ImageRatio::Square),
                emphasis(s.name),
                row(vec![text(s.price), rating(tenths(s.rating), 5)]),
                badge(s.category, Tone::Info),
            ]),
            CardStyle::Filled,
            Msg::SelectService(index),
        ),
        Msg::OpenService(index),
    )
}

fn bookings_screen(model: &Model) -> Widget {
    // Visits-per-day, stacked by barber (Mon–Sun) — axis + legend on.
    let week = vec!["M".into(), "T".into(), "W".into(), "T".into(), "F".into(), "S".into(), "S".into()];
    let visits = stacked_bar_chart(
        vec![
            ChartSeries::new("Alex", vec![1.0, 2.0, 1.0, 2.0, 2.0, 3.0, 1.0]),
            ChartSeries::new("Sam", vec![1.0, 1.0, 0.0, 2.0, 1.0, 2.0, 1.0]).with_color(Rgb::new(0x3F, 0xA7, 0xD6)),
        ],
        week,
    );
    // Service mix this week (Donut) — each series is one slice.
    let mix = donut_chart(vec![
        ChartSeries::new("Cut", vec![18.0]),
        ChartSeries::new("Beard", vec![9.0]),
        ChartSeries::new("Shave", vec![5.0]),
        ChartSeries::new("Color", vec![3.0]),
    ]);
    // Today's progress toward the daily target (radial Gauge).
    let today = gauge_chart(ChartSeries::new("Bookings", vec![7.0]).with_goal(10.0));
    // Weekly goals as concentric progress Rings (fitness-style).
    let goals = rings_chart(vec![
        ChartSeries::new("Revenue", vec![1280.0]).with_goal(1500.0),
        ChartSeries::new("Bookings", vec![34.0]).with_goal(40.0),
        ChartSeries::new("New clients", vec![6.0]).with_goal(8.0),
    ]);
    // Localized month Calendar with 0–3 busy-dots per day. The toggle flips to Serbian
    // (Monday-first) September 2026 — 1 Sept is a Tuesday, so it sits under "U".
    let busy: Vec<u8> = (1..=31u8).map(|d| d % 4).collect();
    let month = if model.serbian_calendar {
        calendar_in(Locale::SrLatn, 2026, 9, model.picked_day, &busy, Msg::PickDay)
    } else {
        calendar_in(Locale::EnUs, 2026, 6, model.picked_day, &busy, Msg::PickDay)
    };
    // Upcoming bookings — swipe a row to reveal "Cancel" (SwipeAction).
    let rows: Vec<Widget> = if model.bookings.is_empty() {
        vec![caption("No upcoming bookings — pull to refresh or book a cut.")]
    } else {
        model
            .bookings
            .iter()
            .enumerate()
            .map(|(i, b)| {
                swipe_action(
                    card(emphasis(b.clone()), CardStyle::Filled),
                    vec![("Cancel", Tone::Danger, Msg::CancelBooking(i as u32))],
                )
            })
            .collect()
    };
    column(vec![
        caption("Pull down to refresh availability."),
        subtitle("This week"),
        card(visits, CardStyle::Outlined),
        row(vec![
            card(column(vec![caption("Service mix"), mix]), CardStyle::Outlined),
            card(column(vec![caption("Today's target"), today]), CardStyle::Outlined),
        ]),
        subtitle("Weekly goals"),
        card(goals, CardStyle::Outlined),
        subtitle("Pick a date"),
        toggle("serbian_calendar", "Serbian calendar (Monday first)", model.serbian_calendar),
        card(month, CardStyle::Outlined),
        subtitle("Upcoming"),
        column(rows),
        // Status is never colour alone: each badge carries an icon (with_icon).
        subtitle("Status"),
        row(vec![with_icon(badge("Confirmed", Tone::Success), Icon::Check), with_icon(badge("Pending", Tone::Warning), Icon::Clock)]),
        row(vec![with_icon(badge("Finished", Tone::Info), Icon::DoneAll), with_icon(badge("No-show", Tone::Danger), Icon::Close)]),
        // Free slots as tiles, exactly three per row (with_columns), and a free gap in the day as a
        // dashed card ("empty, you can fill this") that starts a booking.
        subtitle("Free times"),
        with_columns(
            grid(["09:00", "09:30", "10:00", "10:30", "11:00", "11:30"].into_iter().map(|t| card(text(t), CardStyle::Outlined)).collect()),
            3,
        ),
        card_button(text("Free 12:45 – 13:30 · 45 min · + Book"), CardStyle::Dashed, Msg::Book),
        // A client without a photo: initials in a 40 circle (with_initials / with_avatar_size).
        card(row(vec![with_avatar_size(with_initials(avatar(""), "MJ"), 40), text("Milan Jovanović")]), CardStyle::Outlined),
        // Main action: wide + icon. Secondary: tonal. Destructive: danger tone (outlined + filled).
        button_with("Book now", ButtonStyle::Filled, Msg::Book, ButtonOpts::default().icon(Icon::Calendar).wide()),
        row(vec![
            button("Reschedule", ButtonStyle::Tonal, Msg::AskReschedule),
            button_with("No-show", ButtonStyle::Outlined, Msg::CancelBooking(0), ButtonOpts::default().tone(Tone::Danger)),
        ]),
        button_with("Cancel next booking", ButtonStyle::Filled, Msg::AskCancelNext, ButtonOpts::default().tone(Tone::Danger).icon(Icon::Close).wide()),
    ])
}

/// Profile completeness 0.0–1.0 — grows as the visitor exercises the app's capabilities.
/// Drives the determinate `Progress` bar on the Profile screen.
fn completeness(model: &Model) -> f32 {
    let mut v = 0.25_f32;
    if !model.client.is_empty() {
        v += 0.25;
    }
    if !model.location.is_empty() {
        v += 0.25;
    }
    if !model.device.is_empty() {
        v += 0.25;
    }
    v.min(1.0)
}

/// Bluetooth scan controls — adds an "Open Settings" affordance when the permission was denied
/// (iOS won't re-prompt once denied; the user must re-enable it in Settings).
fn bt_section(model: &Model) -> Widget {
    let mut items = vec![
        button("Scan Bluetooth devices", ButtonStyle::Outlined, Msg::ScanBt),
        caption(if model.bt_status.is_empty() { "Find nearby BLE devices (real device only).".to_string() } else { model.bt_status.clone() }),
    ];
    if model.bt_denied {
        items.push(button("Open Settings", ButtonStyle::Text, Msg::OpenAppSettings));
    }
    column(items)
}

/// A `RegionChart` showcase — a variable-width "coverage-gap" chart (the Swiss insurance /
/// pension style): colored value bands across an irregular timeline, a solid target line + a
/// dashed ceiling, a right-side bracket, and a legend. Illustrative data.
/// Locale-aware formatting showcase: one amount + today's date rendered across locales using
/// `mobiler_core::format` (pure Rust, synchronous — runs in the core, not via a platform formatter).
/// The "Live" streaming card — a button that subscribes to / unsubscribes from the
/// built-in `ticker` stream (`cx.subscribe`/`unsubscribe`), and a status line that
/// updates every second as ticks stream in. Proves the streaming primitive: a native
/// source pushing N events over time into `update`.
fn live_card(model: &Model) -> Widget {
    let (on, count, last) = (model.live_on, model.live_count, model.live_last.as_str());
    let status = if on {
        caption(format!("● live — {count} tick(s) received (last: {last})"))
    } else if count > 0 {
        caption(format!("Stopped after {count} tick(s)."))
    } else {
        caption("Tap Start to stream live updates pushed from a native source.")
    };
    // Second row: a real WebSocket over the same primitive (the `websocket` plugin).
    let ws_status = if model.ws_on {
        caption(format!("● connected — last frame: {}", model.ws_last))
    } else if !model.ws_last.is_empty() {
        caption(format!("WS: {}", model.ws_last))
    } else {
        caption("Or stream from a real echo WebSocket (the `websocket` plugin).")
    };
    card(
        column(vec![
            emphasis("Live"),
            caption("A push stream from the device (cx.subscribe → the built-in `ticker`)."),
            status,
            button(if on { "Stop" } else { "Start" }, ButtonStyle::Filled, Msg::ToggleLive),
            divider(),
            ws_status,
            button(if model.ws_on { "Disconnect" } else { "Echo WS" }, ButtonStyle::Outlined, Msg::ToggleWs),
        ]),
        CardStyle::Outlined,
    )
}

/// The "Push" card — remote push (`push` plugin): Register fetches the device token (APNs/FCM) and
/// subscribes to inbound notifications; the status line shows the token + the last payload. Real
/// delivery needs `mobiler plugin add push` + your Firebase/APNs config — without it, register
/// degrades to "unavailable" (the call returns ok:false from the default plugin dispatch).
fn push_card(model: &Model) -> Widget {
    let token_line = if model.push_token.is_empty() {
        caption("Tap Register to get this device's push token (POST it to your backend).")
    } else {
        caption(format!("Token: {}", model.push_token))
    };
    let event_line = if model.push_last.is_empty() {
        caption("Inbound notifications appear here (foreground-received or tapped).")
    } else {
        caption(format!("Last push: {}", model.push_last))
    };
    card(
        column(vec![
            emphasis("Push"),
            caption("Remote push (cx.plugin \"register\" + cx.subscribe \"events\" — APNs / FCM)."),
            token_line,
            event_line,
            button("Register for push", ButtonStyle::Filled, Msg::EnablePush),
        ]),
        CardStyle::Outlined,
    )
}

/// The "Reminders" card — local scheduled notifications (`notifications` plugin): ask permission,
/// read its status, schedule a reminder 2 minutes out (Snooze 1 min + Open actions, a payload),
/// list or cancel the pending ones, and the last 10 `events` (opened / snoozed / dismissed).
/// Degrades to the shell's error text on web or before `mobiler plugin add notifications`.
fn reminders_card(model: &Model) -> Widget {
    let mut items = vec![
        emphasis("Reminders"),
        caption("Local notifications that fire while the app is closed (notifications plugin)."),
        caption(if model.reminders_status.is_empty() { "Ask permission, then schedule one.".to_string() } else { model.reminders_status.clone() }),
        row(vec![
            button("Request permission", ButtonStyle::Outlined, Msg::ReminderRequestPermission),
            button("Status", ButtonStyle::Text, Msg::ReminderStatus),
        ]),
        button("Remind me in 2 min", ButtonStyle::Filled, Msg::ReminderIn2Min),
        row(vec![
            button("List pending", ButtonStyle::Outlined, Msg::ReminderListPending),
            button("Cancel all", ButtonStyle::Text, Msg::ReminderCancelAll),
        ]),
        caption("Device checks"),
        row(vec![
            button("Payload", ButtonStyle::Outlined, Msg::ReminderCheckPayload),
            button("Overlap hour", ButtonStyle::Outlined, Msg::ReminderCheckOverlap),
        ]),
        row(vec![
            button("Exact in 2 min", ButtonStyle::Outlined, Msg::ReminderExactIn2Min),
            button("Exact status", ButtonStyle::Text, Msg::ReminderExactStatus),
            button("Exact settings", ButtonStyle::Text, Msg::ReminderExactSettings),
        ]),
        row(vec![
            button("Fill to 64", ButtonStyle::Outlined, Msg::ReminderCheckFill),
            button("Re-plan 40", ButtonStyle::Outlined, Msg::ReminderCheckReplan),
            button("Clear", ButtonStyle::Text, Msg::ReminderCheckClear),
        ]),
    ];
    if !model.reminders_pending.is_empty() {
        items.push(caption(format!("Pending: {}", model.reminders_pending)));
    }
    items.push(caption(if model.reminders_log.is_empty() { "Events appear here.".to_string() } else { "Events (newest first):".to_string() }));
    items.extend(model.reminders_log.iter().map(|l| caption(l.clone())));
    card(column(items), CardStyle::Outlined)
}

/// When the demo reminder fires: a local wall-clock `at`, or `after_seconds` when there is no clock.
enum When {
    At(String),
    AfterSeconds(u32),
}

/// The `schedule` input for the demo reminder. serde_json does the escaping; never build it by hand.
fn reminder_input(id: u32, when: &When, precision: Option<&str>) -> String {
    let mut input = serde_json::json!({
        "id": id,
        "title": "Fade House",
        "body": "Your reminder from the barbershop demo",
        "payload": "barbershop-demo",
        "actions": [
            {"id": "snooze", "label": "Snooze 1 min", "kind": "snooze", "snooze_minutes": 1},
            {"id": "open", "label": "Open", "kind": "open"}
        ]
    });
    match when {
        When::At(at) => input["at"] = at.as_str().into(),
        When::AfterSeconds(s) => input["after_seconds"] = (*s).into(),
    }
    if let Some(p) = precision {
        input["precision"] = p.into();
    }
    input.to_string()
}

/// Schedules the demo reminder 2 minutes after the shell's clock (`resp` is the `now` reply); a shell without
/// the clock falls back to `after_seconds` and a per-launch counter id. `precision` (ADR-0075) is passed through,
/// and the ack's label says which button it came from.
fn schedule_demo_reminder(model: &mut Model, resp: &PluginResponse, precision: Option<&str>, cx: &mut Cx<Msg>) {
    let now = resp.as_text().unwrap_or_default().to_string();
    let (id, when) = match (resp.ok, wall_plus_seconds(&now, 120), reminder_id(&now)) {
        (true, Some(at), Some(id)) => (id, When::At(at)),
        _ => {
            model.reminders_seq += 1;
            (model.reminders_seq, When::AfterSeconds(120))
        }
    };
    let kind = if precision.is_some() { "exact" } else { "schedule" };
    let label = match &when {
        When::At(at) => format!("{kind} #{id} at {at}"),
        When::AfterSeconds(s) => format!("{kind} #{id} in {s} s"),
    };
    cx.plugin("notifications", "schedule", reminder_input(id, &when, precision), move |r| Msg::ReminderAck(label, r));
}

/// A reminder id from the local time `YYYY-MM-DD HH:MM:SS` as the number DDHHMMSS (at most 31235959,
/// inside the plugin's 1..=2147483647). Each tap gets its own id, so repeated taps add reminders
/// instead of replacing one, and unlike a model counter it does not restart at 1 after a relaunch.
fn reminder_id(now: &str) -> Option<u32> {
    let digits: String = now.get(8..19)?.chars().filter(char::is_ascii_digit).collect();
    if digits.len() != 8 {
        return None;
    }
    digits.parse().ok().filter(|&id| id > 0)
}

/// Local wall time `YYYY-MM-DD HH:MM:SS` plus `secs` seconds, carried across minutes, hours, days,
/// months and years (leap years included). Wall-clock arithmetic: a DST change in between is the
/// plugin's to resolve (a gap fires right after it).
fn wall_plus_seconds(now: &str, secs: u32) -> Option<String> {
    let num = |r: std::ops::Range<usize>| now.get(r)?.parse::<u32>().ok();
    let (mut y, mut mo, mut d) = (num(0..4)?, num(5..7)?, num(8..10)?);
    let (h, mi, s) = (num(11..13)?, num(14..16)?, num(17..19)?);
    if now.len() != 19 || !(1..=12).contains(&mo) || d == 0 || h > 23 || mi > 59 || s > 59 {
        return None;
    }
    let days_in = |y: u32, mo: u32| match mo {
        2 if (y.is_multiple_of(4) && !y.is_multiple_of(100)) || y.is_multiple_of(400) => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    };
    let total = h * 3600 + mi * 60 + s + secs;
    let (mut carry, rest) = (total / 86_400, total % 86_400);
    while carry > 0 {
        carry -= 1;
        d += 1;
        if d > days_in(y, mo) {
            d = 1;
            mo += 1;
            if mo > 12 {
                mo = 1;
                y += 1;
            }
        }
    }
    Some(format!("{y:04}-{mo:02}-{d:02} {:02}:{:02}:{:02}", rest / 3600, rest % 3600 / 60, rest % 60))
}

/// The payload round-trip check: an id of its own, and a payload with quotes, a real newline, a
/// backslash-slash and an emoji, i.e. everything a JSON or plist hop could mangle.
const PAYLOAD_CHECK_ID: u32 = 5001;
const PAYLOAD_CHECK: &str = "he said \"hi\"\nline2 🙂 \\/ end";
const FILL_BASE: u32 = 2000;
const REPLAN_BASE: u32 = 3000;
const OVERLAP_ID: u32 = 4001;
/// Fall-back night 2027-10-31 in Europe/Belgrade: 02:30 happens twice (CEST, then CET).
const OVERLAP_AT: &str = "2027-10-31 02:30";

/// The `schedule` input of the payload check: 20 s out, a title with a quote and an emoji, a body
/// with a newline, and [`PAYLOAD_CHECK`] as the payload.
fn payload_check_input() -> String {
    serde_json::json!({
        "id": PAYLOAD_CHECK_ID,
        "title": "Quote \" test 🙂",
        "body": "line1\nline2",
        "after_seconds": 20,
        "payload": PAYLOAD_CHECK
    })
    .to_string()
}

/// The `schedule` input for reminder `base + i`, due a day and `i` seconds out: far enough never to
/// fire during a check, distinct enough to sort.
fn far_future_input(base: u32, i: u32) -> String {
    serde_json::json!({
        "id": base + i, "title": "Device check", "body": format!("#{}", base + i), "after_seconds": 86_400 + i
    })
    .to_string()
}

/// Schedule reminder `base + i` for check run `gen`; the reply comes back as `ReminderCheckStep(gen, base + i, _)`.
fn schedule_far(cx: &mut Cx<Msg>, gen: u32, base: u32, i: u32) {
    cx.plugin("notifications", "schedule", far_future_input(base, i), move |r| Msg::ReminderCheckStep(gen, base + i, r));
}

/// The leading `cancelAll` of a check run (reply `ReminderCheckStep(gen, 0, _)`).
fn cancel_all_step(cx: &mut Cx<Msg>, gen: u32) {
    cx.plugin("notifications", "cancelAll", "", move |r| Msg::ReminderCheckStep(gen, 0, r));
}

/// The tally of one running device check: how many `schedule` replies are still due, how many
/// succeeded or failed, and the one reply (`extra`) the check wants to see by itself.
#[derive(Default, Clone)]
struct Check {
    /// The run this tally belongs to (0 = none).
    gen: u32,
    name: &'static str,
    /// Replies still to come (the `cancelAll` counts as none).
    left: u32,
    ok: u32,
    failed: u32,
    /// The id whose reply is shown on its own (the 65th reminder), and that reply.
    extra_id: Option<u32>,
    extra: String,
    /// The first failure of the leading `cancelAll`, if any.
    cancel_error: String,
    /// How many reminders were pending before the check's `cancelAll` (`"?"` if unreadable).
    before: Option<String>,
}

impl Model {
    /// Begin a device check: a new run number and a fresh tally. Returns the run number.
    fn start_check(&mut self, name: &'static str, expected: u32, extra_id: Option<u32>) -> u32 {
        self.reminders_gen += 1;
        self.reminders_check = Check::new(self.reminders_gen, name, expected, extra_id);
        self.reminders_gen
    }
}

impl Check {
    fn new(gen: u32, name: &'static str, expected: u32, extra_id: Option<u32>) -> Self {
        Self { gen, name, left: expected, extra_id, ..Self::default() }
    }

    /// Record one reply; `true` when it was the last one due (time to `listPending`).
    fn record(&mut self, id: u32, ok: bool, text: &str) -> bool {
        if id == 0 {
            // The `cancelAll` reply may come before or after the last schedule reply.
            if !ok {
                self.cancel_error = format!("cancelAll failed: {text}");
            }
            return false;
        }
        if self.left == 0 {
            return false; // a stray reply of a finished or cleared check
        }
        if Some(id) == self.extra_id {
            self.extra = if ok { "ok".to_string() } else { text.to_string() };
        } else if ok {
            self.ok += 1;
        } else {
            self.failed += 1;
            if self.extra.is_empty() {
                self.extra = text.to_string();
            }
        }
        self.left -= 1;
        self.left == 0
    }

    fn summary(&self) -> String {
        let mut s = match &self.before {
            Some(n) => format!("before {n} \u{2192} {} ok, {} failed", self.ok, self.failed),
            None => format!("{} ok, {} failed", self.ok, self.failed),
        };
        if let Some(id) = self.extra_id {
            s.push_str(&format!("; #{id}: {}", self.extra));
        } else if self.failed > 0 {
            s.push_str(&format!(" ({})", self.extra));
        }
        if !self.cancel_error.is_empty() {
            s.push_str(&format!("; {}", self.cancel_error));
        }
        s
    }
}

/// One `events` emission as a log line: `12:01:30 snoozed #27120030 · barbershop-demo`.
fn reminder_event_line(json: &str) -> String {
    let Ok(ev) = serde_json::from_str::<serde_json::Value>(json) else { return json.to_string() };
    let field = |k: &str| ev.get(k).and_then(|v| v.as_str()).unwrap_or_default().to_string();
    let at = field("at");
    let mut line = format!("{} {} #{}", at.get(11..).unwrap_or(&at), field("type"), ev.get("id").map(|v| v.to_string()).unwrap_or_default());
    if field("type") == "opened" && ev.get("id").and_then(|v| v.as_u64()) == Some(u64::from(PAYLOAD_CHECK_ID)) {
        line.push_str(&payload_check_line(ev.get("payload").and_then(|v| v.as_str())));
        return line;
    }
    for k in ["action_id", "payload"] {
        let v = field(k);
        if !v.is_empty() {
            line.push_str(&format!(" · {v}"));
        }
    }
    line
}

/// The payload of a payload-check event, escaped (`{:?}`) so a lost newline or backslash shows,
/// and whether it equals what was sent.
fn payload_check_line(received: Option<&str>) -> String {
    let verdict = if received == Some(PAYLOAD_CHECK) { "payload OK" } else { "payload MISMATCH" };
    format!(" · {verdict} {:?}", received.unwrap_or("<none>"))
}

/// The "Analytics" card — product analytics + crash reporting (`analytics` plugin): logs a sample
/// event / sets a user property, and a Test crash button (verifies Crashlytics). Degrades to
/// "unavailable" without `mobiler plugin add analytics` + a Firebase config (the call returns ok:false).
fn analytics_card(model: &Model) -> Widget {
    let status = if model.analytics_status.is_empty() {
        caption("Log events + auto-capture crashes (Firebase Analytics + Crashlytics).")
    } else {
        caption(model.analytics_status.clone())
    };
    card(
        column(vec![
            emphasis("Analytics"),
            status,
            row(vec![
                button("Send test event", ButtonStyle::Filled, Msg::SendTestEvent),
                button("Test crash", ButtonStyle::Text, Msg::TestCrash),
            ]),
        ]),
        CardStyle::Outlined,
    )
}

/// The "Store" card — in-app purchase (`iap` plugin): Buy buttons launch the native purchase sheet,
/// and the transactions stream surfaces the result. iOS is testable on the simulator via
/// `demos/barbershop/iOS/Products.storekit`; Android needs a Play Console test track. Degrades
/// gracefully (purchase returns ok:false from the default plugin dispatch) until `mobiler plugin add iap`.
fn store_card(model: &Model) -> Widget {
    let status = if model.store_last.is_empty() {
        caption("Tap a product to buy. iOS: tested on-sim via a local .storekit file (no real money).")
    } else {
        caption(format!("Last transaction: {}", model.store_last))
    };
    card(
        column(vec![
            emphasis("Store"),
            caption("In-app purchase (cx.plugin \"purchase\" + the transactions stream — StoreKit 2 / Play Billing)."),
            status,
            row(vec![
                button("Tip $1", ButtonStyle::Outlined, Msg::BuyProduct("com.fadehouse.tip".to_string())),
                button("Pro", ButtonStyle::Filled, Msg::BuyProduct("com.fadehouse.pro".to_string())),
            ]),
            row(vec![
                button("Premium (sub)", ButtonStyle::Outlined, Msg::BuyProduct("com.fadehouse.premium".to_string())),
                button("Restore", ButtonStyle::Text, Msg::RestorePurchases),
            ]),
        ]),
        CardStyle::Outlined,
    )
}

/// The "Deep links & lifecycle" card — the built-in `system` stream (`cx.subscribe`). Shows the last
/// deep link that opened the app (a launch link is buffered + delivered on subscribe) and the live
/// foreground/background state. Test: `xcrun simctl openurl booted dev.mobiler.barbershop://promo?id=42`
/// (iOS) or `adb shell am start -a android.intent.action.VIEW -d "dev.mobiler.barbershop://promo?id=42"`.
fn system_card(model: &Model) -> Widget {
    let link = if model.last_deeplink.is_empty() {
        caption("No deep link yet — open dev.mobiler.barbershop://promo?id=42".to_string())
    } else {
        caption(format!("Last deep link: {}", model.last_deeplink))
    };
    card(
        column(vec![
            emphasis("Deep links & lifecycle"),
            caption("The built-in `system` stream (cx.subscribe) — inbound deep-link URLs + app foreground/background, native → core."),
            link,
            caption(format!("App state: {} • foregrounded {}×", model.app_state, model.fg_count)),
        ]),
        CardStyle::Outlined,
    )
}

/// The "Files" card — the `files` plugin (`cx.plugin`). Write a note to the app sandbox, read it
/// back, list the dir, download a sample to disk, and export to the system Files/Downloads picker.
fn files_card(model: &Model) -> Widget {
    card(
        column(vec![
            emphasis("Files"),
            caption("App-sandbox file I/O + download + export (the `files` plugin — read / write / list / download / export)."),
            row(vec![
                button("Write", ButtonStyle::Filled, Msg::FilesWrite),
                button("Read", ButtonStyle::Outlined, Msg::FilesRead),
                button("List", ButtonStyle::Text, Msg::FilesList),
            ]),
            row(vec![
                button("Download", ButtonStyle::Outlined, Msg::FilesDownload),
                button("Export", ButtonStyle::Text, Msg::FilesExport),
            ]),
            caption(if model.files_status.is_empty() { "Tap Write, then Read.".to_string() } else { model.files_status.clone() }),
        ]),
        CardStyle::Outlined,
    )
}

/// The "Intro video" card — the controllable `Widget::Video`: app-driven Play/Pause/Restart, the
/// shell-reported position (~1/sec via `input`), and the `on_ended` event. A public MP4 so it plays
/// on all three shells (an HLS `.m3u8` would play on iOS/Android + Safari only in v1).
fn video_card(model: &Model) -> Widget {
    let state_label = match model.video_state {
        1 => "buffering",
        3 => "playing",
        4 => "ended",
        2 => "paused",
        _ => "idle",
    };
    let status = caption(format!(
        "{} • {}s / {}s",
        state_label,
        model.video_pos_ms / 1000,
        model.video_duration_ms.max(0) / 1000
    ));
    // Build the player, then layer on the v2 cosmetics (poster, resume offset, rate, mute, captions,
    // PiP) — each modifier is a no-op-safe match-and-rebind on Widget::Video.
    let mut player = video_player(
        "intro",
        // Public H.264 MP4 with range support (plays in AVPlayer / ExoPlayer / <video>).
        // NB: the old Google `gtv-videos-bucket` sample URLs now return HTTP 403.
        "https://media.w3.org/2010/05/sintel/trailer.mp4",
        model.video_playing,
        model.video_seek_ms,
        Msg::VideoEnded,
    );
    player = with_poster(player, "https://picsum.photos/seed/fadehouse/640/360");
    player = with_start_at(player, 8000); // resume 0:08 in on first load
    player = with_rate(player, model.video_rate);
    if model.video_muted {
        player = with_muted(player);
    }
    if model.video_pip {
        player = with_pip(player);
    }
    if model.video_captions {
        // A self-contained WebVTT via a data: URL (same-origin → renders on web with no CORS).
        player = with_captions(
            player,
            vec![Caption {
                url: "data:text/vtt,WEBVTT%0A%0A00:00:00.000 --> 00:00:30.000%0AFade House — intro".to_string(),
                label: "English".to_string(),
                language: "en".to_string(),
                default_on: true,
            }],
        );
    }
    card(
        column(vec![
            emphasis("Intro video"),
            caption("A controllable native player (Widget::Video — AVPlayer / Media3 ExoPlayer / <video>). CC shows a caption overlay; with PiP on, play then background the app to pop out a floating window."),
            player,
            status,
            row(vec![
                button("Play", ButtonStyle::Filled, Msg::VideoPlay),
                button("Pause", ButtonStyle::Outlined, Msg::VideoPause),
                button("Restart", ButtonStyle::Text, Msg::VideoRestart),
            ]),
            row(vec![
                button(format!("{:.1}×", model.video_rate), ButtonStyle::Text, Msg::VideoCycleRate),
                button(if model.video_muted { "Unmute" } else { "Mute" }, ButtonStyle::Text, Msg::VideoToggleMute),
                button(if model.video_captions { "CC ✓" } else { "CC" }, ButtonStyle::Text, Msg::VideoToggleCaptions),
                button(if model.video_pip { "PiP ✓" } else { "PiP" }, ButtonStyle::Text, Msg::VideoTogglePip),
            ]),
        ]),
        CardStyle::Outlined,
    )
}

/// The "Playlist" card — a `video_playlist` over two clips that auto-advances gaplessly. The shell
/// reports the current track via `input("playlist.index", …)`; the buttons force-jump via `seek_index`.
fn playlist_card(model: &Model) -> Widget {
    let player = with_seek_index(
        video_playlist(
            "playlist",
            vec![
                "https://media.w3.org/2010/05/video/movie_300.mp4".to_string(),
                "https://media.w3.org/2010/05/sintel/trailer.mp4".to_string(),
            ],
            0,
            model.playlist_playing,
            Msg::PlaylistEnded,
        ),
        model.playlist_seek_index,
    );
    card(
        column(vec![
            emphasis("Playlist"),
            caption(format!("Two clips, auto-advancing • now playing clip {}", model.playlist_index + 1)),
            player,
            row(vec![
                button("Play", ButtonStyle::Filled, Msg::PlaylistPlay),
                button("Pause", ButtonStyle::Outlined, Msg::PlaylistPause),
                button("Clip 1", ButtonStyle::Text, Msg::PlaylistJump(0)),
                button("Clip 2", ButtonStyle::Text, Msg::PlaylistJump(1)),
            ]),
        ]),
        CardStyle::Outlined,
    )
}

/// The "Web" card — the general `Widget::WebView` (WKWebView / Android WebView / `<iframe>`). Here
/// it embeds a public page; the same widget hosts a player embed (e.g. a Bunny.net embed URL) on all
/// platforms. NOT the default video player — that's the Intro video card above (`Widget::Video`).
fn web_card() -> Widget {
    // The WebView hosts a Bunny.net Stream player embed (Bunny's own public demo from their Player.js
    // blog). In a real app build the embed URL with `mobiler_core::bunny::embed_url(library_id,
    // video_id)`, or `embed_url_signed(..)` from your BACKEND (never ship the token key). Bunny's
    // player embeds cleanly in a bare WebView (unlike YouTube, which needs an http origin) and brings
    // its own captions/quality/thumbnails on every platform.
    card(
        column(vec![
            emphasis("Embedded web"),
            caption("A native web view (Widget::WebView) — WKWebView / Android WebView / <iframe>. Here: a Bunny.net Stream player embed (the hosted-player use case)."),
            web_view("https://iframe.mediadelivery.net/embed/197133/dc48a09e-d9bb-420a-83d7-72dc2304c034?autoplay=false"),
        ]),
        CardStyle::Outlined,
    )
}

/// The Feed tab body — a `LazyList` of synthetic bookings that fills the rest of the screen:
/// pull-to-refresh at the top, load-more when you scroll near the end (stops at 60).
fn feed_screen(model: &Model) -> Widget {
    let items: Vec<Widget> = model
        .feed
        .iter()
        .map(|row| card(text(row.clone()), CardStyle::Filled))
        .collect();
    let list = with_end_label(
        with_refresh(
            lazy_list(items, false, model.feed.len() < 60, Msg::FeedLoadMore),
            model.feed_refreshing,
            Msg::FeedRefresh,
        ),
        "You're all caught up",
    );
    column(vec![caption("Pull to refresh · scroll for more"), with_fill(list)])
}

/// The "Bundled images" card — files under `assets/bundled/` (`[assets]` in mobiler.toml) ship inside every
/// shell and load by `asset:<path>`, offline. A missing file renders as a failed load: the image
/// placeholder, or an avatar's initials.
fn bundled_images_card() -> Widget {
    card(
        column(vec![
            emphasis("Bundled images"),
            caption("Shipped in the app from assets/bundled/ ([assets] in mobiler.toml), loaded by asset:<path>. Middle: a file named \"odd #1%.png\". Right: a missing file."),
            with_columns(
                grid(vec![
                    image("asset:demo/hello.png", ImageShape::Rounded, ImageRatio::Square),
                    image("asset:demo/odd #1%.png", ImageShape::Rounded, ImageRatio::Square),
                    image("asset:demo/missing.png", ImageShape::Rounded, ImageRatio::Square),
                ]),
                3,
            ),
            row(vec![
                with_avatar_size(avatar("asset:demo/photo 1.jpg"), 56),
                with_avatar_size(with_initials(avatar("asset:demo/missing.png"), "NA"), 56),
                caption("A bundled photo; a missing one falls back to initials."),
            ]),
        ]),
        CardStyle::Outlined,
    )
}

fn format_card(device_locale: &str) -> Widget {
    let amount = 1234.5;
    let row_for = |label: &str, value: String| {
        row(vec![
            caption(label.to_string()),
            spacer(Spacing::Sm),
            text(value),
        ])
    };
    // The device's preferred locale (detected at startup) mapped to a formatting Locale.
    let detected = if device_locale.is_empty() {
        caption("Detecting your device locale…")
    } else {
        match Locale::from_tag(device_locale) {
            Some(loc) => row_for(
                "Your device",
                format!("{device_locale} → {}", format::format_currency(amount, Currency::Chf, loc)),
            ),
            None => caption(format!("Your device: {device_locale} (unsupported — using default)")),
        }
    };
    card(
        column(vec![
            emphasis("Locale formatting"),
            caption("The same CHF 1234.5 / date, formatted per locale:"),
            row_for("de-CH", format::format_currency(amount, Currency::Chf, Locale::DeCh)),
            row_for("de-DE", format::format_currency(amount, Currency::Eur, Locale::DeDe)),
            row_for("fr-FR", format::format_currency(amount, Currency::Eur, Locale::FrFr)),
            row_for("en-US", format::format_currency(amount, Currency::Usd, Locale::EnUs)),
            row_for("sr-Latn", format::format_currency(amount, Currency::Rsd, Locale::SrLatn)),
            row_for("sr-Cyrl", format::format_currency(amount, Currency::Rsd, Locale::SrCyrl)),
            divider(),
            row_for("de-CH", format::format_date_long(2026, 6, 4, Locale::DeCh)),
            row_for("sr-Cyrl", format::format_date_long(2026, 6, 4, Locale::SrCyrl)),
            divider(),
            detected,
        ]),
        CardStyle::Outlined,
    )
}

fn coverage_chart() -> Widget {
    // Brand-ish palette for the bands.
    let teal = Rgb::new(0x8E, 0xC6, 0xBA);
    let teal_l = Rgb::new(0xCF, 0xE8, 0xE1);
    let teal_l2 = Rgb::new(0xB4, 0xDB, 0xD1);
    let blue = Rgb::new(0x9E, 0xC5, 0xF0);
    let green = Rgb::new(0x5E, 0x8C, 0x52);
    let gap = Rgb::new(0x5A, 0x7D, 0x9A);
    // x timeline (illustrative positions): 0 → 3 Mt. → 21 Mt. → Children 18/25 → 65 J.
    let (t3, t21, tc, t65) = (12.0, 25.0, 62.0, 100.0);
    let regions = vec![
        ChartRegion::new(0.0, t3, 0.0, 80_000.0, "80% CHF 80'000").vertical().with_color(Rgb::new(0xFF, 0xFF, 0xFF)),
        ChartRegion::new(t3, t21, 0.0, 80_000.0, "80% CHF 80'000").vertical().with_color(teal),
        ChartRegion::new(t21, t65, 0.0, 13_058.0, "CHF 13'058").with_color(teal_l),
        ChartRegion::new(t21, t65, 13_058.0, 34_906.0, "CHF 21'848").with_color(teal_l2),
        ChartRegion::new(t21, tc, 34_906.0, 47_002.0, "2 × 6'048 = 12'096").with_color(blue),
        ChartRegion::new(t21, tc, 47_002.0, 55_742.0, "2 × 4'369 = 8'739").with_color(green),
        ChartRegion::new(t21, tc, 55_742.0, 80_000.0, "CHF 24'258").with_color(gap),
        ChartRegion::new(tc, t65, 34_906.0, 80_000.0, "CHF 45'093").with_color(gap),
    ];
    region_chart(
        regions,
        vec![ChartTick::new(t3, "3 Mt."), ChartTick::new(t21, "21 Mt."), ChartTick::new(tc, "Children 18/25"), ChartTick::new(t65, "65 J.")],
        100.0,
        90_000.0,
        vec![ChartRefLine::target(80_000.0, "CHF 80'000"), ChartRefLine::max(90_000.0, "CHF 90'000")],
        vec![
            ChartLegendItem::new("Daily sickness", teal),
            ChartLegendItem::new("IV pension", teal_l),
            ChartLegendItem::new("PK IV pension", teal_l2),
            ChartLegendItem::new("Children", blue),
            ChartLegendItem::new("PK children", green),
            ChartLegendItem::new("Gap", gap),
        ],
    )
}

/// "Android 13 · samsung SM-A325F" / "iOS 17.5 · Apple iPhone15,2"; the web knows none of it.
fn device_line(d: &mobiler_core::DeviceInfo) -> String {
    let os = if d.os_api_level > 0 { format!("Android {}", d.os_version) } else if d.manufacturer == "Apple" { format!("iOS {}", d.os_version) } else { d.os_version.clone() };
    [os, format!("{} {}", d.manufacturer, d.model).trim().to_string()].into_iter().filter(|s| !s.is_empty()).collect::<Vec<_>>().join(" · ")
}

fn profile_screen(model: &Model) -> Widget {
    let pct = (completeness(model) * 100.0).round() as u32;
    column(vec![
        subtitle("Marcus Reed"),
        caption("marcus@example.com"),
        // Determinate Progress bar — "profile completeness" grows as capabilities are tried.
        caption(format!("Profile {pct}% complete")),
        progress(Some(completeness(model))),
        // Theme-level switch: Density::Large enlarges every control on every screen.
        toggle("large_controls", "Large controls", model.large_controls),
        // iOS-only switch (ADR-0059): Android and the web keep the standard bar.
        toggle("glass_tabs", "Glass tabs (iOS)", model.glass_tabs),
        // Transition device check (ADR-0076): bars move with their screen, no two screens at once.
        caption("Transitions"),
        row(vec![
            button("Push without tabs", ButtonStyle::Tonal, Msg::OpenNavCheck),
            button("Push inside tab", ButtonStyle::Tonal, Msg::OpenNavCheckInTab),
        ]),
        caption(format!("Device: {}", if model.device_info.is_empty() { "unknown" } else { &model.device_info })),
        divider(),
        row(vec![icon_button(Icon::Person, Msg::SelectTab(Tab::Profile)), text("Account")]),
        row(vec![icon_button(Icon::Bell, Msg::Notifications), text("Notifications")]),
        row(vec![icon_button(Icon::Heart, Msg::SelectTab(Tab::Profile)), text("Favorites")]),
        row(vec![icon_button(Icon::Settings, Msg::SelectTab(Tab::Profile)), text("Settings")]),
        spacer(Spacing::Md),
        // Device capability demos (free bundled plugins: sensors + audio).
        card(
            column(vec![
                emphasis("Device & capabilities"),
                row(vec![
                    button("Read accelerometer", ButtonStyle::Outlined, Msg::ReadMotion),
                ]),
                row(vec![
                    button("Record 3s", ButtonStyle::Outlined, Msg::RecordAudio),
                    button("Play", ButtonStyle::Text, Msg::PlayAudio),
                ]),
                caption(if model.device.is_empty() { "Tap a capability to try it on device.".to_string() } else { model.device.clone() }),
            ]),
            CardStyle::Outlined,
        ),
        // Get in touch + voice + share (free bundled plugins: composer / tts / review / video / sharefile).
        card(
            column(vec![
                emphasis("Get in touch"),
                row(vec![
                    button("Email the shop", ButtonStyle::Outlined, Msg::EmailShop),
                    button("Call", ButtonStyle::Text, Msg::CallShop),
                ]),
                row(vec![
                    button("Read my booking aloud", ButtonStyle::Outlined, Msg::SpeakBooking),
                ]),
                row(vec![
                    button("Record a clip", ButtonStyle::Outlined, Msg::RecordVideo),
                    button("Share clip", ButtonStyle::Text, Msg::ShareClip),
                ]),
                row(vec![
                    button("Share poster", ButtonStyle::Outlined, Msg::SharePoster),
                    button("Save poster", ButtonStyle::Text, Msg::SavePoster),
                ]),
                button("Rate Fade House", ButtonStyle::Text, Msg::RequestReview),
            ]),
            CardStyle::Outlined,
        ),
        // Notes & devices — on-device SQLite (sqlite), dictation (speech), BLE scan (bluetooth).
        card(
            column(vec![
                emphasis("Notes & devices"),
                text_field("note", "Type or dictate a note…", model.note.as_str()),
                row(vec![
                    button("Save", ButtonStyle::Outlined, Msg::SaveNote),
                    button("Load", ButtonStyle::Text, Msg::LoadNote),
                    button("Dictate", ButtonStyle::Text, Msg::DictateNote),
                ]),
                caption(if model.saved_note.is_empty() { "Saved note appears here.".to_string() } else { format!("Saved: {}", model.saved_note) }),
                divider(),
                bt_section(model),
            ]),
            CardStyle::Outlined,
        ),
        // Form-field showcase — kinds (email/phone/secure/multiline) + inline validation.
        card(
            column(vec![
                emphasis("Sign in"),
                caption("Form fields: email, phone, password, and a multi-line note — each with the right keyboard, masking, and inline validation."),
                {
                    let f = email_field("email", "you@example.com", model.email.as_str());
                    if !model.email.is_empty() && !model.email.contains('@') {
                        with_error(f, "Enter a valid email address")
                    } else { f }
                },
                phone_field("phone", "+41 79 123 45 67", model.phone.as_str()),
                {
                    let f = secure_field("password", "Password", model.password.as_str());
                    if !model.password.is_empty() && model.password.len() < 8 {
                        with_error(f, "At least 8 characters")
                    } else { f }
                },
                multiline_field("bio", "Anything your stylist should know…", model.bio.as_str()),
                divider(),
                // OAuth login via the system auth browser (`oauth` plugin).
                button("Sign in with OAuth", ButtonStyle::Filled, Msg::OAuthLogin),
                caption(if model.oauth_status.is_empty() {
                    "Opens the system auth browser and captures the redirect (demo flow).".to_string()
                } else {
                    model.oauth_status.clone()
                }),
            ]),
            CardStyle::Outlined,
        ),
        // RegionChart showcase — a variable-width "coverage-gap" chart.
        card(
            column(vec![
                emphasis("Coverage"),
                caption("Income protection across your career (a RegionChart)."),
                coverage_chart(),
            ]),
            CardStyle::Outlined,
        ),
        // Locale-aware formatting showcase — the same amount/date rendered per locale
        // (mobiler_core::format; pure Rust, synchronous, runs in the core).
        format_card(&model.device_locale),
        bundled_images_card(),
        // In-app PDF viewer (Widget::PdfView) — display a backend-generated report.
        card(
            column(vec![
                emphasis("Report"),
                caption("A backend-generated PDF, displayed in-app (Widget::PdfView)."),
                pdf_view("https://www.w3.org/WAI/ER/tests/xhtml/testfiles/resources/pdf/dummy.pdf"),
            ]),
            CardStyle::Outlined,
        ),
        // Live streaming demo (cx.subscribe → built-in `ticker`): a native source
        // pushes N events over time into update(), each re-rendering this card.
        live_card(model),
        push_card(model),
        reminders_card(model),
        analytics_card(model),
        store_card(model),
        system_card(model),
        files_card(model),
        video_card(model),
        playlist_card(model),
        web_card(),
        // Skeleton placeholders — the shimmer shown while content streams in.
        card(
            column(vec![
                emphasis("Loyalty"),
                caption("Syncing your points…"),
                skeleton(),
                skeleton(),
            ]),
            CardStyle::Outlined,
        ),
    ])
}

pub type App = MobilerShell<FadeHouse>;

#[cfg(test)]
mod test {
    use super::*;

    fn app() -> (FadeHouse, Model) {
        (FadeHouse, Model::default())
    }

    #[test]
    fn starts_on_home_with_all_services() {
        let (_, model) = app();
        assert_eq!(model.tab, Tab::Home);
        assert_eq!(model.services.len(), 6);
    }

    #[test]
    fn cancel_booking_removes_the_row() {
        let (app, mut model) = app();
        let mut cx = Cx::<Msg>::default();
        let before = model.bookings.len();
        app.update(Msg::CancelBooking(0), &mut model, &mut cx);
        assert_eq!(model.bookings.len(), before - 1);
        // Out-of-range index is a no-op (doesn't panic).
        app.update(Msg::CancelBooking(99), &mut model, &mut cx);
        assert_eq!(model.bookings.len(), before - 1);
    }

    #[test]
    fn refresh_sets_then_clears_the_flag() {
        let (app, mut model) = app();
        let mut cx = Cx::<Msg>::default();
        app.update(Msg::RefreshBookings, &mut model, &mut cx);
        assert!(model.refreshing, "pull sets the spinner");
        app.update(Msg::BookingsRefreshed, &mut model, &mut cx);
        assert!(!model.refreshing, "the reload response clears it");
    }

    #[test]
    fn pick_day_and_dictate_update_the_model() {
        let (app, mut model) = app();
        let mut cx = Cx::<Msg>::default();
        app.update(Msg::PickDay(12), &mut model, &mut cx);
        assert_eq!(model.picked_day, Some(12));
        app.update(Msg::Dictated("call me tomorrow".into()), &mut model, &mut cx);
        assert_eq!(model.note, "call me tomorrow");
    }

    #[test]
    fn category_filter_narrows_the_grid() {
        let (app, mut model) = app();
        let mut cx = Cx::<Msg>::default();
        app.update(Msg::SelectCategory("Beard".into()), &mut model, &mut cx);
        let beard = model.services.iter().filter(|s| s.category == "Beard").count();
        assert_eq!(beard, 2);
        assert_eq!(model.category, "Beard");
    }

    #[test]
    fn select_tab_switches_screen() {
        let (app, mut model) = app();
        let mut cx = Cx::<Msg>::default();
        app.update(Msg::SelectTab(Tab::Services), &mut model, &mut cx);
        assert_eq!(model.tab, Tab::Services);
    }

    #[test]
    fn open_service_opens_sheet_rate_then_confirm_closes() {
        let (app, mut model) = app();
        let mut cx = Cx::<Msg>::default();
        app.update(Msg::OpenService(0), &mut model, &mut cx);
        assert_eq!(model.open_service, Some(0));
        app.update(Msg::Rate(4), &mut model, &mut cx);
        assert_eq!(model.user_rating, 40);
        app.update(Msg::ConfirmBooking, &mut model, &mut cx);
        assert_eq!(model.open_service, None, "confirming closes the sheet");
    }

    #[test]
    fn book_flow_holds_then_clears_pending_datetime() {
        let (app, mut model) = app();
        let mut cx = Cx::<Msg>::default();
        app.update(Msg::Book, &mut model, &mut cx);
        app.update(Msg::DatePicked("2026-06-10".into()), &mut model, &mut cx);
        assert_eq!(model.pending_date.as_deref(), Some("2026-06-10"));
        app.update(Msg::TimePicked("14:30".into()), &mut model, &mut cx);
        assert_eq!(model.pending_time.as_deref(), Some("14:30"));
        // Confirming clears the pending slots (the toast fires via cx).
        app.update(Msg::BookingDone(true), &mut model, &mut cx);
        assert_eq!(model.pending_date, None);
        assert_eq!(model.pending_time, None);
    }

    #[test]
    fn book_flow_cancelling_a_picker_aborts_cleanly() {
        let (app, mut model) = app();
        let mut cx = Cx::<Msg>::default();
        // Cancel the date picker (empty string) — nothing is held.
        app.update(Msg::DatePicked(String::new()), &mut model, &mut cx);
        assert_eq!(model.pending_date, None);
        // Cancel the time picker after a date — the date is dropped too.
        app.update(Msg::DatePicked("2026-06-10".into()), &mut model, &mut cx);
        app.update(Msg::TimePicked(String::new()), &mut model, &mut cx);
        assert_eq!(model.pending_date, None);
        assert_eq!(model.pending_time, None);
    }

    #[test]
    fn completeness_grows_as_capabilities_are_exercised() {
        let model = Model::default();
        assert!((completeness(&model) - 0.25).abs() < f32::EPSILON, "base profile is 25%");
        let full = Model {
            client: "Sam|+1555".into(),
            location: "37.77,-122.41".into(),
            device: "accelerometer: 0,0,9.8".into(),
            ..Model::default()
        };
        assert!((completeness(&full) - 1.0).abs() < f32::EPSILON, "all three tried → 100%");
    }

    #[test]
    fn record_video_then_share_tracks_last_clip() {
        let (app, mut model) = app();
        let mut cx = Cx::<Msg>::default();
        app.update(Msg::VideoRecorded("file:///tmp/clip.mov".into()), &mut model, &mut cx);
        assert_eq!(model.last_video.as_deref(), Some("file:///tmp/clip.mov"));
        // Cancelling a later recording leaves the previous clip in place.
        app.update(Msg::VideoRecorded(String::new()), &mut model, &mut cx);
        assert_eq!(model.last_video.as_deref(), Some("file:///tmp/clip.mov"));
    }

    fn sample_photo() -> Photo {
        Photo { handle: "blob:abc123".into(), mime: "image/jpeg".into(), bytes: 1_048_576, width: 2048, height: 1536 }
    }

    #[test]
    fn transfer_flow_uploads_then_downloads_it_back() {
        let (app, mut model) = app();
        let mut cx = Cx::<Msg>::default();
        // Cancelling the picker is a no-op that just updates the note.
        app.update(Msg::Picked(Err(PhotoError::Cancelled)), &mut model, &mut cx);
        assert_eq!(model.transfer_pct, None);
        assert_eq!(model.transfer_note, "Cancelled.");
        // A photo that can't be made small enough says so and uploads nothing.
        app.update(Msg::Picked(Err(PhotoError::TooLarge)), &mut model, &mut cx);
        assert_eq!(model.transfer_pct, None);
        assert!(stream_inputs(Msg::Picked(Err(PhotoError::TooLarge))).is_empty());
        // A real pick kicks off the upload leg, labelled from the Photo.
        app.update(Msg::Picked(Ok(sample_photo())), &mut model, &mut cx);
        assert_eq!(model.transfer_pct, Some(0));
        assert_eq!(model.transfer_note, "Uploading 2048×1536 image/jpeg (1.0 MB)…");
        let ups = stream_inputs(Msg::Picked(Ok(sample_photo())));
        assert_eq!(ups.len(), 1);
        assert_eq!(ups[0]["multipart"]["filename"], "photo.jpg");
        assert_eq!(ups[0]["multipart"]["file_content_type"], "image/jpeg");
        app.update(Msg::UpProgress { transferred: 50, total: Some(200) }, &mut model, &mut cx);
        assert_eq!(model.transfer_pct, Some(25));
        assert_eq!(model.transfer_note, "Uploading… 50/200 bytes");
        // A successful upload (status 200) kicks off the download-it-back leg.
        app.update(Msg::UpDone(200, 412), &mut model, &mut cx);
        assert_eq!(model.transfer_pct, Some(0));
        assert_eq!(model.transfer_note, "Uploaded ✓ (server replied 412 bytes) — fetching it back…");
        app.update(Msg::DlProgress { transferred: 100, total: Some(400) }, &mut model, &mut cx);
        assert_eq!(model.transfer_pct, Some(25));
        // Completion clears the progress bar and reports the destination handle.
        app.update(Msg::DlDone { handle: Some("blob:xyz".into()), status: 200 }, &mut model, &mut cx);
        assert_eq!(model.transfer_pct, None);
        assert_eq!(model.transfer_note, "Round trip complete ✓ — saved to blob:xyz");
    }

    #[test]
    fn transfer_flow_surfaces_failures_without_starting_the_next_leg() {
        let (app, mut model) = app();
        let mut cx = Cx::<Msg>::default();
        app.update(Msg::Picked(Ok(sample_photo())), &mut model, &mut cx);
        app.update(Msg::UpDone(500, 0), &mut model, &mut cx);
        assert_eq!(model.transfer_pct, None);
        assert_eq!(model.transfer_note, "Upload failed (status 500).");
        app.update(Msg::DlDone { handle: None, status: 0 }, &mut model, &mut cx);
        assert_eq!(model.transfer_note, "Download failed (status 0).");
    }

    #[test]
    fn pick_for_upload_ignores_a_repeat_tap_while_a_transfer_is_in_flight() {
        let (app, mut model) = app();
        let mut cx = Cx::<Msg>::default();
        // Start a transfer — "bx-up" is now a live subscription (transfer_pct is `Some`).
        app.update(Msg::Picked(Ok(sample_photo())), &mut model, &mut cx);
        assert_eq!(model.transfer_pct, Some(0));
        model.transfer_note = "Uploading…".to_string();
        // A repeat tap while it's in flight must be a no-op: no second `pick_photo` request,
        // no note reset back to "Choose a photo…" — otherwise it'd start a second "bx-up"
        // source that abandons the live one (Cx::subscribe is once-per-key) and its late
        // events would stomp transfer_pct/transfer_note out from under the first transfer.
        app.update(Msg::PickForUpload, &mut model, &mut cx);
        assert_eq!(model.transfer_pct, Some(0), "guard must not touch the in-flight state");
        assert_eq!(model.transfer_note, "Uploading…", "no-op: must not reset the note as a fresh pick would");
        // Once the flow reaches its terminal point, the guard releases and a new pick works again.
        app.update(Msg::UpDone(200, 0), &mut model, &mut cx);
        app.update(Msg::DlDone { handle: Some("blob:xyz".into()), status: 200 }, &mut model, &mut cx);
        assert_eq!(model.transfer_pct, None);
        app.update(Msg::PickForUpload, &mut model, &mut cx);
        assert_eq!(model.transfer_note, "Choose a photo…", "guard released: a fresh pick is allowed again");
    }

    #[test]
    fn search_input_updates_query_and_audience_switches() {
        let (app, mut model) = app();
        let mut cx = Cx::<Msg>::default();
        app.input("search", InputValue::Text("beard".into()), &mut model, &mut cx);
        assert_eq!(model.search, "beard");
        app.update(Msg::SelectAudience(Audience::Kids), &mut model, &mut cx);
        assert_eq!(model.audience, Audience::Kids);
    }

    #[test]
    fn barbershop_theme_carries_the_moj_termin_shapes() {
        let (app, model) = app();
        let Widget::Scaffold { theme: Some(Theme { shapes: Some(sh), .. }), .. } = app.view(&model) else { panic!("no shapes") };
        assert_eq!((sh.card, sh.button, sh.sheet_top), (Some(Radius::Dp(12)), Some(Radius::Pill), Some(Radius::Dp(28))));
    }

    #[test]
    fn barbershop_theme_carries_the_moj_termin_type_scale() {
        let (app, model) = app();
        let Widget::Scaffold { theme: Some(Theme { type_scale: Some(ts), .. }), .. } = app.view(&model) else { panic!("no type scale") };
        assert_eq!(ts.display, Some(TypeSpec::new(36, 700, FamilyRole::Display)));
        assert_eq!(ts.caption, Some(TypeSpec::new(12, 400, FamilyRole::Body)));
    }

    #[test]
    fn barbershop_theme_carries_the_moj_termin_palette() {
        let p = moj_termin_palette();
        assert_eq!(p.dark.background, Some(Rgb::hex(0x231f20)));
        assert_eq!(p.dark.danger, Some(TonePair::new(Rgb::hex(0x4d2626), Rgb::hex(0xffb4ab))));
        assert_eq!(p.light.on_primary, None);
        let (app, mut model) = app();
        assert!(matches!(
            app.view(&model),
            Widget::Scaffold { appearance: Some(Appearance::Dark), theme: Some(Theme { palette: Some(_), .. }), .. }
        ));
        app.update(Msg::SetAppearance(Appearance::System), &mut model, &mut Cx::<Msg>::default());
        assert!(matches!(app.view(&model), Widget::Scaffold { appearance: Some(Appearance::System), .. }));
        app.update(Msg::SystemAppearance("light".into()), &mut model, &mut Cx::<Msg>::default());
        assert_eq!(model.system_appearance, "light");
    }

    #[test]
    fn large_controls_and_serbian_calendar_toggles() {
        let (app, mut model) = app();
        let mut cx = Cx::<Msg>::default();
        app.input("large_controls", InputValue::Bool(true), &mut model, &mut cx);
        app.input("serbian_calendar", InputValue::Bool(true), &mut model, &mut cx);
        assert!(model.large_controls && model.serbian_calendar);
        assert!(matches!(
            app.view(&model),
            Widget::Scaffold { theme: Some(Theme { density: Density::Large, .. }), .. }
        ));
    }

    #[test]
    fn glass_tabs_toggle_sets_the_ios_option_on_the_root_scaffold() {
        let (app, mut model) = app();
        let mut cx = Cx::<Msg>::default();
        assert!(matches!(app.view(&model), Widget::Scaffold { ios_glass_tabs: false, .. }));
        app.input("glass_tabs", InputValue::Bool(true), &mut model, &mut cx);
        assert!(matches!(app.view(&model), Widget::Scaffold { ios_glass_tabs: true, .. }));
    }

    // Drives the full shell so the test sees the streams (transfers) the update starts.
    fn stream_inputs(msg: Msg) -> Vec<serde_json::Value> {
        use crux_core::App as _;
        let shell = App::default();
        let mut model = Model::default();
        let mut cmd = shell.update(mobiler_core::Action::Fired { token: serde_json::to_string(&msg).unwrap() }, &mut model);
        cmd.effects()
            .filter_map(|e| match e {
                mobiler_core::Effect::PluginStream(r) => serde_json::from_str(&r.operation.input).ok(),
                _ => None,
            })
            .collect()
    }

    // Drives the full shell so the test sees the plugin requests the update emits.
    fn dialog_inputs(msg: Msg) -> Vec<(String, String, serde_json::Value)> {
        use crux_core::App as _;
        let shell = App::default();
        let mut model = Model::default();
        let mut cmd = shell.update(mobiler_core::Action::Fired { token: serde_json::to_string(&msg).unwrap() }, &mut model);
        cmd.effects()
            .filter_map(|e| match e {
                mobiler_core::Effect::Plugin(r) => Some((
                    r.operation.plugin.clone(),
                    r.operation.op.clone(),
                    serde_json::from_str(&r.operation.input).unwrap_or(serde_json::Value::Null),
                )),
                _ => None,
            })
            .collect()
    }

    #[test]
    fn share_poster_sends_sharefile_json() {
        let calls = dialog_inputs(Msg::SharePoster);
        assert_eq!(calls.len(), 1);
        let (plugin, op, v) = &calls[0];
        assert_eq!((plugin.as_str(), op.as_str()), ("sharefile", "file"));
        assert_eq!(v["source"], POSTER_URL);
        assert_eq!(v["text"], "Book at Fade House");
        assert_eq!(v["name"], "fadehouse.png");
    }

    #[test]
    fn save_poster_sends_saveimage() {
        let calls = dialog_inputs(Msg::SavePoster);
        assert_eq!(calls.len(), 1);
        let (plugin, op, v) = &calls[0];
        assert_eq!((plugin.as_str(), op.as_str()), ("saveimage", "save"));
        assert_eq!(v["source"], POSTER_URL);
        assert_eq!(v["name"], "fadehouse.png");
    }

    #[test]
    fn cancel_next_asks_with_destructive_labels() {
        let calls = dialog_inputs(Msg::AskCancelNext);
        assert_eq!(calls.len(), 1);
        let (plugin, op, v) = &calls[0];
        assert_eq!((plugin.as_str(), op.as_str()), ("dialog", "confirm"));
        assert_eq!(v["confirm_label"], "Cancel booking");
        assert_eq!(v["cancel_label"], "Keep it");
        assert_eq!(v["destructive"], true);
    }

    #[test]
    fn cancel_next_answer_removes_only_when_confirmed() {
        let (app, mut model) = app();
        let mut cx = Cx::<Msg>::default();
        let before = model.bookings.len();
        app.update(Msg::CancelNextAnswered(false), &mut model, &mut cx);
        assert_eq!(model.bookings.len(), before);
        app.update(Msg::CancelNextAnswered(true), &mut model, &mut cx);
        assert_eq!(model.bookings.len(), before - 1);
    }

    #[test]
    fn dialing_without_a_dialer_says_so() {
        let calls = dialog_inputs(Msg::DialShop);
        assert_eq!((calls[0].0.as_str(), calls[0].1.as_str()), ("browser", "open"));
        let text = |ok: bool, why: &str| dialog_inputs(Msg::Dialed(ok, why.into())).first().map(|c| c.2["text"].as_str().unwrap_or("").to_string());
        assert_eq!(text(false, "no app can open this link").as_deref(), Some("This device can't place calls"));
        assert_eq!(text(false, "blocked").as_deref(), Some("Allow pop-ups to place calls"));
        assert_eq!(text(false, "cancelled"), None); // the user said no — nothing to explain
        assert_eq!(text(true, "opened"), None);
    }

    #[test]
    fn nav_check_pushed_screen_has_no_tabs_and_a_bottom_bar() {
        let (app, mut model) = app();
        let mut cx = Cx::<Msg>::default();
        app.update(Msg::OpenNavCheck, &mut model, &mut cx);
        let Widget::Scaffold { depth, tabs, route, back, bottom_bar, .. } = app.view(&model) else { panic!("not a scaffold") };
        assert_eq!(depth, 2);
        assert!(tabs.is_empty());
        assert_eq!(route, "Transition check");
        assert!(back.is_some());
        assert_eq!(bottom_bar.map(|b| b.len()), Some(1));
        app.update(Msg::CloseNavCheck, &mut model, &mut cx);
        let Widget::Scaffold { depth, tabs, .. } = app.view(&model) else { panic!("not a scaffold") };
        assert_eq!(depth, 1);
        assert!(!tabs.is_empty());
    }

    #[test]
    fn nav_check_deeper_is_depth_three_and_backs_to_the_pushed_screen() {
        let (app, mut model) = app();
        let mut cx = Cx::<Msg>::default();
        app.update(Msg::OpenNavCheck, &mut model, &mut cx);
        app.update(Msg::OpenNavCheckDeeper, &mut model, &mut cx);
        let Widget::Scaffold { depth, tabs, route, .. } = app.view(&model) else { panic!("not a scaffold") };
        assert_eq!((depth, route.as_str()), (3, "Transition check (deeper)"));
        assert!(tabs.is_empty());
        app.update(Msg::OpenNavCheck, &mut model, &mut cx);
        let Widget::Scaffold { depth, route, .. } = app.view(&model) else { panic!("not a scaffold") };
        assert_eq!((depth, route.as_str()), (2, "Transition check"));
    }

    #[test]
    fn nav_check_in_tab_keeps_tabs() {
        let (app, mut model) = app();
        let mut cx = Cx::<Msg>::default();
        app.update(Msg::SelectTab(Tab::Profile), &mut model, &mut cx);
        app.update(Msg::OpenNavCheckInTab, &mut model, &mut cx);
        let Widget::Scaffold { depth, tabs, route, .. } = app.view(&model) else { panic!("not a scaffold") };
        assert_eq!(depth, 2);
        assert_eq!(route, "Transition check (tab)");
        assert!(tabs.iter().any(|t| t.selected && t.label == "Profile"), "Profile stays selected");
    }

    #[test]
    fn service_detail_pins_book_and_call() {
        let (app, mut model) = app();
        model.tab = Tab::Services;
        assert!(matches!(app.view(&model), Widget::Scaffold { bottom_bar: None, .. }));
        model.selected_service = Some(0);
        let v = app.view(&model);
        let Widget::Scaffold { bottom_bar: Some(bar), .. } = &v else { panic!("no bottom bar") };
        let j = serde_json::to_string(bar).unwrap();
        assert_eq!(bar.len(), 2);
        assert!(j.contains(r#""label":"Book""#) && j.contains(r#""label":"Call""#), "{j}");
    }

    #[test]
    fn booking_sheet_shows_step_two_of_three() {
        let (_, model) = app();
        let j = serde_json::to_string(&booking_sheet(&model.services[0], 0, "")).unwrap();
        assert!(j.contains(r#""Steps":{"total":3,"current":2,"caption":true}"#), "{j}");
    }

    #[test]
    fn bookings_show_a_three_column_grid_and_a_dashed_free_slot() {
        let (_, model) = app();
        let j = serde_json::to_string(&bookings_screen(&model)).unwrap();
        assert!(j.contains(r#""columns":3"#), "{j}");
        assert!(j.contains(r#""style":"Dashed""#));
        assert!(j.contains("09:00") && j.contains("11:30"));
    }

    #[test]
    fn bookings_show_icon_badges_and_an_initials_avatar() {
        let (_, model) = app();
        let j = serde_json::to_string(&bookings_screen(&model)).unwrap();
        for (label, icon) in [("Confirmed", "Check"), ("Pending", "Clock"), ("Finished", "DoneAll"), ("No-show", "Close")] {
            assert!(j.contains(&format!("\"label\":\"{label}\"")) && j.contains(&format!("\"icon\":\"{icon}\"")), "{label}");
        }
        assert!(j.contains(r#""initials":"MJ","size":40"#), "{j}");
    }

    #[test]
    fn home_has_an_extended_book_fab() {
        let (app, model) = app();
        assert!(matches!(
            app.view(&model),
            Widget::Scaffold { fab: Some(mobiler_core::Fab { label: Some(l), .. }), .. } if l == "Book"
        ));
    }

    #[test]
    fn cancelling_a_booking_offers_undo() {
        let calls = dialog_inputs(Msg::CancelBooking(1));
        assert_eq!(calls.len(), 1);
        let (plugin, op, v) = &calls[0];
        assert_eq!((plugin.as_str(), op.as_str()), ("snackbar", "show"));
        assert_eq!(v["action_label"], "Undo");
        assert!(v["text"].as_str().unwrap().starts_with("Cancelled "));
    }

    #[test]
    fn undo_restores_the_cancelled_booking_in_place() {
        let (app, mut model) = app();
        let mut cx = Cx::<Msg>::default();
        let before = model.bookings.clone();
        let undo = |undo: bool, index: usize, booking: &str| Msg::UndoCancel { undo, index, booking: booking.to_string(), next: None };
        app.update(Msg::CancelBooking(1), &mut model, &mut cx);
        assert_eq!(model.bookings.len(), before.len() - 1);
        app.update(undo(true, 1, &before[1]), &mut model, &mut cx);
        assert_eq!(model.bookings, before);
        // Two quick cancels: the first snackbar resolves "replaced" (undo = false) after the second
        // is shown, and the second's Undo still restores the second booking.
        app.update(Msg::CancelBooking(0), &mut model, &mut cx);
        app.update(Msg::CancelBooking(0), &mut model, &mut cx);
        app.update(undo(false, 0, &before[0]), &mut model, &mut cx);
        app.update(undo(true, 0, &before[1]), &mut model, &mut cx);
        assert_eq!(model.bookings, before[1..].to_vec());
    }

    #[test]
    fn undo_restores_before_the_booking_that_followed_it() {
        // [A, B, C]: cancel B, then A — undoing B puts it back before C, not at its stale index 1.
        let (app, mut model) = app();
        let mut cx = Cx::<Msg>::default();
        let before = model.bookings.clone();
        app.update(Msg::CancelBooking(1), &mut model, &mut cx);
        app.update(Msg::CancelBooking(0), &mut model, &mut cx);
        let undo_b = Msg::UndoCancel { undo: true, index: 1, booking: before[1].clone(), next: Some(before[2].clone()) };
        app.update(undo_b, &mut model, &mut cx);
        assert_eq!(model.bookings, vec![before[1].clone(), before[2].clone()]);
    }

    #[test]
    fn booking_flow_pickers_carry_labels() {
        let calls = dialog_inputs(Msg::Book);
        let (plugin, op, v) = &calls[0];
        assert_eq!((plugin.as_str(), op.as_str()), ("datetime", "date"));
        assert_eq!(v["title"], "Pick a day");
    }

    #[test]
    fn root_scaffold_carries_the_app_labels() {
        let (app, model) = app();
        match app.view(&model) {
            Widget::Scaffold { labels: Some(l), .. } => {
                assert_eq!(l.back.as_deref(), Some("Back to shop"));
                assert_eq!(l.load_more.as_deref(), Some("Show more"));
                assert_eq!(l.refresh.as_deref(), Some("Reload"));
                assert_eq!(l.ok.as_deref(), Some("Sure"));
                assert_eq!(l.cancel.as_deref(), Some("No thanks"));
                assert_eq!(l.done.as_deref(), Some("Pick"));
            }
            other => panic!("expected a labelled scaffold, got {other:?}"),
        }
    }

    #[test]
    fn reschedule_asks_with_a_plain_confirm() {
        let calls = dialog_inputs(Msg::AskReschedule);
        let (plugin, op, v) = &calls[0];
        assert_eq!((plugin.as_str(), op.as_str()), ("dialog", "confirm"));
        // Plain cx.confirm: no per-call labels, so the scaffold's ok/cancel apply in the shell.
        assert!(v.get("confirm_label").is_none() && v.get("cancel_label").is_none());
    }

    #[test]
    fn time_picker_leaves_accept_to_the_scaffold_default() {
        let calls = dialog_inputs(Msg::DatePicked("2026-09-30".into()));
        let (_, op, v) = &calls[0];
        assert_eq!(op, "time");
        assert!(v.get("confirm_label").is_none(), "accept button comes from ShellLabels.done");
        assert_eq!(v["cancel_label"], "Back");
    }

    #[test]
    fn feed_tab_body_is_a_column_with_a_fill_list() {
        let (app, mut model) = app();
        model.tab = Tab::Feed;
        match app.view(&model) {
            Widget::Scaffold { body, labels: Some(l), .. } => {
                let Widget::Column { children } = *body else { panic!("feed body should be a column") };
                assert_eq!(children.iter().filter(|c| matches!(c, Widget::LazyList { fill: true, .. })).count(), 1);
                assert!(l.pdf_error.is_some() && l.pdf_title.is_some() && l.web_title.is_some());
            }
            other => panic!("expected a scaffold, got {other:?}"),
        }
    }

    #[test]
    fn reminder_time_carries_across_minute_day_month_and_leap_year() {
        assert_eq!(wall_plus_seconds("2026-11-27 14:05:33", 120).as_deref(), Some("2026-11-27 14:07:33"));
        assert_eq!(wall_plus_seconds("2026-11-30 23:59:00", 120).as_deref(), Some("2026-12-01 00:01:00"));
        assert_eq!(wall_plus_seconds("2026-12-31 23:58:30", 120).as_deref(), Some("2027-01-01 00:00:30"));
        assert_eq!(wall_plus_seconds("2028-02-28 23:59:59", 120).as_deref(), Some("2028-02-29 00:01:59"));
        assert_eq!(wall_plus_seconds("2027-02-28 23:59:59", 120).as_deref(), Some("2027-03-01 00:01:59"));
        assert_eq!(wall_plus_seconds("not a time", 120), None);
        assert_eq!(reminder_id("2026-11-27 14:05:33"), Some(27_140_533));
        assert_eq!(reminder_id("garbage"), None);
    }

    #[test]
    fn exact_in_2_min_schedules_with_precision_exact() {
        let calls = dialog_inputs(Msg::ReminderExactNow(PluginResponse::text(true, "2026-11-27 14:05:33")));
        assert_eq!(calls.len(), 1);
        let (plugin, op, input) = &calls[0];
        assert_eq!((plugin.as_str(), op.as_str()), ("notifications", "schedule"));
        assert_eq!(input["at"], "2026-11-27 14:07:33");
        assert_eq!(input["precision"], "exact");
        // The plain demo reminder never asks for a precision (its reply stays "").
        let calls = dialog_inputs(Msg::ReminderNow(PluginResponse::text(true, "2026-11-27 14:05:33")));
        assert!(calls[0].2.get("precision").is_none());
    }

    #[test]
    fn exact_status_and_settings_call_the_plugin() {
        let calls = dialog_inputs(Msg::ReminderExactStatus);
        assert_eq!((calls[0].0.as_str(), calls[0].1.as_str()), ("notifications", "exactAlarmStatus"));
        let calls = dialog_inputs(Msg::ReminderExactSettings);
        assert_eq!((calls[0].0.as_str(), calls[0].1.as_str()), ("notifications", "openSettings"));
        assert_eq!(calls[0].2["page"], "exact_alarms");
    }

    #[test]
    fn remind_in_two_minutes_schedules_at_now_plus_two_with_snooze_and_open() {
        let calls = dialog_inputs(Msg::ReminderNow(PluginResponse::text(true, "2026-11-27 14:05:33")));
        assert_eq!(calls.len(), 1);
        let (plugin, op, input) = &calls[0];
        assert_eq!((plugin.as_str(), op.as_str()), ("notifications", "schedule"));
        assert_eq!(input["id"], 27_140_533);
        assert_eq!(input["at"], "2026-11-27 14:07:33");
        assert_eq!(input["payload"], "barbershop-demo");
        assert_eq!(input["actions"][0]["kind"], "snooze");
        assert_eq!(input["actions"][0]["snooze_minutes"], 1);
        assert_eq!(input["actions"][1]["kind"], "open");
        assert!(input.get("after_seconds").is_none());
        // A shell without the clock (`unknown op 'now'`) falls back to after_seconds and a counter id.
        let calls = dialog_inputs(Msg::ReminderNow(PluginResponse::text(false, "unknown op 'now'")));
        assert_eq!(calls.len(), 1);
        let (_, op, input) = &calls[0];
        assert_eq!(op, "schedule");
        assert_eq!((input["id"].as_u64(), input["after_seconds"].as_u64()), (Some(1), Some(120)));
        assert!(input.get("at").is_none());
        assert_eq!(input["actions"][0]["snooze_minutes"], 1);
    }

    #[test]
    fn reminder_events_log_keeps_the_last_ten_newest_first_and_errors_show() {
        let (app, mut model) = app();
        let mut cx = Cx::<Msg>::default();
        for i in 0..12 {
            let ev = format!(r#"{{"type":"snoozed","id":{i},"payload":"barbershop-demo","at":"2026-11-27 14:0{}:00"}}"#, i % 10);
            app.update(Msg::ReminderEvent(PluginResponse::text(true, ev)), &mut model, &mut cx);
        }
        assert_eq!(model.reminders_log.len(), 10);
        assert_eq!(model.reminders_log[0], "14:01:00 snoozed #11 · barbershop-demo");
        let opened = r#"{"type":"opened","id":7,"action_id":"open","at":"2026-11-27 14:09:00"}"#;
        app.update(Msg::ReminderEvent(PluginResponse::text(true, opened)), &mut model, &mut cx);
        assert_eq!(model.reminders_log[0], "14:09:00 opened #7 · open");
        // Web: the shell answers "plugin not available"; the card shows it instead of failing.
        app.update(Msg::ReminderAck("status".into(), PluginResponse::text(false, "plugin not available")), &mut model, &mut cx);
        assert_eq!(model.reminders_status, "status failed: plugin not available");
        app.update(Msg::ReminderAck("pending".into(), PluginResponse::text(true, "[]")), &mut model, &mut cx);
        assert_eq!((model.reminders_pending.as_str(), model.reminders_status.as_str()), ("[]", "pending: 0"));
        let many = format!("[{}]", vec![r#"{"id":1,"fire_at":"2026-11-27 14:07:33","snoozed":false}"#; 40].join(","));
        app.update(Msg::ReminderAck("pending".into(), PluginResponse::text(true, many)), &mut model, &mut cx);
        assert_eq!(model.reminders_status, "pending: 40");
        assert!(model.reminders_pending.ends_with('…') && model.reminders_pending.chars().count() == 161);
    }

    #[test]
    fn payload_check_input_carries_the_exact_strings() {
        let v: serde_json::Value = serde_json::from_str(&payload_check_input()).unwrap();
        assert_eq!((v["id"].as_u64(), v["after_seconds"].as_u64()), (Some(5001), Some(20)));
        assert_eq!(v["title"], "Quote \" test 🙂");
        assert_eq!(v["body"], "line1\nline2");
        assert_eq!(v["payload"].as_str(), Some("he said \"hi\"\nline2 🙂 \\/ end"));
        assert!(v["payload"].as_str().unwrap().contains('\n') && v.get("at").is_none());
    }

    #[test]
    fn payload_check_event_line_says_ok_or_mismatch_with_the_escaped_payload() {
        let event = |p: &str| {
            let ev = serde_json::json!({"type": "opened", "id": 5001, "payload": p, "at": "2026-11-27 14:09:00"});
            reminder_event_line(&ev.to_string())
        };
        let ok = event(PAYLOAD_CHECK);
        assert_eq!(ok, r#"14:09:00 opened #5001 · payload OK "he said \"hi\"\nline2 🙂 \\/ end""#);
        // A lost newline, or a stripped backslash, is a mismatch and shows in the escaped text.
        assert!(event("he said \"hi\" line2 🙂 \\/ end").contains("payload MISMATCH"));
        assert!(event("he said \"hi\"\nline2 🙂 / end").contains("payload MISMATCH"));
        let none = reminder_event_line(r#"{"type":"opened","id":5001,"at":"2026-11-27 14:09:00"}"#);
        assert!(none.contains("payload MISMATCH") && none.contains("<none>"));
        // Only an `opened` event gets a verdict; a dismissal or snooze of the check shows plainly.
        let dismissed = reminder_event_line(r#"{"type":"dismissed","id":5001,"at":"2026-11-27 14:09:00"}"#);
        assert_eq!(dismissed, "14:09:00 dismissed #5001");
        // Other reminders keep the plain format.
        assert_eq!(reminder_event_line(r#"{"type":"opened","id":7,"payload":"x","at":"2026-11-27 14:09:00"}"#), "14:09:00 opened #7 · x");
    }

    #[test]
    fn far_future_input_is_a_day_plus_i_seconds_out() {
        let v: serde_json::Value = serde_json::from_str(&far_future_input(2000, 64)).unwrap();
        assert_eq!((v["id"].as_u64(), v["after_seconds"].as_u64()), (Some(2064), Some(86_464)));
    }

    #[test]
    fn fill_check_sends_cancel_all_then_65_schedules_and_counts_the_replies() {
        let calls = dialog_inputs(Msg::ReminderCheckFill);
        assert_eq!(calls.len(), 66);
        assert_eq!(calls[0].1, "cancelAll");
        assert_eq!((calls[1].2["id"].as_u64(), calls[64].2["id"].as_u64(), calls[65].2["id"].as_u64()), (Some(2001), Some(2064), Some(2065)));
        let mut c = Check::new(1, "fill to 64", 65, Some(2065));
        assert!(!c.record(0, true, ""));
        for id in 2001..=2064 {
            assert!(!c.record(id, true, ""));
        }
        assert!(c.record(2065, false, "pending_limit: 64 pending notifications on iOS"));
        assert_eq!(c.summary(), "64 ok, 0 failed; #2065: pending_limit: 64 pending notifications on iOS");
        assert!(!c.record(2066, true, ""), "a stale reply after the end is ignored");
    }

    #[test]
    fn replan_check_lists_pending_first_then_cancels_all_then_40_schedules() {
        let calls = dialog_inputs(Msg::ReminderCheckReplan);
        assert_eq!(calls.len(), 42);
        assert_eq!((calls[0].1.as_str(), calls[1].1.as_str()), ("listPending", "cancelAll"));
        assert_eq!((calls[2].2["id"].as_u64(), calls[41].2["id"].as_u64()), (Some(3001), Some(3040)));
        let mut c = Check::new(1, "re-plan 40", 40, None);
        c.before = Some("64".into());
        assert!((1..=39).all(|i| !c.record(3000 + i, true, "")));
        assert!(c.record(3040, false, "pending_limit: 64 pending notifications on iOS"));
        assert_eq!(c.summary(), "before 64 \u{2192} 39 ok, 1 failed (pending_limit: 64 pending notifications on iOS)");
    }

    #[test]
    fn a_failed_cancel_all_is_reported_even_after_the_last_schedule_reply() {
        let (app, mut model) = app();
        let mut cx = Cx::<Msg>::default();
        app.update(Msg::ReminderCheckOverlap, &mut model, &mut cx);
        let gen = model.reminders_gen;
        app.update(Msg::ReminderCheckStep(gen, 4001, PluginResponse::text(true, "")), &mut model, &mut cx);
        app.update(Msg::ReminderCheckListed(gen, PluginResponse::text(true, "[]")), &mut model, &mut cx);
        app.update(Msg::ReminderCheckStep(gen, 0, PluginResponse::text(false, "failed")), &mut model, &mut cx);
        assert!(model.reminders_status.ends_with("; cancelAll failed: failed"), "{}", model.reminders_status);
        let mut c = Check::new(1, "x", 1, None);
        assert!(c.record(1, true, ""));
        c.record(0, false, "failed");
        assert!(c.summary().ends_with("cancelAll failed: failed"));
    }

    #[test]
    fn replies_of_an_earlier_check_run_are_ignored() {
        let (app, mut model) = app();
        let mut cx = Cx::<Msg>::default();
        app.update(Msg::ReminderCheckFill, &mut model, &mut cx);
        let old = model.reminders_gen;
        app.update(Msg::ReminderCheckReplan, &mut model, &mut cx);
        assert_ne!(old, model.reminders_gen);
        let before = (model.reminders_check.ok, model.reminders_check.failed, model.reminders_check.left);
        app.update(Msg::ReminderCheckStep(old, 2001, PluginResponse::text(true, "")), &mut model, &mut cx);
        app.update(Msg::ReminderCheckStep(old, 3001, PluginResponse::text(false, "pending_limit")), &mut model, &mut cx);
        app.update(Msg::ReminderCheckBefore(old, PluginResponse::text(true, "[]")), &mut model, &mut cx);
        app.update(Msg::ReminderCheckListed(old, PluginResponse::text(true, "[]")), &mut model, &mut cx);
        assert_eq!((model.reminders_check.ok, model.reminders_check.failed, model.reminders_check.left), before);
        assert!(model.reminders_check.before.is_none() && model.reminders_status.is_empty());
        // The current run's reply counts.
        app.update(Msg::ReminderCheckStep(model.reminders_gen, 3001, PluginResponse::text(true, "")), &mut model, &mut cx);
        assert_eq!(model.reminders_check.ok, 1);
    }

    #[test]
    fn replan_result_line_shows_the_pending_count_before() {
        let (app, mut model) = app();
        let mut cx = Cx::<Msg>::default();
        app.update(Msg::ReminderCheckReplan, &mut model, &mut cx);
        let gen = model.reminders_gen;
        let sixty_four = format!("[{}]", vec![r#"{"id":1,"fire_at":"x","snoozed":false}"#; 64].join(","));
        app.update(Msg::ReminderCheckBefore(gen, PluginResponse::text(true, sixty_four)), &mut model, &mut cx);
        for i in 1..=40 {
            app.update(Msg::ReminderCheckStep(gen, 3000 + i, PluginResponse::text(true, "")), &mut model, &mut cx);
        }
        let forty = format!("[{}]", vec![r#"{"id":1,"fire_at":"x","snoozed":false}"#; 40].join(","));
        app.update(Msg::ReminderCheckListed(gen, PluginResponse::text(true, forty)), &mut model, &mut cx);
        assert_eq!(model.reminders_status, "re-plan 40: before 64 \u{2192} 40 ok, 0 failed; pending: 40");
    }

    #[test]
    fn overlap_check_schedules_the_fall_back_half_past_two_and_lists_its_entry() {
        let calls = dialog_inputs(Msg::ReminderCheckOverlap);
        assert_eq!(calls.len(), 1);
        assert_eq!((calls[0].2["id"].as_u64(), calls[0].2["at"].as_str()), (Some(4001), Some("2027-10-31 02:30")));
        let (app, mut model) = app();
        let mut cx = Cx::<Msg>::default();
        app.update(Msg::ReminderCheckOverlap, &mut model, &mut cx);
        let gen = model.reminders_gen;
        app.update(Msg::ReminderCheckStep(gen, 4001, PluginResponse::text(true, "")), &mut model, &mut cx);
        let list = r#"[{"id":4001,"fire_at":"2027-10-31 02:30:00","snoozed":false}]"#;
        app.update(Msg::ReminderCheckListed(gen, PluginResponse::text(true, list)), &mut model, &mut cx);
        assert!(model.reminders_status.starts_with("overlap hour: 1 ok, 0 failed; pending entry {"), "{}", model.reminders_status);
        assert!(model.reminders_status.contains("2027-10-31 02:30:00"));
    }
}
