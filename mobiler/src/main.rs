use clap::{Parser, Subcommand};

mod assets;
mod build;
mod deep_links;
mod dev;
mod fonts;
mod fsguard;
mod icon;
mod exact_alarms;
mod local_network;
mod lockcheck;
mod display_name;
mod doctor;
mod new;
mod plugin;
mod splash;
mod templating;
mod upgrade;
mod watch;

#[derive(Parser)]
#[command(name = "mobiler", version, about = "Rust + Compose mobile framework CLI")]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Check that this host has everything needed to build Mobiler apps.
    Doctor,
    /// Scaffold a new Mobiler project.
    New {
        /// Project name (becomes the directory and Gradle root name).
        name: String,
        /// Android application/package id. Defaults to `dev.mobiler.<name>`.
        #[arg(long)]
        package: Option<String>,
        /// Write a `CLAUDE.md` agent guide so a coding agent (e.g. Claude Code) builds
        /// idiomatically. Bare `--agentic` = the generic primer; or pick a flavor:
        /// `shared-ui` (same UI on mobile + web) or `api` (reusable core + JSON API).
        #[arg(long, value_enum, num_args = 0..=1, default_missing_value = "generic")]
        agentic: Option<new::AgenticGuide>,
        /// The name users see (launcher label, system dialogs), e.g. "Appointments Admin".
        /// Defaults to the PascalCase project name. Change it later with `mobiler display-name`.
        #[arg(long)]
        display_name: Option<String>,
    },
    /// Build the Mobiler project, install, and launch (default: all three).
    Dev {
        /// Build only — don't install on a device.
        #[arg(long)]
        no_install: bool,
        /// Build (and install if applicable) but don't launch the activity.
        #[arg(long)]
        no_run: bool,
        /// Which connected device to install on (adb serial). Defaults to ANDROID_SERIAL, then the
        /// only connected device; with several connected, the error lists them.
        #[arg(long, value_name = "SERIAL")]
        device: Option<String>,
    },
    /// Watch shared/ and Android/ for changes; rebuild + reinstall + relaunch on each change.
    Watch {
        /// Build only on each change — don't install on a device.
        #[arg(long)]
        no_install: bool,
        /// Build (and install if applicable) but don't launch the activity.
        #[arg(long)]
        no_run: bool,
        /// Which connected device to install on (adb serial). Defaults to ANDROID_SERIAL, then the
        /// only connected device; with several connected, the error lists them.
        #[arg(long, value_name = "SERIAL")]
        device: Option<String>,
    },
    /// Build the native artifact only (no install/launch) — the cloud-buildable unit.
    Build {
        /// Target platform.
        #[arg(value_enum, default_value = "android")]
        platform: build::Platform,
    },
    /// Custom fonts from `mobiler.toml` `[fonts]` (synced automatically by build/dev/watch).
    Fonts {
        #[command(subcommand)]
        cmd: FontsCmd,
    },
    /// The launch screen from `mobiler.toml` `[splash]` (synced automatically by build/dev/watch).
    Splash {
        #[command(subcommand)]
        cmd: SplashCmd,
    },
    /// The launcher icon from `mobiler.toml` `[icon]` (synced automatically by build/dev/watch).
    Icon {
        #[command(subcommand)]
        cmd: IconCmd,
    },
    /// Bundled files from `mobiler.toml` `[assets]`, shown with `asset:<path>` (synced automatically by build/dev/watch).
    Assets {
        #[command(subcommand)]
        cmd: AssetsCmd,
    },
    /// Deep-link registration from `mobiler.toml` `[deep_links]` (synced automatically by build/dev/watch).
    DeepLinks {
        #[command(subcommand)]
        cmd: DeepLinksCmd,
    },
    /// Android exact reminder alarms from `mobiler.toml` `[notifications] exact_alarms` (synced automatically by build/dev).
    ExactAlarms {
        #[command(subcommand)]
        cmd: ExactAlarmsCmd,
    },
    /// iOS local-network loads from `mobiler.toml` `[ios] local_network` (synced automatically by build/dev).
    LocalNetwork {
        #[command(subcommand)]
        cmd: LocalNetworkCmd,
    },
    /// Manage plugins (add a capability package to this app).
    Plugin {
        #[command(subcommand)]
        cmd: plugin::PluginCmd,
    },
    /// Show or set the user-visible app name (Android app_name + iOS CFBundleDisplayName).
    /// Project identifiers (Gradle root, Xcode target, theme) are left unchanged.
    DisplayName {
        /// The new display name. Omit to print the current one.
        name: Option<String>,
    },
    /// Update this app's generic native shells + `mobiler-core` dep to the CLI's templates.
    /// Without `--apply` nothing the build reads changes: merges and new files are offered as `<file>.mobiler-new`
    /// (Android resources under `.mobiler/new/`) and the dep bump is reported. `--apply` writes them in place (saving
    /// the old file under `.mobiler/backup/`) and bumps the dep. Every run lists what still waits for review
    /// (`.mobiler/pending/`). Never touches your Rust app code; never applies a conflict.
    Upgrade {
        /// Overwrite changed shell files in place instead of writing `.mobiler-new` (the
        /// old version of each is saved under `.mobiler/backup/` first).
        #[arg(long)]
        apply: bool,
        /// Mark a file waiting for review as dealt with: a conflict you resolved, or an offered change to a
        /// file you have that you decided not to take (your version stays). Its review stops and the next upgrade merges only
        /// newer changes. Repeatable; checked before any is applied.
        #[arg(long, value_name = "FILE")]
        resolved: Vec<String>,
    },
}

