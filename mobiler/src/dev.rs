use anyhow::{Context, Result, bail};
use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::time::Instant;

pub fn run(no_install: bool, no_run: bool, device: Option<&str>) -> Result<()> {
    let project = Project::detect()?;
    let java_home = resolve_java_home();

    println!("Mobiler dev");
    println!("  Project:   {}", project.root.display());
    if let Some(jh) = &java_home {
        println!("  JAVA_HOME: {jh}");
    }
    println!();

    pipeline(&project, java_home.as_deref(), no_install, no_run, device)
}

/// Run the full build pipeline. Reusable by `watch` between rebuilds.
pub fn pipeline(
    project: &Project,
    java_home: Option<&str>,
    no_install: bool,
    no_run: bool,
    device: Option<&str>,
) -> Result<()> {
    // Custom fonts (`mobiler.toml` [fonts]) into the shells first — warnings only, never fails.
    crate::fonts::sync_for_build(&project.root);
    crate::splash::sync_for_build(&project.root);
    crate::icon::sync_for_build(&project.root);
    crate::assets::sync_for_build(&project.root);
    crate::deep_links::sync_for_build(&project.root);
    crate::local_network::sync_for_build(&project.root);
    crate::exact_alarms::sync_for_build(&project.root);
    stage("Building Rust core (shared, uniffi)", || {
        run_capture(
            Command::new("cargo")
                .args(["build", "-p", "shared", "--features", "uniffi"])
                .current_dir(&project.root),
        )
    })
    .map_err(|e| with_lock_hint(e, &project.root))?;

    stage("Generating Kotlin types + uniffi bindings", || {
        let _ = fs::remove_dir_all(project.root.join("Android/generated"));
        run_capture(
            Command::new("cargo")
                .args([
                    "run", "-p", "shared", "--bin", "codegen",
                    "--features", "codegen,facet_typegen",
                    "--", "--language", "kotlin",
                    "--output-dir", "Android/generated",
                ])
                .current_dir(&project.root),
        )
    })
    .map_err(|e| with_lock_hint(e, &project.root))?;

    // Pick the device first, so the APK carries only its Rust target (one cargo cross-build per
    // edit-run instead of two). No device, or --no-install: gradle's default (arm64 + x86_64).
    let (adb, serial, device_target) = pick_device(no_install, device)?;
    let target_dir = cargo_target_dir(&project.root)?;

    let gradle_started = std::time::SystemTime::now();
    stage("Building Android APK (gradle :app:assembleDebug)", || {
        let mut cmd = Command::new(project.root.join("Android/gradlew"));
        cmd.args(["-p", "Android", "--no-daemon", ":app:assembleDebug"])
            // cargo and the rust-android plugin both honour CARGO_TARGET_DIR over cargo's config,
            // so pinning it to cargo's own answer makes the plugin copy what cargo just built,
            // even with a `build.target-dir` in cargo's config and an un-upgraded shell.
            .env("CARGO_TARGET_DIR", &target_dir)
            .current_dir(&project.root);
        if let Some(t) = device_target {
            cmd.arg(format!("-PmobilerRustTargets={t}"));
        }
        if let Some(jh) = java_home {
            cmd.env("JAVA_HOME", jh);
        }
        let out = run_capture(&mut cmd)?;
        // Gradle sometimes exits 0 even when a sub-task printed BUILD FAILED.
        // Parse stdout to be sure.
        let combined = format!(
            "{}\n{}",
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr)
        );
        if !combined.contains("BUILD SUCCESSFUL") {
            bail!(
                "gradle did not report BUILD SUCCESSFUL\n--- last lines ---\n{}",
                tail(&combined, 30)
            );
        }
        Ok(out)
    })?;

    let apk = project.root.join("Android/app/build/outputs/apk/debug/app-debug.apk");
    if !apk.exists() {
        bail!("expected APK at {} but it was not produced", apk.display());
    }
    check_packaged_core(project, &target_dir, gradle_started)?;
    println!("  APK: {}", apk.display());
    // The id comes from what gradle built, never from a literal in build.gradle.kts: an app may
    // compute it (a store id per backend) or add a suffix.
    let application_id = built_application_id(&apk);
    match &application_id {
        Ok(id) => println!("  App id:    {id}"),
        // A build alone doesn't need the id; installing and launching do.
        Err(e) if no_install => eprintln!("  warning: could not read the application id: {e:#}"),
        Err(_) => {}
    }

    if no_install {
        return Ok(());
    }

    let Some(adb) = adb else {
        bail!("adb not found. Install the Android SDK platform-tools, or run with --no-install.");
    };
    let Some(serial) = serial else {
        println!();
        println!(
            "No Android device connected. Skipping install + launch.\n  \
             Boot the emulator first: emulator -avd <name>"
        );
        return Ok(());
    };
    println!("  Device:    {serial}");
    let application_id = application_id?;

    stage("Installing APK on device", || {
        run_capture(Command::new(&adb).args(["-s", &serial, "install", "-r"]).arg(&apk))
    })?;

    if no_run {
        return Ok(());
    }

    // Ask the device for the launcher activity instead of assuming `<id>/.MainActivity`: the
    // short form expands against the application id, but the class lives in the `namespace`
    // package, and the two differ once an app computes its id.
    let resolved = run_capture(Command::new(&adb).args([
        "-s", &serial, "shell", "cmd", "package", "resolve-activity", "--brief",
        "-a", "android.intent.action.MAIN", "-c", "android.intent.category.LAUNCHER",
        &application_id,
    ]));
    // A device whose `cmd package` misbehaves still gets the MainActivity fallback below.
    let resolved = resolved.map_or_else(|e| format!("{e:#}"), |out| String::from_utf8_lossy(&out.stdout).into_owned());
    // When the package has two launcher entries (LeakCanary's debug "Leaks" alias, an app's own
    // alias), the device answers with the system chooser; fall back to our MainActivity, whose
    // package is the one its source file lives in.
    let component = if let Some(c) = launcher_component(&resolved, &application_id) {
        c
    } else {
        let package = crate::templating::Subs::from_app_root(&project.root)
            .map(|subs| subs.package)
            .with_context(|| {
                format!(
                    "the device found no single launcher activity for {application_id} \
                     (resolve-activity said: {:?})",
                    resolved.trim()
                )
            })?;
        format!("{application_id}/{package}.MainActivity")
    };
    // `adb shell` hands its arguments to the device's shell as one line: quote the component
    // (a nested class has a `$`), after checking it holds nothing a quote can't carry.
    if !component.chars().all(|c| c.is_ascii_alphanumeric() || "._$/".contains(c)) {
        bail!("refusing to launch an unexpected component name {component:?}");
    }
    stage(&format!("Launching {component}"), || {
        run_capture(Command::new(&adb).args(["-s", &serial, "shell", "am", "start", "-n", &format!("'{component}'")]))
    })?;

    Ok(())
}

