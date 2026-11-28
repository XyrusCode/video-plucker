#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    // Keep the guard alive for the whole process: dropping it flushes queued events.
    let _sentry = init_sentry();
    yt_plucker_lib::run();
}

/// Initialise Sentry for the native app. The DSN is baked in at build time from the
/// `SENTRY_DSN` CI secret (a DSN is a public ingestion URL, not a credential), or can be
/// overridden at runtime with `VP_SENTRY_DSN`. With neither set this is a no-op, so local
/// development and headless snapshot runs never phone home.
fn init_sentry() -> Option<sentry::ClientInitGuard> {
    let dsn = option_env!("SENTRY_DSN")
        .map(str::to_owned)
        .or_else(|| std::env::var("VP_SENTRY_DSN").ok())?;
    if dsn.is_empty() {
        return None;
    }
    let dsn = dsn.parse().ok()?;
    Some(sentry::init(sentry::ClientOptions {
        dsn: Some(dsn),
        release: Some(env!("CARGO_PKG_VERSION").into()),
        environment: Some(
            (if cfg!(debug_assertions) { "debug" } else { "release" }).into(),
        ),
        // Cookies and video URLs are user data; the native SDK must not attach them.
        send_default_pii: false,
        ..Default::default()
    }))
}
