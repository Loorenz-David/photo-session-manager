//! Shared by the suite's guide fixtures (master plan sheet §4.6).
use psm_core::{
    domain::dimension_guide::DrawnAt, services::dimension_guide::DimensionGuideService,
};
use psm_testkit::TestApp;

/// `horizontal` × `vertical` as the attribute keys of a view's size (08D §32B point 1).
pub(crate) fn drawn_at(horizontal: &[&str], vertical: &[&str]) -> DrawnAt {
    let keys = |keys: &[&str]| keys.iter().map(|k| (*k).to_owned()).collect();
    DrawnAt {
        horizontal: keys(horizontal),
        vertical: keys(vertical),
    }
}

/// DS6: the size of a set's view (added by the set, or the set's own size of an Original view).
pub(crate) fn confirm_in_set(
    a: &TestApp,
    set: i64,
    view: i64,
    horizontal: &[&str],
    vertical: &[&str],
) {
    DimensionGuideService::new(a.store())
        .set_view_drawn_at_set(set, view, Some(drawn_at(horizontal, vertical)))
        .unwrap();
}

/// DS6: the view's size confirmed on the Original: a view without it is not set up and waits.
pub(crate) fn confirm(a: &TestApp, view: i64, horizontal: &[&str], vertical: &[&str]) {
    DimensionGuideService::new(a.store())
        .view_drawn_at_set(view, Some(drawn_at(horizontal, vertical)))
        .unwrap();
}
