//! DS9 (book `08D` MC-DI11, §32 point 12, M-DI13): Redo published drawings. One test per criterion
//! row of `plans/DS9_publish_and_redo.md` (C5, C6, C7; the publish rows are the testkit's
//! `sheet/ds9_publish.rs`). The pieces are DS7's, several sessions of them; a turn of the research
//! runner is `tick`; "zero calls" counts what the fake image edit and the fake model received.

use psm_core::services::{dimension_guide::DimensionGuideService, templates::TemplatesService};
use psm_infra::imaging::ImageOpsImpl;
use psm_research::illustrator::redo::{RedoAttention, RedoStatus};
use rusqlite::params;
use serde_json::json;

use crate::ds7_plan::{DEPTH, HEIGHT, Product, WIDTH, piece_box, product, stands, text};
use crate::id2_runs::{TYPE, confirm};

const BENCH: &str = "Benches";

/// A session of the shop: its item and the views of its item type.
#[derive(Clone)]
struct Piece {
    item: i64,
    session: i64,
    views: Vec<i64>,
}

/// Several sessions over one harness; the product's own methods work on the one looked `at`.
struct Shop {
    p: Product,
    pieces: Vec<Piece>,
}

impl Shop {
    /// A front and a side, `width` × 71 × 45, drawn; the first of the shop's pieces.
    fn new(width: &str) -> Self {
        let p = product(
            &[
                (WIDTH, text(width)),
                (HEIGHT, text("71")),
                (DEPTH, text("45")),
            ],
            &[
                ("Front", &[WIDTH], &[HEIGHT]),
                ("Side", &[DEPTH], &[HEIGHT]),
            ],
        );
        let first = Piece {
            item: p.s.h.item_id,
            session: p.s.h.session_id,
            views: p.views.clone(),
        };
        let shop = Self {
            p,
            pieces: vec![first],
        };
        shop.draw();
        shop
    }

    fn draw(&self) {
        self.p.draw_recorded(0, "sideboard_front");
        if self.p.views.len() > 1 {
            self.p.draw_recorded(1, "sideboard_side");
        }
    }

    fn at(&mut self, n: usize) -> &Product {
        let piece = self.pieces[n].clone();
        self.p.s.h.item_id = piece.item;
        self.p.s.h.session_id = piece.session;
        self.p.views = piece.views;
        &self.p
    }

    fn add(&mut self, title: &str, item_type: &str, width: &str, views: Vec<i64>) {
        let n = self.pieces.len();
        let (item, session) = self
            .p
            .s
            .h
            .app
            .items()
            .create_local(&format!("DS9-{n}"), title, item_type, None)
            .unwrap();
        self.pieces.push(Piece {
            item: item.id,
            session: session.session.id,
            views,
        });
        let p = self.at(n);
        p.put(WIDTH, text(width));
        p.put(HEIGHT, text("71"));
        if item_type == TYPE {
            p.put(DEPTH, text("45"));
        }
        self.draw();
    }

    /// Another piece of the first one's type, drawn.
    fn another(&mut self, title: &str, width: &str) {
        let views = self.pieces[0].views.clone();
        self.add(title, TYPE, width, views);
    }

    /// A piece of a type of its own, with a front only, drawn.
    fn bench(&mut self, title: &str) {
        let app = &self.p.s.h.app;
        let templates = TemplatesService::new(
            app.store(),
            app.clock.as_ref(),
            &ImageOpsImpl,
            app.app.paths.root.join("templates"),
        );
        let t = templates.create(BENCH).unwrap();
        let container = templates.container_add(t.id, None).unwrap().containers[0].id;
        let guides = DimensionGuideService::new(app.store());
        for key in [WIDTH, HEIGHT] {
            guides.dimension_add(BENCH, key).unwrap();
        }
        let guide = guides
            .view_add(BENCH, "Front", Some(container), None)
            .unwrap();
        for line in &guide.lines {
            guides.line_remove(line.id).unwrap();
        }
        let view = guide.views[0].id;
        confirm(&guides, view, &[WIDTH], &[HEIGHT]);
        self.add(title, BENCH, "120", vec![view]);
    }

    /// The piece as a build before the sheet left it: approved, its old files, published.
    fn published_before_the_sheet(&mut self, n: usize) {
        let p = self.at(n);
        p.approve_all();
        p.old_layout();
        p.publish();
        assert_eq!(p.seqs().0, p.seqs().1);
    }

