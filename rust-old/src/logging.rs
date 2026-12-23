//! Optional tracing-subscriber setup (`logging` feature).

/// Install a global `tracing` subscriber that writes to stderr, filtered by
/// the `KHANIJ_LOG` environment variable (default `warn`), e.g.
/// `KHANIJ_LOG=khanij=debug`.
///
/// Does nothing if a global subscriber is already installed (by the
/// application or an earlier call), so it never panics.
///
/// # Examples
///
/// ```
/// khanij::logging::init();
/// khanij::logging::init(); // second call is a no-op
/// ```
pub fn init() {
    use tracing_subscriber::EnvFilter;
    let filter = EnvFilter::try_from_env("KHANIJ_LOG").unwrap_or_else(|_| EnvFilter::new("warn"));
    // `try_init` instead of `init`: the latter panics when a subscriber is
    // already set.
    let _ = tracing_subscriber::fmt()
        .with_env_filter(filter)
        .with_writer(std::io::stderr)
        .try_init();
}
