//! Debug-only deterministic crash seam for transaction boundary tests.
//!
//! The seam is compiled out of effective behavior in release builds: it is
//! gated on `debug_assertions`, so only the test/development binary can exit.

#[cfg(debug_assertions)]
pub(crate) fn crash(stage: String) {
    if std::env::var("PENTAPRO_TX_TEST_CRASH").as_deref() == Ok(stage.as_str()) {
        std::process::exit(70);
    }
}

#[cfg(not(debug_assertions))]
pub(crate) fn crash(_stage: String) {}
