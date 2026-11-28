#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    normalize_locale_for_xkb();
    // Keep the guard alive for the whole process: dropping it flushes queued events.
    let _sentry = init_sentry();
    yt_plucker_lib::run();
}

/// winit asks xkbcommon for a Compose table using LC_ALL / LC_CTYPE / LANG. Ubuntu often
/// carries `en_NG` without the matching Compose file, which prints a scary error on every
/// launch (dead keys only — never a crash). Fall back only for that locale, so anyone with
/// a working Compose file keeps their own input method.
fn normalize_locale_for_xkb() {
    let locale = std::env::var("LC_ALL")
        .or_else(|_| std::env::var("LC_CTYPE"))
        .or_else(|_| std::env::var("LANG"))
        .unwrap_or_default();
    let lower = locale.to_ascii_lowercase();
    if lower == "en_ng" || lower.starts_with("en_ng.") {
        std::env::set_var("LC_ALL", "C.UTF-8");
    }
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
    // ClientOptions is non-exhaustive: build it through the builder, never a struct literal.
    // The builder parses the DSN itself, so pass the string as-is.
    let options = sentry::ClientOptions::new()
        .dsn(dsn.as_str())
        .release(env!("CARGO_PKG_VERSION").to_owned())
        .environment(
            (if cfg!(debug_assertions) { "debug" } else { "release" }).to_owned(),
        )
        // Cookies and video URLs are user data; the native SDK must not attach them.
        .send_default_pii(false);
    Some(sentry::init(options))
}
