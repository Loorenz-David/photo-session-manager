//! UCc·C1–C3 (08D §28.1; PM.1–PM.3): parts matched by name and the side's first word, the count
//! in the question, one span split by the measured lengths.
use crate::common::near;
use psm_illustrate::{
    lines::{PartEnds, Side},
    mask::Mask,
    ports::spots_input_text,
    spots::{PartAnswer, PartsAnswer, PartsQuestion, accept_parts, side_word, split_span},
};

/// A 200 × 200 canvas with a solid block over x 20..=179, y 20..=179.
fn block() -> Mask {
    let mut m = Mask::new(200, 200);
    for y in 20..=179 {
        for x in 20..=179 {
            m.set(x, y, true);
        }
    }
    m
}

fn part(start: (f64, f64), end: (f64, f64)) -> PartAnswer {
    PartAnswer {
        start_x: start.0,
        start_y: start.1,
        end_x: end.0,
        end_y: end.1,
    }
}

fn answer(name: &str, side: &str, found: Vec<PartAnswer>) -> PartsAnswer {
    PartsAnswer {
        name: name.into(),
        side: side.into(),
        found,
    }
}

#[test]
fn ucc_c1a_name_and_side_first_word_match() {
    // Given in right-to-left order, so the sort by x is visible.
    let answers = [answer(
        "Extension",
        "top, left to right",
        vec![
            part((0.55, 0.12), (0.85, 0.12)),
            part((0.15, 0.12), (0.45, 0.12)),
        ],
    )];
    let map = accept_parts(&block(), &answers);
    assert_eq!(map.len(), 1);
    let parts = &map[&("extension".to_string(), "top".to_string())];
    assert_eq!(
        parts,
        &vec![
            PartEnds {
                start: (0.15, 0.12),
                end: (0.45, 0.12)
            },
            PartEnds {
                start: (0.55, 0.12),
                end: (0.85, 0.12)
            },
        ]
    );
}

#[test]
fn ucc_c1b_side_words_and_left_sorted_by_y() {
    assert_eq!(side_word("Top"), "top");
    assert_eq!(side_word("TOP — left to right"), "top");
    assert_eq!(side_word(" left, top to bottom"), "left");
    let answers = [
        answer("leaf", "Top", vec![part((0.2, 0.12), (0.4, 0.12))]),
        answer(
            "panel",
            "TOP — left to right",
            vec![part((0.5, 0.12), (0.7, 0.12))],
        ),
        answer(
            "door",
            " left, top to bottom",
            // Given bottom first; the second part's ends given end-first.
            vec![
                part((0.12, 0.6), (0.12, 0.8)),
                part((0.12, 0.45), (0.12, 0.2)),
            ],
        ),
    ];
    let map = accept_parts(&block(), &answers);
    let keys: Vec<_> = map.keys().cloned().collect();
    assert_eq!(
        keys,
        vec![
            ("door".to_string(), "left".to_string()),
            ("leaf".to_string(), "top".to_string()),
            ("panel".to_string(), "top".to_string()),
        ]
    );
    assert_eq!(
        map[&("door".to_string(), "left".to_string())],
        vec![
            PartEnds {
                start: (0.12, 0.2),
                end: (0.12, 0.45)
            },
            PartEnds {
                start: (0.12, 0.6),
                end: (0.12, 0.8)
            },
        ]
    );
}

#[test]
fn ucc_c2_spots_input_tells_the_count() {
    let names = vec!["seat front".to_string()];
    let question = PartsQuestion {
        name: "extension".into(),
        side: Side::Top,
        count: 2,
    };
    assert_eq!(
        spots_input_text(&names, &[question]),
        "Spots, answer in this order: seat front\nParts: extension — along the top, left to right — 2 expected"
    );
    assert_eq!(
        spots_input_text(&names, &[]),
        "Spots, answer in this order: seat front"
    );
}

#[test]
fn ucc_c3a_one_span_split_by_two_lengths() {
    let span = PartEnds {
        start: (0.20, 0.30),
        end: (0.80, 0.30),
    };
    let parts = split_span(span, &[40.0, 50.0]);
    assert_eq!(parts.len(), 2);
    near(parts[0].start.0, 0.20, 1e-4);
    near(parts[0].end.0, 0.4667, 1e-4);
    near(parts[1].start.0, 0.4667, 1e-4);
    near(parts[1].end.0, 0.80, 1e-4);
    assert_eq!(parts[0].end, parts[1].start);
    for p in &parts {
        assert_eq!((p.start.1, p.end.1), (0.30, 0.30));
    }
}

#[test]
fn ucc_c3b_one_length_and_a_vertical_span_of_three() {
    let span = PartEnds {
        start: (0.20, 0.30),
        end: (0.80, 0.30),
    };
    assert_eq!(split_span(span, &[50.0]), vec![span]);
    let vertical = PartEnds {
        start: (0.5, 0.1),
        end: (0.5, 0.9),
    };
    let parts = split_span(vertical, &[30.0, 30.0, 40.0]);
    assert_eq!(parts.len(), 3);
    near(parts[0].start.1, 0.1, 1e-9);
    near(parts[0].end.1, 0.34, 1e-9);
    near(parts[1].end.1, 0.58, 1e-9);
    near(parts[2].end.1, 0.9, 1e-9);
    assert_eq!(parts[0].end, parts[1].start);
    assert_eq!(parts[1].end, parts[2].start);
    assert!(parts.iter().all(|p| p.start.0 == 0.5 && p.end.0 == 0.5));
}