#[derive(Subcommand)]
enum IconCmd {
    /// Write `[icon]` (launcher icon from one foreground PNG and a background colour) into the Android, iOS and
    /// web shells (idempotent).
    Sync,
}

#[derive(Subcommand)]
enum SplashCmd {
    /// Write `[splash]` (background colours, logo) into the Android, iOS and web shells (idempotent).
    Sync,
}

#[derive(Subcommand)]
enum AssetsCmd {
    /// Set the Android, iOS and web shells up to bundle the `[assets] dir` folder (idempotent).
    Sync,
}

#[derive(Subcommand)]
enum ExactAlarmsCmd {
    /// Switch Android's SCHEDULE_EXACT_ALARM line on or off per `[notifications] exact_alarms` (idempotent).
    Sync,
}

#[derive(Subcommand)]
enum LocalNetworkCmd {
    /// Switch iOS's NSAllowsLocalNetworking on or off per `[ios] local_network` (idempotent).
    Sync,
}

#[derive(Subcommand)]
enum DeepLinksCmd {
    /// Switch the Android intent filter and the iOS URL type on or off per `[deep_links] enabled` (idempotent).
    Sync,
}

#[derive(Subcommand)]
enum FontsCmd {
    /// Copy the `[fonts]` files into the Android, iOS and web shells (idempotent).
    Sync,
}

fn main() -> std::process::ExitCode {
    let cli = Cli::parse();
    match cli.command {
        Command::Doctor => doctor::run(),
        Command::New { name, package, agentic, display_name } => match new::run(&name, package.as_deref(), agentic, display_name.as_deref()) {
            Ok(()) => std::process::ExitCode::SUCCESS,
            Err(e) => {
                eprintln!("error: {e:#}");
                std::process::ExitCode::FAILURE
            }
        },
        Command::Dev { no_install, no_run, device } => match dev::run(no_install, no_run, device.as_deref()) {
            Ok(()) => std::process::ExitCode::SUCCESS,
            Err(e) => {
                eprintln!("error: {e:#}");
                std::process::ExitCode::FAILURE
            }
        },
        Command::Watch { no_install, no_run, device } => match watch::run(no_install, no_run, device.as_deref()) {
            Ok(()) => std::process::ExitCode::SUCCESS,
            Err(e) => {
                eprintln!("error: {e:#}");
                std::process::ExitCode::FAILURE
            }
        },
        Command::Build { platform } => match build::run(platform) {
            Ok(()) => std::process::ExitCode::SUCCESS,
            Err(e) => {
                eprintln!("error: {e:#}");
                std::process::ExitCode::FAILURE
            }
        },
        Command::Splash { cmd: SplashCmd::Sync } => match splash::run_sync_cli() {
            Ok(()) => std::process::ExitCode::SUCCESS,
            Err(e) => {
                eprintln!("error: {e:#}");
                std::process::ExitCode::FAILURE
            }
        },
        Command::Icon { cmd: IconCmd::Sync } => match icon::run_sync_cli() {
            Ok(()) => std::process::ExitCode::SUCCESS,
            Err(e) => {
                eprintln!("error: {e:#}");
                std::process::ExitCode::FAILURE
            }
        },
        Command::Assets { cmd: AssetsCmd::Sync } => match assets::run_sync_cli() {
            Ok(()) => std::process::ExitCode::SUCCESS,
            Err(e) => {
                eprintln!("error: {e:#}");
                std::process::ExitCode::FAILURE
            }
        },
        Command::ExactAlarms { cmd: ExactAlarmsCmd::Sync } => match exact_alarms::run_sync_cli() {
            Ok(()) => std::process::ExitCode::SUCCESS,
            Err(e) => {
                eprintln!("error: {e:#}");
                std::process::ExitCode::FAILURE
            }
        },
        Command::LocalNetwork { cmd: LocalNetworkCmd::Sync } => match local_network::run_sync_cli() {
            Ok(()) => std::process::ExitCode::SUCCESS,
            Err(e) => {
                eprintln!("error: {e:#}");
                std::process::ExitCode::FAILURE
            }
        },
        Command::DeepLinks { cmd: DeepLinksCmd::Sync } => match deep_links::run_sync_cli() {
            Ok(()) => std::process::ExitCode::SUCCESS,
            Err(e) => {
                eprintln!("error: {e:#}");
                std::process::ExitCode::FAILURE
            }
        },
        Command::Fonts { cmd: FontsCmd::Sync } => match fonts::run_sync_cli() {
            Ok(()) => std::process::ExitCode::SUCCESS,
            Err(e) => {
                eprintln!("error: {e:#}");
                std::process::ExitCode::FAILURE
            }
        },
        Command::Plugin { cmd } => match plugin::run(cmd) {
            Ok(()) => std::process::ExitCode::SUCCESS,
            Err(e) => {
                eprintln!("error: {e:#}");
                std::process::ExitCode::FAILURE
            }
        },
        Command::DisplayName { name } => match display_name::run(name.as_deref()) {
            Ok(()) => std::process::ExitCode::SUCCESS,
            Err(e) => {
                eprintln!("error: {e:#}");
                std::process::ExitCode::FAILURE
            }
        },
        Command::Upgrade { apply, resolved } => match upgrade::run(apply, &resolved) {
            Ok(()) => std::process::ExitCode::SUCCESS,
            Err(e) => {
                eprintln!("error: {e:#}");
                std::process::ExitCode::FAILURE
            }
        },
    }
}
