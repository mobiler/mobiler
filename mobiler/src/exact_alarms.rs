//! `mobiler.toml` `[notifications] exact_alarms`: declare Android's `SCHEDULE_EXACT_ALARM` so the
//! `notifications` plugin can arm a reminder asked for with `"precision": "exact"` exactly (ADR-0075). The
//! template ships the `<uses-permission>` line between `mobiler:exact-alarms` markers, switched off; `true`
//! switches it on, `false` (or no key) off. iOS needs nothing: its reminders already fire on time.

use std::fs;
use std::path::Path;

use anyhow::Context;
use serde::Deserialize;

use crate::deep_links::{toggle, ANDROID_MANIFEST, XML_OFF};

pub(crate) const XML_BEGIN: &str = "<!-- mobiler:exact-alarms-begin -->";
pub(crate) const XML_END: &str = "<!-- mobiler:exact-alarms-end -->";

#[derive(Default, Debug)]
pub struct SyncReport {
    pub written: Vec<String>,
    pub warnings: Vec<String>,
    /// The config couldn't be read or applied, so nothing was written.
    pub failed: bool,
}

#[derive(Deserialize, Default)]
struct Manifest {
    notifications: Option<Notifications>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Notifications {
    #[serde(default)]
    exact_alarms: bool,
}

/// Sync `[notifications] exact_alarms` into the Android manifest. No `mobiler.toml`, no table or no key:
/// switched off. An app without Android, or (when off) without the markers, is left alone.
pub fn sync(root: &Path) -> anyhow::Result<SyncReport> {
    let mut report = SyncReport::default();
    let Some(on) = read_enabled(root, &mut report)? else { return Ok(report) };
    let path = root.join(ANDROID_MANIFEST);
    let text = match fs::read_to_string(&path) {
        Ok(t) => t,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(report),
        Err(e) => {
            report.warnings.push(format!("{ANDROID_MANIFEST}: can't read it ({e}) — nothing synced"));
            report.failed = true;
            return Ok(report);
        }
    };
    match toggle(&text, XML_BEGIN, XML_END, XML_OFF, on, "exact-alarm") {
        Ok(Some(new)) => {
            if on && !crate::deep_links::strip_xml_comments(&new).contains("android:name=\".NotificationRearmReceiver\"") {
                report.warnings.push(
                    "[notifications] exact_alarms is set but the notifications plugin is not installed (`mobiler plugin add notifications`)"
                        .to_string(),
                );
            }
            if new != text {
                crate::fsguard::write(root, &path, new)?;
                report.written.push(ANDROID_MANIFEST.to_string());
            }
        }
        Ok(None) if on => {
            report.warnings.push(format!(
                "{ANDROID_MANIFEST} has no exact-alarm markers — run `mobiler upgrade --apply` and merge the manifest to get them; nothing synced"
            ));
            report.failed = true;
        }
        Ok(None) => {}
        Err(e) => {
            report.warnings.push(format!("{ANDROID_MANIFEST}: {e} — nothing synced"));
            report.failed = true;
        }
    }
    Ok(report)
}

/// `Some(on)`: `[notifications] exact_alarms`, false without the key, table or file. `None` when the table
/// is invalid (a warning).
fn read_enabled(root: &Path, report: &mut SyncReport) -> anyhow::Result<Option<bool>> {
    let path = root.join("mobiler.toml");
    if !path.exists() {
        return Ok(Some(false));
    }
    let text = fs::read_to_string(&path).with_context(|| format!("reading {}", path.display()))?;
    match toml::from_str::<Manifest>(&text) {
        Ok(m) => Ok(Some(m.notifications.is_some_and(|n| n.exact_alarms))),
        Err(e) => {
            report.warnings.push(format!("mobiler.toml [notifications]: {} — nothing synced", e.message()));
            report.failed = true;
            Ok(None)
        }
    }
}

/// `mobiler exact-alarms sync` — run the sync from the app root and print what happened. Fails (non-zero
/// exit) when the config couldn't be applied.
pub fn run_sync_cli() -> anyhow::Result<()> {
    let root = std::env::current_dir().context("reading current directory")?;
    let report = sync(&root)?;
    for w in &report.warnings {
        eprintln!("warning: exact alarms: {w}");
    }
    for p in &report.written {
        println!("  wrote   {p}");
    }
    if report.failed {
        anyhow::bail!("[notifications] exact_alarms not applied (see the warnings above)");
    }
    if report.written.is_empty() {
        let mut ignored = SyncReport::default();
        let on = read_enabled(&root, &mut ignored)?.unwrap_or(false);
        println!("Android exact alarms {}, up to date.", if on { "declared" } else { "off" });
    }
    Ok(())
}

/// Called at the start of `mobiler build` / `dev`: sync and print warnings, never fail.
pub fn sync_for_build(root: &Path) {
    match sync(root) {
        Ok(r) => {
            for w in r.warnings {
                eprintln!("warning: exact alarms: {w}");
            }
        }
        Err(e) => eprintln!("warning: exact alarms: {e:#} — not synced"),
    }
}

#[cfg(test)]
mod test {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};