// -------------------- project detection --------------------

pub struct Project {
    pub root: PathBuf,
}

impl Project {
    pub fn detect() -> Result<Self> {
        let start = env::current_dir().context("could not read current directory")?;
        let root = walk_up_for_project_root(&start).ok_or_else(|| {
            anyhow::anyhow!(
                "could not find a Mobiler project root above {} \
                 (looked for a workspace Cargo.toml + an Android/ directory)",
                start.display()
            )
        })?;
        Ok(Self { root })
    }
}

pub fn walk_up_for_project_root(start: &Path) -> Option<PathBuf> {
    let mut cur = Some(start.to_path_buf());
    while let Some(p) = cur {
        if looks_like_project_root(&p) {
            return Some(p);
        }
        cur = p.parent().map(Path::to_path_buf);
    }
    None
}

fn looks_like_project_root(p: &Path) -> bool {
    p.join("Cargo.toml").is_file()
        && p.join("Android").is_dir()
        && p.join("shared").is_dir()
}

/// The application id gradle actually built, from the `output-metadata.json` it writes next to
/// the APK on every assemble.
fn built_application_id(apk: &Path) -> Result<String> {
    let path = apk.with_file_name("output-metadata.json");
    let text = fs::read_to_string(&path)
        .with_context(|| format!("reading {} (gradle writes it next to the APK)", path.display()))?;
    application_id_from_metadata(&text).with_context(|| format!("in {}", path.display()))
}

