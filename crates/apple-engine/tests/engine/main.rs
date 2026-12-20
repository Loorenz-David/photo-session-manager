//! The Apple adapter's tests, one program (master plan native §4.1, §7.4).
//! - `pure`: class A, always run (no framework call).
//! - `frameworks`: class B, Core Image and Vision on images the tests draw; `PSM_APPLE_TESTS=1`.
//! - `real_raw`: class C, a real RAW outside the repository; `PSM_APPLE_TESTS=1` and
//!   `PSM_TEST_RAW=<file>`.
//!
//! An unset gate prints `skipped: …` and the test passes.

mod pure;

#[cfg(target_os = "macos")]
mod frameworks;
#[cfg(target_os = "macos")]
mod real_raw;

use psm_core::domain::develop::{RecipeLayers, ResolvedRecipe};
use psm_core::mechanisms::develop::resolve;
use serde_json::{Value, json};

/// Class B and C: Apple's frameworks may be used.
pub fn apple() -> bool {
    let on = std::env::var("PSM_APPLE_TESTS").is_ok_and(|value| value == "1");
    if !on {
        println!("skipped: PSM_APPLE_TESTS not set");
    }
    on
}

/// Class C: the real RAW named by `PSM_TEST_RAW` (never a file in the repository).
pub fn test_raw() -> Option<std::path::PathBuf> {
    if !apple() {
        return None;
    }
    match std::env::var_os("PSM_TEST_RAW") {
        Some(path) if !path.is_empty() => Some(path.into()),
        _ => {
            println!("skipped: PSM_TEST_RAW not set");
            None
        }
    }
}

/// A resolved recipe whose photo layer holds `controls`; no baseline.
pub fn recipe(controls: &[(&str, Value)]) -> ResolvedRecipe {
    let mut photo = RecipeLayers::default();
    for (control, value) in controls {
        photo.global.insert((*control).to_owned(), value.clone());
    }
    let none = RecipeLayers::default();
    resolve(
        "TEST|CAMERA",
        None,
        [&none, &none, &photo],
        None,
        json!({}),
        String::new(),
    )
}
