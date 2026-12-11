use super::common::{drawing, fixture};
use psm_illustrate::{backstop::iou_by_box, clear::clear_white};
use psm_illustrate::{
    choose::{ChosenBy, CutHint, NormBox},
    cutout::{Cutout, FakeCutout},
    error::IllustrateError,
    mask::Mask,
};

fn rect(x0: u32, y0: u32, x1: u32, y1: u32) -> Mask {
    let mut m = Mask::new(100, 100);
    for y in y0..=y1 {
        for x in x0..=x1 {
            m.set(x, y, true);
        }
    }
    m
}
#[test]
fn ic4_c4b_fake_instances_frame_and_empty_frame() {
    let stool = rect(0, 40, 39, 99);
    let table = rect(40, 35, 60, 55);
    let fake = FakeCutout::instances(vec![stool, table.clone()]);
    let mut hint = CutHint {
        frame: Some(NormBox {
            x0: 0.30,
            y0: 0.25,
            x1: 0.70,
            y1: 0.65,
        }),
        tap: None,
    };
    let cut = fake.cut(std::path::Path::new("anything"), &hint).unwrap();
    assert_eq!(cut.mask, table);
    assert_eq!(cut.by, ChosenBy::Framing);
    assert_eq!(cut.seen, 2);
    hint.frame = Some(NormBox {
        x0: 0.80,
        y0: 0.0,
        x1: 1.0,
        y1: 0.2,
    });
    assert!(matches!(
        fake.cut(std::path::Path::new("anything"), &hint),
        Err(IllustrateError::NothingInFrame { seen: 2 })
    ));
}
#[test]
fn ic4_c4e_nothing_in_frame_text() {
    assert_eq!(
        IllustrateError::NothingInFrame { seen: 3 }.to_string(),
        "no object inside the framing (3 seen)"
    );
}
#[cfg(target_os = "macos")]
#[test]
fn ic4_c4c_vision_scaled_mask() {
    let photo = fixture("photos/sideboard_front.jpg");
    let cut = psm_illustrate::vision::VisionCutout
        .cut(&photo, &CutHint::default())
        .unwrap();
    let p = image::open(photo).unwrap();
    assert_eq!((cut.mask.width, cut.mask.height), (p.width(), p.height()));
    assert!(cut.seen >= 1);
    assert!(
        iou_by_box(
            &clear_white(&drawing("sideboard_front")).silhouette,
            &cut.mask
        ) >= 0.5
    );
}
#[cfg(target_os = "macos")]
#[test]
fn ic4_c4d_vision_empty_corner() {
    let photo = fixture("photos/sideboard_front.jpg");
    let seen = psm_illustrate::vision::VisionCutout
        .cut(&photo, &CutHint::default())
        .unwrap()
        .seen;
    let hint = CutHint {
        frame: Some(NormBox {
            x0: 0.97,
            y0: 0.97,
            x1: 1.0,
            y1: 1.0,
        }),
        tap: None,
    };
    assert!(
        matches!(psm_illustrate::vision::VisionCutout.cut(&photo,&hint),Err(IllustrateError::NothingInFrame{seen:n}) if n==seen)
    );
}