fn application_id_from_metadata(text: &str) -> Result<String> {
    let json: serde_json::Value = serde_json::from_str(text).context("not valid JSON")?;
    match json.get("applicationId").and_then(|v| v.as_str()).map(str::trim) {
        Some(id) if is_package_name(id) => Ok(id.to_string()),
        Some(id) if !id.is_empty() => bail!("{id:?} is not a valid Android application id"),
        _ => bail!("no \"applicationId\" in the build output metadata"),
    }
}

/// Android's package-name grammar: two or more dot-separated segments, each a letter followed by
/// letters, digits or `_`. (It also keeps the id safe to pass through `adb shell`.)
fn is_package_name(id: &str) -> bool {
    let segments: Vec<&str> = id.split('.').collect();
    segments.len() >= 2
        && segments.iter().all(|seg| {
            let mut chars = seg.chars();
            chars.next().is_some_and(|c| c.is_ascii_alphabetic())
                && chars.all(|c| c.is_ascii_alphanumeric() || c == '_')
        })
}

/// The `pkg/Class` component from `cmd package resolve-activity --brief` (its last line), when
/// it is one of this package's activities. `None` when nothing resolved ("No activity found") or
/// the device answered with the system chooser (several launcher entries).
fn launcher_component(output: &str, application_id: &str) -> Option<String> {
    let last = output.lines().map(str::trim).filter(|l| !l.is_empty()).next_back()?;
    match last.split_once('/') {
        Some((pkg, class)) if pkg == application_id && !class.is_empty() && !last.contains(' ') => {
            Some(last.to_string())
        }
        _ => None,
    }
}

// -------------------- env detection --------------------

pub fn resolve_java_home() -> Option<String> {
    // Prefer existing JAVA_HOME if it has a javac.
    if let Ok(jh) = env::var("JAVA_HOME") {
        if Path::new(&jh).join("bin/javac").exists() {
            return Some(jh);
        }
    }
    // If `javac` is on PATH and resolves to a JDK we can detect, use that.
    if let Ok(javac) = which::which("javac") {
        if let Some(jh) = javac.parent().and_then(Path::parent) {
            if jh.join("bin/javac").exists() {
                return Some(jh.display().to_string());
            }
        }
    }
    // Fall back to Android Studio's bundled JBR (the JDK we found via doctor).
    let candidates = [
        "/snap/android-studio/current/jbr",
        "/opt/android-studio/jbr",
    ];
    candidates
        .iter()
        .find(|p| Path::new(p).join("bin/javac").exists())
        .map(|s| (*s).to_string())
}

fn locate_adb() -> Result<PathBuf> {
    if let Ok(home) = env::var("ANDROID_HOME") {
        let p = Path::new(&home).join("platform-tools/adb");
        if p.exists() {
            return Ok(p);
        }
    }
    which::which("adb").context("`adb` not found (set ANDROID_HOME or put platform-tools on PATH)")
}

/// Which connected device to install on: an explicit `--device`, else `ANDROID_SERIAL`, else the
/// only one connected. With several connected and no choice made, the error lists the serials so
/// you can pick one. `Ok(None)` means nothing is connected (the caller skips install + launch).
fn select_device(
    explicit: Option<&str>,
    env_serial: Option<&str>,
    connected: &[String],
) -> Result<Option<String>> {
    if let Some(want) = explicit.or(env_serial) {
        if connected.iter().any(|d| d == want) {
            return Ok(Some(want.to_string()));
        }
        let source = if explicit.is_some() { "--device" } else { "ANDROID_SERIAL" };
        bail!(
            "{source} is `{want}`, which isn't connected. Connected: {}",
            if connected.is_empty() { "none".to_string() } else { connected.join(", ") }
        );
    }
    match connected {
        [] => Ok(None),
        [only] => Ok(Some(only.clone())),
        many => bail!(
            "{} devices connected: {}. Pick one with `--device <serial>` or ANDROID_SERIAL.",
            many.len(),
            many.join(", ")
        ),
    }
}

