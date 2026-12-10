use image::{Rgba, RgbaImage};
use psm_illustrate::{
    compose::{ComposeOptions, Frame, compose, frame_size},
    layer::{DrawnLine, canvas_margin},
    lines::{Direction, Ends, LineSpec, Origin, Placement, Rule, Side},
};

fn fixture(portrait: bool) -> (RgbaImage, Vec<DrawnLine>) {
    let (w, h) = if portrait { (800, 1200) } else { (1200, 800) };
    let mut image = RgbaImage::new(w, h);
    for y in 100..h - 100 {
        for x in 100..w - 100 {
            image.put_pixel(x, y, Rgba([239, 232, 222, 255]));
        }
    }
    let side = if portrait { Side::Right } else { Side::Bottom };
    let line = DrawnLine {
        spec: LineSpec {
            id: "extent".into(),
            rule: Rule::Extent,
            side,
            beside: false,
            moved: false,
            row: 0,
            direction: Direction::Straight,
            flip: false,
            placement: psm_illustrate::lines::LinePlacement::Outside,
            across_height: 0.5,
            distance: 0.0,
            number_side: None,
        },
        placement: Placement::Placed(Ends {
            a: (100.0, (h - 100) as f64),
            b: ((w - 100) as f64, (h - 100) as f64),
            origin: Origin::Rule,
        }),
        label: Some(if portrait { "80 cm" } else { "120 cm" }.into()),
        highlight: false,
        group: None,
        total: false,
    };
    (image, vec![line])
}
fn render(d: &RgbaImage, l: &[DrawnLine], frame: Frame, edge: u32) -> RgbaImage {
    compose(
        d,
        l,
        ComposeOptions {
            numbers: true,
            max_edge: edge,
            frame,
        },
    )
}
#[test]
fn cr35_c1a_square() {
    let (d, l) = fixture(false);
    assert_eq!(
        render(
            &d,
            &l,
            Frame::Ratio {
                width: 1,
                height: 1
            },
            1600
        )
        .dimensions(),
        (1600, 1600)
    );
}
#[test]
fn cr35_c1b_four_five() {
    let (d, l) = fixture(false);
    assert_eq!(
        render(
            &d,
            &l,
            Frame::Ratio {
                width: 4,
                height: 5
            },
            1600
        )
        .dimensions(),
        (1280, 1600)
    );
}
#[test]
fn cr35_c1c_two_three() {
    let (d, l) = fixture(false);
    assert_eq!(
        render(
            &d,
            &l,
            Frame::Ratio {
                width: 2,
                height: 3
            },
            1600
        )
        .dimensions(),
        (1067, 1600)
    );
}
#[test]
fn cr35_c1d_three_four() {
    let (d, l) = fixture(false);
    assert_eq!(
        render(
            &d,
            &l,
            Frame::Ratio {
                width: 3,
                height: 4
            },
            1600
        )
        .dimensions(),
        (1200, 1600)
    );
}
#[test]
fn cr35_c1e_four_three() {
    let (d, l) = fixture(false);
    assert_eq!(
        render(
            &d,
            &l,
            Frame::Ratio {
                width: 4,
                height: 3
            },
            1600
        )
        .dimensions(),
        (1600, 1200)
    );
}
#[test]
fn cr35_c1f_three_two() {
    let (d, l) = fixture(false);
    assert_eq!(
        render(
            &d,
            &l,
            Frame::Ratio {
                width: 3,
                height: 2
            },
            1600
        )
        .dimensions(),
        (1600, 1067)
    );
}
#[test]
fn cr35_c1g_as_drawn() {
    let (d, l) = fixture(false);
    let m = canvas_margin(1200, 800, &l);
    let expected = (
        1600,
        ((800 + 2 * m) as f64 * 1600.0 / (1200 + 2 * m) as f64).round() as u32,
    );
    assert_eq!(render(&d, &l, Frame::AsDrawn, 1600).dimensions(), expected);
}
fn same_inner(portrait: bool, frame: Frame) {
    let (d, l) = fixture(portrait);
    let (fw, fh) = match frame {
        Frame::Ratio { width, height } => frame_size(width, height, 1600),
        _ => unreachable!(),
    };
    let m = canvas_margin(d.width(), d.height(), &l);
    let (cw, ch) = (d.width() + 2 * m, d.height() + 2 * m);
    let scale = (fw as f64 / cw as f64).min(fh as f64 / ch as f64);
    let edge = ((cw.max(ch) as f64 * scale + 1e-9).floor() as u32).max(1);
    let inner = render(&d, &l, Frame::AsDrawn, edge);
    let outer = render(&d, &l, frame, 1600);
    let (ox, oy) = ((fw - inner.width()) / 2, (fh - inner.height()) / 2);
    for y in 0..fh {
        for x in 0..fw {
            let expected =
                if x >= ox && x < ox + inner.width() && y >= oy && y < oy + inner.height() {
                    *inner.get_pixel(x - ox, y - oy)
                } else {
                    Rgba([0, 0, 0, 0])
                };
            assert_eq!(*outer.get_pixel(x, y), expected, "pixel {x},{y}");
        }
    }
}
#[test]
fn cr35_c2a_width_fit_whole() {
    same_inner(
        false,
        Frame::Ratio {
            width: 1,
            height: 1,
        },
    );
}
#[test]
fn cr35_c2b_height_fit_whole() {
    same_inner(
        true,
        Frame::Ratio {
            width: 4,
            height: 3,
        },
    );
}
