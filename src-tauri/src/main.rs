#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    normalize_locale_for_xkb();
    // Keep the guard alive for the whole process: dropping it flushes queued events.
    let _sentry = init_sentry();
    yt_plucker_lib::run()
}

/// winit/GTK ask xkbcommon for a Compose table using LC_ALL / LC_CTYPE / LANG. Ubuntu
/// often carries `en_NG` without the matching Compose file, which prints a scary error
/// on every launch. Fall back only for that locale so other input methods are untouched.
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

/// Initialise Sentry for the stable Tauri app. The DSN is baked in at build time from
/// the repository's `SENTRY_DSN` secret, or supplied at runtime with `VP_SENTRY_DSN`.
/// No cookies, video URLs or other user data are attached.
fn init_sentry() -> Option<sentry::ClientInitGuard> {
    let dsn = option_env!("SENTRY_DSN")
        .map(str::to_owned)
        .or_else(|| std::env::var("VP_SENTRY_DSN").ok())?;
    if !valid_dsn(&dsn) {
        return None;
    }
    let options = sentry::ClientOptions::new()
        .dsn(dsn.as_str())
        .release(env!("CARGO_PKG_VERSION").to_owned())
        .environment((if cfg!(debug_assertions) { "debug" } else { "release" }).to_owned())
        .send_default_pii(false);
    let guard = sentry::init(options);
    sentry::configure_scope(|scope| scope.set_tag("app_variant", "tauri"));
    Some(guard)
}

/// `ClientOptions::dsn()` panics on malformed input. Validate first so a bad
/// build-time DSN disables telemetry instead of taking down the whole app.
fn valid_dsn(dsn: &str) -> bool {
    if dsn.is_empty() {
        return false;
    }
    match dsn.parse::<sentry::types::Dsn>() {
        Ok(_) => true,
        Err(err) => {
            eprintln!("Sentry disabled: invalid DSN ({err})");
            false
        }
    }
}

#[cfg(test)]
mod tests {
    use super::valid_dsn;

    #[test]
    fn malformed_dsn_is_rejected_without_panicking() {
        for bad in [
            "not a url",
            "https://example.com/1", // no public key
            "ftp://key@example.com/1", // wrong scheme
        ] {
            assert!(!valid_dsn(bad), "expected {bad:?} to be rejected");
        }
    }

    #[test]
    fn well_formed_dsn_is_accepted() {
        assert!(valid_dsn("https://public@example.com/1"));
    }
}