fn adb_devices(adb: &Path) -> Result<Vec<String>> {
    let out = Command::new(adb).arg("devices").output()?;
    if !out.status.success() {
        bail!("`adb devices` failed");
    }
    let text = String::from_utf8_lossy(&out.stdout);
    let mut result = Vec::new();
    for line in text.lines().skip(1) {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        if let Some(serial) = line.split_whitespace().next() {
            if line.contains("\tdevice") {
                result.push(serial.to_string());
            }
        }
    }
    Ok(result)
}

// -------------------- helpers --------------------

/// Fail if the APK's Rust core isn't what cargo just built.
fn check_packaged_core(project: &Project, target_dir: &Path, gradle_started: std::time::SystemTime) -> Result<()> {
    let packaged = project.root.join("Android/shared/build/rustJniLibs/android");
    let stale = stale_libraries(&packaged, target_dir, "debug", gradle_started);
    if !stale.is_empty() {
        bail!(
            "the APK's Rust core doesn't match what cargo just built ({}): gradle packaged a stale \
             libshared.so. Check for a `rust.cargoTargetDir` in Android/local.properties, which \
             overrides cargo's target dir ({}).",
            stale.join(", "),
            target_dir.display()
        );
    }
    Ok(())
}

/// adb, the chosen device's serial, and that device's Rust target. All None with --no-install.
fn pick_device(no_install: bool, device: Option<&str>) -> Result<(Option<PathBuf>, Option<String>, Option<&'static str>)> {
    let adb = if no_install { None } else { locate_adb().ok() };
    let serial = match &adb {
        Some(adb) => {
            let env_serial = env::var("ANDROID_SERIAL").ok();
            select_device(device, env_serial.as_deref(), &adb_devices(adb)?)?
        }
        None => None,
    };
    let target = match (&adb, &serial) {
        (Some(adb), Some(serial)) => device_abi(adb, serial).and_then(|abi| rust_target_for_abi(&abi)),
        _ => None,
    };
    Ok((adb, serial, target))
}

/// cargo's own target directory for this workspace: honours `CARGO_TARGET_DIR` and a
/// `build.target-dir` in cargo's config, which the gradle plugin can't see by itself.
fn cargo_target_dir(root: &Path) -> Result<PathBuf> {
    let out = Command::new("cargo")
        .args(["metadata", "--format-version", "1", "--no-deps"])
        .current_dir(root)
        .output()
        .context("running cargo metadata")?;
    if !out.status.success() {
        bail!("cargo metadata failed: {}", String::from_utf8_lossy(&out.stderr));
    }
    let meta: serde_json::Value = serde_json::from_slice(&out.stdout).context("parsing cargo metadata")?;
    meta["target_directory"]
        .as_str()
        .map(PathBuf::from)
        .context("cargo metadata has no target_directory")
}

/// The device's primary ABI (`arm64-v8a`, `x86_64`, …), or None if adb can't tell.
fn device_abi(adb: &Path, serial: &str) -> Option<String> {
    let out = Command::new(adb).args(["-s", serial, "shell", "getprop", "ro.product.cpu.abi"]).output().ok()?;
    let abi = String::from_utf8_lossy(&out.stdout).trim().to_string();
    (!abi.is_empty()).then_some(abi)
}

/// The rust-android-gradle target name for an Android ABI.
fn rust_target_for_abi(abi: &str) -> Option<&'static str> {
    match abi {
        "arm64-v8a" => Some("arm64"),
        "armeabi-v7a" => Some("arm"),
        "x86_64" => Some("x86_64"),
        "x86" => Some("x86"),
        _ => None,
    }
}

/// The Rust triple cargo builds for an Android ABI directory.
fn triple_for_abi(abi: &str) -> Option<&'static str> {
    match abi {
        "arm64-v8a" => Some("aarch64-linux-android"),
        "armeabi-v7a" => Some("armv7-linux-androideabi"),
        "x86_64" => Some("x86_64-linux-android"),
        "x86" => Some("i686-linux-android"),
        _ => None,
    }
}

