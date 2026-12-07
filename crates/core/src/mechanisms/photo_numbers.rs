//! PN1 (corrections master plan §5, changelog A35 (4)): the numbers a session's photos carry in the
//! form, the same numbers the AI is given. MC-5 display order: Main by position, then unreviewed by
//! `captured_at` then id (both numbered `1`…`n` together, as they publish in Main), then Condition by
//! position numbered `C1`…`Cn`; null positions (and null capture times) last, ties by id; deleted
//! photos get no number. The TypeScript twin is `apps/desktop/src/features/form/photoNumbers.ts`.
//! Numbers are computed from the current photos each time; nothing stores one.

use crate::domain::photo::{Classification, Photo};

/// `(photo id, label)` in display order (Main, unreviewed, Condition); deleted photos absent.
pub fn form_labels(photos: &[Photo]) -> Vec<(i64, String)> {
    let key = |value: Option<i64>, id: i64| (value.unwrap_or(i64::MAX), id);
    let mut main: Vec<&Photo> = photos
        .iter()
        .filter(|photo| photo.classification == Classification::Main)
        .collect();
    main.sort_by_key(|photo| key(photo.position, photo.id));
    let mut unreviewed: Vec<&Photo> = photos
        .iter()
        .filter(|photo| photo.classification == Classification::Unreviewed)
        .collect();
    unreviewed.sort_by_key(|photo| key(photo.captured_at, photo.id));
    let mut condition: Vec<&Photo> = photos
        .iter()
        .filter(|photo| photo.classification == Classification::Condition)
        .collect();
    condition.sort_by_key(|photo| key(photo.position, photo.id));
    main.iter()
        .chain(unreviewed.iter())
        .enumerate()
        .map(|(index, photo)| (photo.id, (index + 1).to_string()))
        .chain(
            condition
                .iter()
                .enumerate()
                .map(|(index, photo)| (photo.id, format!("C{}", index + 1))),
        )
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::photo::{Integrity, PhotoSource};

    fn photo(
        id: i64,
        classification: Classification,
        position: Option<i64>,
        captured_at: Option<i64>,
    ) -> Photo {
        Photo {
            id,
            uid: format!("uid-{id}"),
            session_id: 3,
            raw_path: format!("/raw/{id}.ARW"),
            raw_hash: None,
            integrity: Integrity::Ok,
            provider_ref: None,
            original_preview_path: None,
            adjusted_preview_path: None,
            thumbnail_path: None,
            orientation: None,
            classification,
            position,
            captured_at,
            source: PhotoSource::Capture,
            created_at: 0,
        }
    }

    /// Fixture F of the CR3 plan (the same photos as the TypeScript `cr3_c1a` row).
    fn fixture_f() -> Vec<Photo> {
        use Classification::*;
        vec![
            photo(10, Main, Some(2), None),
            photo(11, Main, Some(1), None),
            photo(20, Unreviewed, None, Some(9)),
            photo(21, Unreviewed, None, Some(5)),
            photo(30, Condition, Some(2), None),
            photo(31, Condition, Some(1), None),
            photo(40, Deleted, None, None),
        ]
    }

    #[test]
    fn cr3_c5a_form_labels_follow_the_display_order() {
        let labels: Vec<(i64, String)> = form_labels(&fixture_f());
        let expected: Vec<(i64, String)> = [
            (11, "1"),
            (10, "2"),
            (21, "3"),
            (20, "4"),
            (31, "C1"),
            (30, "C2"),
        ]
        .into_iter()
        .map(|(id, label)| (id, label.to_string()))
        .collect();
        assert_eq!(labels, expected);
    }

    #[test]
    fn cr3_c5a_null_positions_come_last_by_id() {
        use Classification::*;
        let photos = [
            photo(14, Main, Some(1), None),
            photo(12, Main, None, None),
            photo(13, Main, None, None),
        ];
        assert_eq!(
            form_labels(&photos),
            vec![
                (14, "1".to_string()),
                (12, "2".to_string()),
                (13, "3".to_string())
            ]
        );
    }
}