    /// (delivered file, sheet key) of each view of piece `n`.
    fn files(&mut self, n: usize) -> Vec<(Option<String>, Option<String>)> {
        self.at(n)
            .rows()
            .into_iter()
            .map(|r| (r.webp_sha, r.sheet_key))
            .collect()
    }

    /// Piece `n` is on the sheet, approved, and says "changed after publishing".
    fn redone(&mut self, n: usize) {
        let p = self.at(n);
        for (view, row) in p.rows().iter().enumerate() {
            p.sheet(view);
            assert!(row.sheet_key.as_deref().is_some_and(|k| !k.is_empty()));
            assert!(row.approved, "piece {n}, view {view}: approval kept");
        }
        let (seq, published) = p.seqs();
        assert!(seq > published, "piece {n}: changed after publishing");
    }

    fn press(&self) {
        self.p.s.h.service.illustrator_redo_published().unwrap();
    }

    fn status(&self) -> RedoStatus {
        self.p.s.h.service.illustrator_redo_status().unwrap()
    }

    /// The runner's turns until the pass has ended.
    fn run(&self) -> RedoStatus {
        for _ in 0..10 {
            self.p.s.h.tick(250);
            if !self.status().running {
                return self.status();
            }
        }
        panic!("still running: {:?}", self.status());
    }
}

/// Three published pieces from before the sheet: 160, 170 and 200 cm wide.
fn three_published() -> Shop {
    let mut shop = Shop::new("160");
    shop.another("A second piece", "170");
    shop.another("A third piece", "200");
    for n in 0..3 {
        shop.published_before_the_sheet(n);
    }
    shop
}

fn ended(total: usize, redone: usize, attention: Vec<RedoAttention>) -> RedoStatus {
    RedoStatus {
        running: false,
        total,
        redone,
        attention,
    }
}

// ---- C5 --------------------------------------------------------------------------------------

#[test]
fn ds9_c5_every_published_session_goes_onto_the_sheet_with_no_call() {
    let mut shop = three_published();
    shop.another("Not published", "150");
    shop.at(3).old_layout();
    let calls = shop.p.calls();
    let runs = shop.p.s.h.all_runs().len();
    shop.press();
    assert!(shop.status().running);
    assert_eq!(shop.run(), ended(3, 3, vec![]));
    for n in 0..3 {
        shop.redone(n);
    }
    // One scale per piece: 1020 px for the width.
    stands(&shop.at(0).sheet(0), 1020, 453);
    stands(&shop.at(0).sheet(1), 287, 453);
    stands(&shop.at(1).sheet(0), 1020, 426);
    stands(&shop.at(2).sheet(0), 1020, 362);
    assert_eq!(shop.p.calls(), calls, "zero calls");
    assert_eq!(shop.p.s.h.all_runs().len(), runs, "no run");
}

// ---- C6 --------------------------------------------------------------------------------------

#[test]
fn ds9_c6a_a_session_that_cannot_be_redone_is_named_with_what_it_needs() {
    let mut shop = Shop::new("160");
    shop.bench("A bench");
    shop.another("Without its depth", "170");
    for n in 0..3 {
        shop.published_before_the_sheet(n);
    }
    let bench = shop.pieces[1].clone();
    DimensionGuideService::new(shop.p.s.h.app.store())
        .view_drawn_at_set(bench.views[0], None)
        .unwrap();
    let no_depth = shop.pieces[2].clone();
    shop.p.s.h.query(|c| {
        let gone = c
            .execute(
                "DELETE FROM attribute_values WHERE item_id=?1 AND key=?2",
                params![no_depth.item, DEPTH],
            )
            .unwrap();
        assert_eq!(gone, 1);
    });
    let before = (shop.files(1), shop.files(2));
    shop.press();
    assert_eq!(
        shop.run(),
        ended(
            3,
            1,
            vec![
                RedoAttention {
                    session_id: bench.session,
                    title: "A bench".into(),
                    needs: vec!["Front: Set up this view in Settings › Views".into()],
                },
                RedoAttention {
                    session_id: no_depth.session,
                    title: "Without its depth".into(),
                    needs: vec!["Side: Waiting for measurements: depth".into()],
                },
            ]
        )
    );
    shop.redone(0);
    assert_eq!((shop.files(1), shop.files(2)), before, "no file changed");
    for n in [1, 2] {
        let (seq, published) = shop.at(n).seqs();
        assert_eq!(seq, published, "piece {n} did not change");
    }
}