/// ABIs whose `libshared.so` gradle wrote this run (under `packaged`, one dir per ABI, modified
/// since `since`) but which differs from what cargo built into `target_dir/<triple>/<profile>/`.
/// A mismatch means gradle copied an old library. The rust-android plugin copies on every build
/// and never cleans the dir, so a folder it didn't touch this run is a leftover (another target, a
/// release build) and is skipped: it isn't in this APK.
fn stale_libraries(packaged: &Path, target_dir: &Path, profile: &str, since: std::time::SystemTime) -> Vec<String> {
    let Ok(dirs) = fs::read_dir(packaged) else { return Vec::new() };
    let mut stale = Vec::new();
    for dir in dirs.flatten() {
        let abi = dir.file_name().to_string_lossy().to_string();
        let lib = dir.path().join("libshared.so");
        let written_now = fs::metadata(&lib).and_then(|m| m.modified()).is_ok_and(|t| t >= since);
        let Some(triple) = triple_for_abi(&abi) else { continue };
        if !written_now {
            continue;
        }
        let built = target_dir.join(triple).join(profile).join("libshared.so");
        match (fs::read(&lib), fs::read(&built)) {
            (Ok(p), Ok(b)) if p == b => {}
            _ => stale.push(abi),
        }
    }
    stale.sort();
    stale
}

/// A failed Rust build in an app that resolves two framework versions says so after the build's
/// own output, where it is read first (ADR-0056).
pub fn with_lock_hint(e: anyhow::Error, root: &Path) -> anyhow::Error {
    match crate::lockcheck::build_hint(root) {
        Some(hint) => anyhow::anyhow!("{e:#}\n\n{hint}"),
        None => e,
    }
}

fn stage<F>(label: &str, run: F) -> Result<()>
where
    F: FnOnce() -> Result<Output>,
{
    let started = Instant::now();
    let result = run();
    let elapsed = started.elapsed();
    match result {
        Ok(_) => {
            println!("[ok]   {label} ({:.1}s)", elapsed.as_secs_f64());
            Ok(())
        }
        Err(e) => {
            println!("[FAIL] {label} ({:.1}s)", elapsed.as_secs_f64());
            Err(e)
        }
    }
}

fn run_capture(cmd: &mut Command) -> Result<Output> {
    let cmd_str = format!("{cmd:?}");
    let out = cmd.output().with_context(|| format!("spawning {cmd_str}"))?;
    if !out.status.success() {
        bail!(
            "command failed (exit {:?})\n--- last lines ---\n{}",
            out.status.code(),
            tail(
                &format!(
                    "{}\n{}",
                    String::from_utf8_lossy(&out.stdout),
                    String::from_utf8_lossy(&out.stderr)
                ),
                30
            )
        );
    }
    Ok(out)
}

fn tail(s: &str, n: usize) -> String {
    let lines: Vec<&str> = s.lines().collect();
    let start = lines.len().saturating_sub(n);
    lines[start..].join("\n")
}

