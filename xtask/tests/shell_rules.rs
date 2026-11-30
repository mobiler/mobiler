//! Shell rules that are bug fixes rather than decisions (no ADR), pinned so they don't regress.

use std::path::PathBuf;

fn repo(rel: &str) -> String {
    let p = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..").join(rel);
    std::fs::read_to_string(&p).unwrap_or_else(|e| panic!("read {}: {e}", p.display()))
}

const ANDROID_SHELLS: [&str; 2] = [
    "mobiler/templates/Android/app/src/main/java/__PACKAGE_PATH__/MainActivity.kt",
    "demos/barbershop/Android/app/src/main/java/dev/mobiler/barbershop/MainActivity.kt",
];

/// The text of a top-level Kotlin function, from its `fun name(` line to the next top-level declaration.
fn kotlin_fn<'a>(src: &'a str, name: &str) -> &'a str {
    let head = format!("fun {name}(");
    let start = src
        .lines()
        .scan(0usize, |off, l| {
            let at = *off;
            *off += l.len() + 1;
            Some((at, l))
        })
        .find(|(_, l)| !l.starts_with(' ') && l.contains(&head))
        .map(|(at, _)| at)
        .unwrap_or_else(|| panic!("no top-level `{head}`"));
    let rest = &src[start..];
    let end = rest.find("\n}\n").map(|e| e + 3).unwrap_or(rest.len());
    &rest[..end]
}

/// Samsung, Android 13 and the API 36 emulator: a WebView drawn into an off-screen layer crashes the
/// renderer (SIGSEGV in GLFunctorDrawable). Android 12+'s stretch overscroll draws the scrolled content
/// into such a layer, so pulling a screen that holds a WebView past its edge crashed the app. A screen
/// holding a WebView gets no stretch: its body and a root without a Scaffold go through
/// `NoStretchOverWebView`, which turns overscroll off only when `holdsWebView`.
#[test]
fn android_never_stretches_a_screen_holding_a_webview() {
    let mut guards = Vec::new();
    for path in ANDROID_SHELLS {
        let src = repo(path);
        let guard = kotlin_fn(&src, "NoStretchOverWebView");
        assert!(guard.contains("holdsWebView("), "{path}: NoStretchOverWebView must check holdsWebView");
        assert!(
            guard.contains("LocalOverscrollFactory provides if (") && guard.contains("null else LocalOverscrollFactory.current"),
            "{path}: NoStretchOverWebView must turn overscroll off"
        );
        // One call site for the content: a WebView appearing must not rebuild the screen under it.
        assert_eq!(guard.matches("content").count(), 3, "{path}: NoStretchOverWebView must call its content from one place");
        assert_eq!(
            src.matches("LocalOverscrollFactory provides").count(),
            1,
            "{path}: overscroll is turned off only in NoStretchOverWebView"
        );
        assert!(src.contains("NoStretchOverWebView(sheet.child)"), "{path}: a sheet must go through NoStretchOverWebView");
        assert!(
            kotlin_fn(&src, "ScreenBody").contains("NoStretchOverWebView(screen)"),
            "{path}: ScreenBody must go through NoStretchOverWebView"
        );
        let root = src
            .find("// Cap + center the content column so a phone layout")
            .unwrap_or_else(|| panic!("{path}: no root (non-Scaffold) branch"));
        assert!(
            src[root.saturating_sub(400)..root].contains("NoStretchOverWebView(view)"),
            "{path}: the root without a Scaffold must go through NoStretchOverWebView"
        );
        guards.push(guard.to_string());
    }
    assert_eq!(guards[0], guards[1], "NoStretchOverWebView differs between the template and barbershop");
}
