//! Meaning and placement rules shared by guide edits.
use crate::domain::dimension_guide::{GuideLineSpec, LineSide};

pub const HEIGHT_WORDS: [&str; 5] = ["height", "höjd", "höhe", "hauteur", "altura"];

pub fn is_height(key: &str, label: Option<&str>) -> bool {
    let key = key.to_lowercase();
    let label = label.unwrap_or_default().to_lowercase();
    HEIGHT_WORDS
        .iter()
        .any(|word| key.contains(word) || label.contains(word))
}

/// Returns width first, then height, each at most once.
pub fn starting_lines(dimensions: &[(i64, bool)]) -> Vec<(i64, LineSide)> {
    let mut result = Vec::new();
    if let Some((id, _)) = dimensions.iter().find(|(_, height)| !height) {
        result.push((*id, LineSide::Bottom));
    }
    if let Some((id, _)) = dimensions.iter().find(|(_, height)| *height) {
        result.push((*id, LineSide::Right));
    }
    result
}

pub fn next_free_row(lines: &[GuideLineSpec], side: LineSide) -> u32 {
    let mut row = 0;
    while lines
        .iter()
        .any(|line| line.side == side && line.row == row)
    {
        row += 1;
    }
    row
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn ic1_c6d_height_words() {
        for (key, label) in [
            ("custom.HEIGHT_dim", None),
            ("custom.x", Some("Hauteur totale")),
            ("custom.x", Some("Höhe")),
            ("custom.altura", None),
        ] {
            assert!(is_height(key, label));
        }
        for (key, label) in [("custom.width", Some("Width")), ("custom.depth", None)] {
            assert!(!is_height(key, label));
        }
    }
    #[test]
    fn starting_lines_choose_meaning_and_order() {
        assert_eq!(
            starting_lines(&[(1, true), (2, false), (3, false)]),
            [(2, LineSide::Bottom), (1, LineSide::Right)]
        );
        assert_eq!(
            starting_lines(&[(1, true), (2, true)]),
            [(1, LineSide::Right)]
        );
        assert!(starting_lines(&[]).is_empty());
    }
    #[test]
    fn next_free_row_fills_first_hole() {
        let mut a = GuideLineSpec::extent(LineSide::Bottom);
        let mut b = a.clone();
        b.row = 2;
        assert_eq!(next_free_row(&[a.clone(), b], LineSide::Bottom), 1);
        assert_eq!(next_free_row(&[a.clone()], LineSide::Right), 0);
        a.row = 1;
        assert_eq!(next_free_row(&[a], LineSide::Bottom), 0);
    }
}