#[cfg(test)]
mod tests {
    #[test]
    fn stale_libraries_checks_what_gradle_wrote_this_run_against_cargos_output() {
        let dir = std::env::temp_dir().join(format!("mobiler-stale-{}", std::process::id()));
        let packaged = dir.join("rustJniLibs/android");
        let target = dir.join("target");
        let put = |path: std::path::PathBuf, bytes: &[u8]| {
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(path, bytes).unwrap();
        };
        // Left over from an earlier build (e.g. a release build): not written this run, so skipped
        // even though cargo's debug output differs.
        put(packaged.join("x86/libshared.so"), b"release");
        put(target.join("i686-linux-android/debug/libshared.so"), b"debug");
        std::thread::sleep(std::time::Duration::from_millis(50));
        let since = std::time::SystemTime::now();
        std::thread::sleep(std::time::Duration::from_millis(50));
        // Written this run: arm64 matches cargo; x86_64 is an old copy.
        put(packaged.join("arm64-v8a/libshared.so"), b"new");
        put(target.join("aarch64-linux-android/debug/libshared.so"), b"new");
        put(packaged.join("x86_64/libshared.so"), b"old");
        put(target.join("x86_64-linux-android/debug/libshared.so"), b"new");
        assert_eq!(super::stale_libraries(&packaged, &target, "debug", since), ["x86_64"]);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn device_abis_map_to_rust_targets() {
        assert_eq!(super::rust_target_for_abi("arm64-v8a"), Some("arm64"));
        assert_eq!(super::rust_target_for_abi("x86_64"), Some("x86_64"));
        assert_eq!(super::rust_target_for_abi("riscv64"), None);
    }

    #[test]
    fn the_application_id_comes_from_the_build_metadata() {
        let meta = r#"{"version":3,"artifactType":{"type":"APK","kind":"Directory"},
            "applicationId":"rs.mojtermin.admin","variantName":"debug","elements":[]}"#;
        assert_eq!(super::application_id_from_metadata(meta).unwrap(), "rs.mojtermin.admin");
        assert!(super::application_id_from_metadata(r#"{"variantName":"debug"}"#).is_err());
        assert!(super::application_id_from_metadata(r#"{"applicationId":""}"#).is_err());
        assert!(super::application_id_from_metadata("not json").is_err());
        assert!(super::application_id_from_metadata(r#"{"applicationId":"com.foo;reboot"}"#).is_err());
        assert!(super::application_id_from_metadata(r#"{"applicationId":"nodots"}"#).is_err());
        assert!(super::application_id_from_metadata(r#"{"applicationId":"com.1foo"}"#).is_err());
        assert_eq!(super::application_id_from_metadata(r#"{"applicationId":"com.foo_bar.debug"}"#).unwrap(), "com.foo_bar.debug");
    }

    #[test]
    fn the_launcher_component_is_whatever_the_device_resolves() {
        // An id that differs from the namespace: the class keeps its own package.
        let out = "priority=0 preferredOrder=0 match=0x108000 specificIndex=-1 isDefault=true\n\
                   rs.mojtermin.admin/si.malimlin.appointments.MainActivity\n";
        assert_eq!(
            super::launcher_component(out, "rs.mojtermin.admin").as_deref(),
            Some("rs.mojtermin.admin/si.malimlin.appointments.MainActivity")
        );
        // Same id and namespace: the device answers with the short form, which am accepts.
        assert_eq!(super::launcher_component("x\r\ncom.foo/.MainActivity\r\n", "com.foo").as_deref(), Some("com.foo/.MainActivity"));
        // Nothing resolved, or the chooser (two launcher entries): the caller falls back.
        assert_eq!(super::launcher_component("No activity found\n", "com.foo"), None);
        assert_eq!(super::launcher_component("android/com.android.internal.app.ResolverActivity", "com.foo"), None);
        assert_eq!(super::launcher_component("", "com.foo"), None);
    }

    use super::select_device;

    fn devices(list: &[&str]) -> Vec<String> {
        list.iter().map(|s| (*s).to_string()).collect()
    }

    #[test]
    fn no_devices_means_nothing_to_install_on() {
        assert_eq!(select_device(None, None, &[]).unwrap(), None);
        // Even an explicit choice can't help when nothing is connected.
        assert!(select_device(Some("emulator-5554"), None, &[]).is_err());
    }

    #[test]
    fn a_single_connected_device_is_used_without_asking() {
        let d = devices(&["emulator-5554"]);
        assert_eq!(select_device(None, None, &d).unwrap().as_deref(), Some("emulator-5554"));
    }

    #[test]
    fn several_devices_need_a_choice_and_the_error_lists_them() {
        let d = devices(&["emulator-5554", "emulator-5556"]);
        let err = select_device(None, None, &d).unwrap_err().to_string();
        assert!(err.contains("emulator-5554") && err.contains("emulator-5556"), "{err}");
        assert!(err.contains("--device"), "{err}");
    }

    #[test]
    fn the_flag_wins_over_the_environment_and_both_beat_the_single_device_rule() {
        let d = devices(&["emulator-5554", "emulator-5556"]);
        assert_eq!(select_device(Some("emulator-5556"), Some("emulator-5554"), &d).unwrap().as_deref(), Some("emulator-5556"));
        assert_eq!(select_device(None, Some("emulator-5554"), &d).unwrap().as_deref(), Some("emulator-5554"));
    }

    #[test]
    fn an_unknown_serial_is_an_error_that_names_what_is_connected() {
        let d = devices(&["emulator-5554"]);
        let err = select_device(Some("emulator-9999"), None, &d).unwrap_err().to_string();
        assert!(err.contains("emulator-9999") && err.contains("emulator-5554"), "{err}");
        // An ANDROID_SERIAL pointing at a device that went away is the same kind of mistake.
        assert!(select_device(None, Some("emulator-9999"), &d).is_err());
    }
}