    static COUNTER: AtomicUsize = AtomicUsize::new(0);

    const PERMISSION: &str = "android:name=\"android.permission.SCHEDULE_EXACT_ALARM\"";

    fn template() -> String {
        crate::upgrade::TEMPLATES
            .get_file(ANDROID_MANIFEST)
            .unwrap()
            .contents_utf8()
            .unwrap()
            .replace("{{PACKAGE}}", "dev.test.exact")
            .replace("{{NAME}}", "Exact")
    }

    /// An app made from the template; `plugin` adds the notifications plugin's re-arm receiver.
    fn app(toml: Option<&str>, plugin: bool) -> std::path::PathBuf {
        let n = COUNTER.fetch_add(1, Ordering::SeqCst);
        let root = std::env::temp_dir().join(format!("mob_exact_test_{}_{n}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        let path = root.join(ANDROID_MANIFEST);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        let mut text = template();
        if plugin {
            text = text.replace(
                "        <!-- mobiler:manifest-application",
                "        <receiver android:name=\".NotificationRearmReceiver\" android:exported=\"true\"/>\n        <!-- mobiler:manifest-application",
            );
        }
        fs::write(&path, text).unwrap();
        if let Some(t) = toml {
            fs::write(root.join("mobiler.toml"), t).unwrap();
        }
        root
    }

    fn manifest(root: &Path) -> String {
        fs::read_to_string(root.join(ANDROID_MANIFEST)).unwrap()
    }

    /// `text` with every `<!-- … -->` removed.
    fn live(text: &str) -> String {
        let mut out = String::new();
        let mut rest = text;
        while let Some(s) = rest.find("<!--") {
            out.push_str(&rest[..s]);
            rest = &rest[s + 4 + rest[s + 4..].find("-->").unwrap() + 3..];
        }
        out + rest
    }

    #[test]
    fn the_template_ships_exact_alarms_off() {
        let t = template();
        assert!(!live(&t).contains("SCHEDULE_EXACT_ALARM"), "the permission is off by default");
        let b = t.find(XML_BEGIN).expect("begin marker");
        let e = t.find(XML_END).expect("end marker");
        assert!(
            t[b..e].contains("<!-- off: <uses-permission android:name=\"android.permission.SCHEDULE_EXACT_ALARM\" /> -->"),
            "the switched-off line is in the block"
        );
        assert!(!t.contains("USE_EXACT_ALARM"), "USE_EXACT_ALARM is never offered");
    }

    #[test]
    fn on_declares_the_permission_and_off_restores_the_template() {
        let root = app(Some("[notifications]\nexact_alarms = true\n"), true);
        let before = manifest(&root);
        let r = sync(&root).unwrap();
        assert_eq!(r.written, vec![ANDROID_MANIFEST], "{r:?}");
        assert!(r.warnings.is_empty(), "{r:?}");
        assert_eq!(live(&manifest(&root)).matches(PERMISSION).count(), 1);
        assert!(sync(&root).unwrap().written.is_empty(), "a second sync writes nothing");
        fs::write(root.join("mobiler.toml"), "[notifications]\nexact_alarms = false\n").unwrap();
        sync(&root).unwrap();
        assert_eq!(manifest(&root), before, "off restores the template exactly");
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn an_unknown_key_refuses_and_writes_nothing() {
        let root = app(Some("[notifications]\nexact = true\n"), true);
        let before = manifest(&root);
        let r = sync(&root).unwrap();
        assert!(r.failed && r.written.is_empty(), "{r:?}");
        assert!(r.warnings[0].contains("mobiler.toml [notifications]"), "{r:?}");
        assert_eq!(manifest(&root), before);
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn missing_markers_refuse_and_write_nothing() {
        let root = app(Some("[notifications]\nexact_alarms = true\n"), true);
        let old: String = manifest(&root).lines().filter(|l| !l.contains("exact-alarms") && !l.contains("SCHEDULE_EXACT_ALARM")).map(|l| format!("{l}\n")).collect();
        fs::write(root.join(ANDROID_MANIFEST), &old).unwrap();
        let r = sync(&root).unwrap();
        assert!(r.failed && r.written.is_empty(), "{r:?}");
        assert!(r.warnings[0].contains("mobiler upgrade --apply"), "{r:?}");
        assert_eq!(manifest(&root), old);
        // Off: an app without the markers has no permission to remove; nothing to say.
        fs::write(root.join("mobiler.toml"), "[notifications]\nexact_alarms = false\n").unwrap();
        let r = sync(&root).unwrap();
        assert!(!r.failed && r.warnings.is_empty() && r.written.is_empty(), "{r:?}");
        assert_eq!(manifest(&root), old);
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn on_without_the_plugin_warns_but_writes() {
        let root = app(Some("[notifications]\nexact_alarms = true\n"), false);
        let r = sync(&root).unwrap();
        assert_eq!(r.written, vec![ANDROID_MANIFEST], "{r:?}");
        assert_eq!(r.warnings.len(), 1, "{r:?}");
        assert!(r.warnings[0].contains("notifications plugin is not installed"), "{r:?}");
        let _ = fs::remove_dir_all(&root);
    }

    /// `mobiler upgrade` 3-way merges the manifest. An app from before the markers whose manifest got plugin
    /// permissions (`plugin add` inserts them right above `mobiler:permissions`) must take the new block without
    /// a conflict: placed above the anchor, every such app (the notifications plugin's own users first) got one.
    #[test]
    fn an_app_with_plugin_permissions_takes_the_block_without_a_conflict() {
        let new = template();
        let start = new.find("\n    <!-- Exact reminder timing").expect("block comment");
        let end = new.find(XML_END).expect("end marker") + XML_END.len() + 1;
        let base = format!("{}{}", &new[..start], &new[end..]);
        assert!(!base.contains("exact-alarms"), "the pre-0.77 template has no block");
        let anchor = "    <!-- mobiler:permissions";
        let perms = "    <uses-permission android:name=\"android.permission.POST_NOTIFICATIONS\" />\n    <uses-permission android:name=\"android.permission.RECEIVE_BOOT_COMPLETED\" />\n";
        let app = base.replacen(anchor, &format!("{perms}{anchor}"), 1);
        let merged = diffy::merge(&base, &app, &new).expect("merges without a conflict");
        assert!(merged.contains(perms) && merged.contains(XML_BEGIN), "both the app's permissions and the block land");
    }

    #[test]
    fn no_android_shell_is_left_alone() {
        let n = COUNTER.fetch_add(1, Ordering::SeqCst);
        let root = std::env::temp_dir().join(format!("mob_exact_noandroid_{}_{n}", std::process::id()));
        fs::create_dir_all(&root).unwrap();
        fs::write(root.join("mobiler.toml"), "[notifications]\nexact_alarms = true\n").unwrap();
        let r = sync(&root).unwrap();
        assert!(!r.failed && r.written.is_empty() && r.warnings.is_empty(), "{r:?}");
        let _ = fs::remove_dir_all(&root);
    }
}