/// The side's twelve rows came to the guide after the publish.
#[test]
fn ds9_c6b_a_view_with_too_many_lines_keeps_its_file() {
    let rows: Vec<String> = (0..12).map(|n| format!("ds7.row{n}")).collect();
    let mut values = vec![
        (WIDTH, text("160")),
        (HEIGHT, text("71")),
        (DEPTH, text("200")),
    ];
    values.extend(rows.iter().map(|key| (key.as_str(), text("10"))));
    let p = product(
        &values,
        &[
            ("Front", &[WIDTH], &[HEIGHT]),
            ("Side", &[DEPTH], &[HEIGHT]),
        ],
    );
    let piece = Piece {
        item: p.s.h.item_id,
        session: p.s.h.session_id,
        views: p.views.clone(),
    };
    let mut shop = Shop {
        p,
        pieces: vec![piece.clone()],
    };
    shop.draw();
    shop.published_before_the_sheet(0);
    for (row, key) in rows.iter().enumerate() {
        let line = json!({"rule": "extent", "side": "right", "row": row});
        shop.p.line(1, key, line);
    }
    let before = shop.files(0);
    shop.press();
    assert_eq!(
        shop.run(),
        ended(
            1,
            0,
            vec![RedoAttention {
                session_id: piece.session,
                title: "A piece".into(),
                needs: vec!["Side: Too many lines to fit the sheet".into()],
            }]
        )
    );
    assert_eq!(shop.files(0), before, "both files stay");
}

// ---- C7 --------------------------------------------------------------------------------------

#[test]
fn ds9_c7a_a_second_press_changes_nothing() {
    let mut shop = three_published();
    shop.press();
    shop.p.s.h.tick(250);
    let under_way = shop.status();
    assert_eq!((under_way.total, under_way.redone), (3, 1));
    // While it runs.
    shop.press();
    assert_eq!(shop.status(), under_way);
    assert_eq!(shop.run(), ended(3, 3, vec![]));
    let state = |shop: &mut Shop| -> Vec<_> {
        (0..3)
            .map(|n| (shop.at(n).rows(), shop.at(n).seqs()))
            .collect()
    };
    let after = state(&mut shop);
    // Once it has ended.
    shop.press();
    assert_eq!(shop.run(), ended(0, 0, vec![]), "nothing is left to redo");
    assert_eq!(state(&mut shop), after);
}

#[test]
fn ds9_c7b_pressed_again_after_a_restart_it_goes_on_with_the_rest() {
    let mut shop = three_published();
    shop.press();
    shop.p.s.h.tick(250);
    assert_eq!(shop.status().redone, 1);
    let first = shop.at(0).rows();
    let left = (shop.files(1), shop.files(2));
    shop.p.s.h.relaunch();
    for _ in 0..4 {
        shop.p.s.h.tick(250);
    }
    assert_eq!(shop.status(), RedoStatus::default(), "nothing runs");
    assert_eq!((shop.files(1), shop.files(2)), left);
    shop.press();
    assert_eq!(shop.run(), ended(2, 2, vec![]));
    assert_eq!(shop.at(0).rows(), first, "the first is not made again");
    for n in 0..3 {
        shop.redone(n);
    }
}

#[test]
fn ds9_c7c_a_session_being_published_is_left_and_redone_by_a_later_press() {
    let mut shop = Shop::new("160");
    shop.another("Being published", "170");
    for n in 0..2 {
        shop.published_before_the_sheet(n);
    }
    let session = shop.pieces[1].session;
    shop.p.s.h.query(|c| {
        c.execute_batch(&format!(
            "INSERT INTO publish_runs(id,integration,created_at,confirmed_at) \
             VALUES (1,'shopify',1,1); \
             INSERT INTO publish_items(run_id,session_id,create_item,step) \
             VALUES (1,{session},0,'upload');"
        ))
        .unwrap()
    });
    let before = shop.files(1);
    shop.press();
    assert_eq!(
        shop.run(),
        ended(
            2,
            1,
            vec![RedoAttention {
                session_id: session,
                title: "Being published".into(),
                needs: vec!["Publishing now".into()],
            }]
        )
    );
    shop.redone(0);
    assert_eq!(shop.files(1), before);
    shop.p.s.h.query(|c| {
        c.execute("UPDATE publish_items SET step='done'", [])
            .unwrap()
    });
    shop.press();
    assert_eq!(shop.run(), ended(1, 1, vec![]));
    shop.redone(1);
    let (_, _, width, _) = piece_box(&shop.at(1).sheet(0));
    crate::ds7_plan::near(width, 1020, "its front's width");
}
