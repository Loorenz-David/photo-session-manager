//! MG6·U2 (`plans/MG6_manager_search.md`): picking a supplier hit and its images, on
//! `TestApp::with_manager()` over the fake Manager and the fake shop (book 09D §5, MC-MG14 §3–§4,
//! card 5, 05B): onto a Mac row (the link and the barcode in one transaction), an existing link
//! kept, onto a shop row (adopted), a new item, 05B's refusals, no SKU in Manager; the preview as
//! data, never on disk, dropped with the list, the swatch. Rows MG6·C7–C10 (C6 is the pure fold,
//! unit tests of `mechanisms::work`).
use super::mg3_inputs::{db, session};
use super::mg4_wake::logged;
use super::mg6_search::{SEARCH, ask, hit, keyed, page};
use psm_core::{
    domain::item::{Item, ItemOrigin},
    ports::store::Store,
    services::work::ImageKind,
};
use psm_integrations::session_actions::{self, Folded, SupplierPick};
use psm_testkit::{TestApp, fake_manager::FakeAnswer};
use serde_json::json;
use std::{
    path::{Path, PathBuf},
    time::SystemTime,
};

pub(crate) fn pick(
    a: &TestApp,
    supplier_id: &str,
    folded: Option<Folded>,
    sku: &str,
    barcode: Option<&str>,
) -> psm_core::Result<Item> {
    session_actions::pick_supplier(
        &a.app.handles(),
        &SupplierPick {
            supplier_id: supplier_id.into(),
            folded,
            sku: sku.into(),
            title: format!("{sku} from Manager"),
            item_type: "Chair".into(),
            barcode: barcode.map(Into::into),
        },
    )
}

pub(crate) fn supplier_link(a: &TestApp, item_id: i64) -> Option<String> {
    a.app
        .store
        .item_link(item_id, "manager")
        .unwrap()
        .map(|l| l.external_id)
}

fn count(a: &TestApp, sql: &str) -> i64 {
    db(a).query_row(sql, [], |r| r.get(0)).unwrap()
}

#[test]
fn mg6_c7a_pick_onto_a_mac_row() {
    let a = keyed();
    let (_, item) = session(&a, "PSMT-01", None);
    let picked = pick(
        &a,
        "itm_1",
        Some(Folded::Item { item_id: item }),
        "PSMT-01",
        Some("PSMA-01"),
    )
    .unwrap();
    assert_eq!(picked.id, item, "the same item");
    assert_eq!(supplier_link(&a, item).as_deref(), Some("itm_1"));
    assert_eq!(
        a.app.store.item(item).unwrap().barcode.as_deref(),
        Some("PSMA-01")
    );
    // One transaction: a failure after the link leaves neither.
    let (_, other) = session(&a, "PSMT-11", None);
    db(&a)
        .execute_batch(
            "CREATE TRIGGER mg6_fail BEFORE UPDATE OF barcode ON items \
             BEGIN SELECT RAISE(ABORT, 'injected'); END;",
        )
        .unwrap();
    let failed = pick(
        &a,
        "itm_1",
        Some(Folded::Item { item_id: other }),
        "PSMT-11",
        Some("PSMA-01"),
    );
    assert!(failed.is_err(), "{failed:?}");
    assert_eq!(supplier_link(&a, other), None, "no link");
    assert_eq!(a.app.store.item(other).unwrap().barcode, None, "no barcode");
}

#[test]
fn mg6_c7b_an_existing_link_is_kept() {
    let a = keyed();
    let (_, item) = session(&a, "PSMT-01", Some("PSMA-07"));
    a.items().link(item, "manager", "itm_9", None).unwrap();
    let log = logged(|| {
        pick(
            &a,
            "itm_1",
            Some(Folded::Item { item_id: item }),
            "PSMT-01",
            Some("PSMA-01"),
        )
        .unwrap();
    });
    assert_eq!(supplier_link(&a, item).as_deref(), Some("itm_9"));
    assert_eq!(
        a.app.store.item(item).unwrap().barcode.as_deref(),
        Some("PSMA-07")
    );
    assert!(
        log.contains(&format!("work.link_kept item_id={item}")),
        "{log}"
    );
}

#[test]
fn mg6_c8a_pick_onto_a_shop_row() {
    let a = keyed();
    let product = a.fake_shop().add_product("PSMT-02", "PSMT-02 shop", None);
    let picked = pick(
        &a,
        "itm_2",
        Some(Folded::Shop {
            external_id: product.clone(),
        }),
        "PSMT-02",
        Some("PSMA-02"),
    )
    .unwrap();
    assert_eq!(picked.sku, "PSMT-02");
    assert_eq!(
        picked.origin,
        ItemOrigin::Linked,
        "adopted as item_adopt does"
    );
    assert_eq!(
        a.app
            .store
            .item_link(picked.id, "shopify")
            .unwrap()
            .map(|l| l.external_id),
        Some(product)
    );
    assert_eq!(supplier_link(&a, picked.id).as_deref(), Some("itm_2"));
    assert_eq!(picked.barcode.as_deref(), Some("PSMA-02"));
}

#[test]
fn mg6_c9a_a_new_item_from_a_hit() {
    let a = keyed();
    let picked = pick(&a, "itm_3", None, "PSMT-03", Some("PSMA-03")).unwrap();
    assert_eq!(picked.origin, ItemOrigin::Local);
    assert_eq!(picked.sku, "PSMT-03");
    assert_eq!(picked.barcode.as_deref(), Some("PSMA-03"));
    assert_eq!(picked.item_type, "Chair");
    assert_eq!(picked.title, "PSMT-03 from Manager");
    assert_eq!(supplier_link(&a, picked.id).as_deref(), Some("itm_3"));
}

#[test]
fn mg6_c9b_05b_refusals() {
    let a = keyed();
    session(&a, "PSMT-03", None);
    a.fake_shop().add_product("PSMT-04", "PSMT-04 shop", None);
    let h = a.app.handles();
    let items = count(&a, "SELECT COUNT(*) FROM items");
    for sku in ["PSMT-03", "PSMT-04"] {
        let expected = session_actions::create_item(&h, sku, "x", "Chair", None)
            .unwrap_err()
            .to_string();
        let refused = pick(&a, "itm_3", None, sku, Some("PSMA-03")).unwrap_err();
        assert_eq!(refused.to_string(), expected, "05B's text for {sku}");
    }
    assert_eq!(
        count(&a, "SELECT COUNT(*) FROM items"),
        items,
        "nothing created"
    );
    assert_eq!(
        count(
            &a,
            "SELECT COUNT(*) FROM item_links WHERE integration='manager'"
        ),
        0,
        "no link"
    );
}

#[test]
fn mg6_c9c_no_sku_in_manager() {
    let a = keyed();
    let h = a.app.handles();
    let proposed = session_actions::next_sku(&h)
        .unwrap()
        .unwrap_or_else(|| "PSMT-0500".into());
    a.fake_manager().script(
        SEARCH,
        vec![page(vec![hit("itm_5", None, Some("PSMA-05"), None)], false)],
    );
    let _ = ask(&a, "PSMA-05");
    let picked = pick(&a, "itm_5", None, &proposed, Some("PSMA-05")).unwrap();
    assert_eq!(picked.sku, proposed);
    assert_eq!(picked.barcode.as_deref(), Some("PSMA-05"));
    assert_eq!(supplier_link(&a, picked.id).as_deref(), Some("itm_5"));
}

/// 1 KB of JPEG-looking bytes with a marker no other test writes.
pub(crate) fn jpeg() -> Vec<u8> {
    let mut bytes = vec![0xFF, 0xD8, 0xFF, 0xE0];
    bytes.extend(b"mg6-preview-bytes-8f3a1c");
    bytes.extend((0..1024 - bytes.len()).map(|i| (i % 251) as u8));
    bytes
}

/// A search answer whose one hit has a preview and an upholstery swatch.
pub(crate) fn with_images() -> FakeAnswer {
    let mut h = hit("itm_1", Some("PSMT-01"), Some("PSMA-01"), Some("Armchair"));
    h["previewImage"] = json!({"url": "https://img.test/a1.jpg", "width": 800, "height": 600});
    h["upholstery"] = json!({"name": "Velvet Moss", "code": "VM-22",
        "imageUrl": "https://img.test/s1.png", "source": "internal"});
    page(vec![h], false)
}

/// Standard base64 decoding (the test's own, to compare bytes).
pub(crate) fn unbase64(text: &str) -> Vec<u8> {
    let alphabet = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut bits = 0u32;
    let mut n = 0;
    let mut out = vec![];
    for c in text.bytes().filter(|c| *c != b'=') {
        let v = alphabet.iter().position(|a| *a == c).unwrap() as u32;
        bits = (bits << 6) | v;
        n += 6;
        if n >= 8 {
            n -= 8;
            out.push((bits >> n) as u8);
            bits &= (1 << n) - 1;
        }
    }
    out
}

#[test]
fn mg6_c10a_preview_as_data() {
    let a = keyed();
    a.fake_manager().script(SEARCH, vec![with_images()]);
    a.fake_manager()
        .script("/a1.jpg", vec![FakeAnswer::Raw(200, jpeg())]);
    let _ = ask(&a, "PSMT");
    let data = a
        .app
        .work
        .image("PSMT", "itm_1", ImageKind::Preview)
        .unwrap()
        .expect("an image");
    let b64 = data
        .strip_prefix("data:image/jpeg;base64,")
        .expect("a JPEG data URL");
    assert_eq!(unbase64(b64), jpeg(), "exactly the fake's bytes");
    let calls = a.fake_manager().calls_to("/a1.jpg");
    assert_eq!(calls.len(), 1);
    assert_eq!(calls[0].host, "img.test");
    assert!(!calls[0].key_sent, "no key");
    assert_eq!(calls[0].activity_header, None, "no X-Beyo-Activity");
}

pub(crate) fn files(root: &Path) -> Vec<PathBuf> {
    let mut out = vec![];
    let Ok(entries) = std::fs::read_dir(root) else {
        return out;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            out.extend(files(&path));
        } else {
            out.push(path);
        }
    }
    out
}

fn contains(haystack: &[u8], needle: &[u8]) -> bool {
    haystack.windows(needle.len()).any(|w| w == needle)
}

#[test]
fn mg6_c10b_never_on_disk() {
    let a = keyed();
    a.fake_manager().script(SEARCH, vec![with_images()]);
    a.fake_manager()
        .script("/a1.jpg", vec![FakeAnswer::Raw(200, jpeg())]);
    let _ = ask(&a, "PSMT");
    let before = files(a.dir.path());
    let started = SystemTime::now();
    let data = a
        .app
        .work
        .image("PSMT", "itm_1", ImageKind::Preview)
        .unwrap();
    assert!(data.is_some());
    let after = files(a.dir.path());
    let new: Vec<_> = after.iter().filter(|f| !before.contains(f)).collect();
    assert!(new.is_empty(), "no new file in the data folder: {new:?}");
    let marker = b"mg6-preview-bytes-8f3a1c";
    // The data folder, and every file of the process temp folder written during the call (other
    // tests run beside this one there, so only the bytes are looked for).
    let temp = files(&std::env::temp_dir());
    for file in after.iter().chain(temp.iter()) {
        let written = std::fs::metadata(file)
            .and_then(|m| m.modified())
            .is_ok_and(|m| m >= started);
        if file.starts_with(a.dir.path()) || written {
            let bytes = std::fs::read(file).unwrap_or_default();
            assert!(!contains(&bytes, marker), "the preview's bytes in {file:?}");
        }
    }
}

#[test]
fn mg6_c10c_dropped_with_the_list() {
    let a = keyed();
    a.fake_manager()
        .script(SEARCH, vec![with_images(), page(vec![], false)]);
    a.fake_manager()
        .script("/a1.jpg", vec![FakeAnswer::Raw(200, jpeg())]);
    let _ = ask(&a, "PSMT");
    let _ = ask(&a, "PSMT-0");
    assert_eq!(
        a.app
            .work
            .image("PSMT", "itm_1", ImageKind::Preview)
            .unwrap(),
        None
    );
    assert!(a.fake_manager().calls_to("/a1.jpg").is_empty(), "no call");
}

#[test]
fn mg6_c10d_the_swatch_the_same_way() {
    let a = keyed();
    a.fake_manager().script(SEARCH, vec![with_images()]);
    let png = [0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A, 1, 2, 3];
    a.fake_manager()
        .script("/s1.png", vec![FakeAnswer::Raw(200, png.to_vec())]);
    let shown = serde_json::to_string(&match ask(&a, "PSMT") {
        psm_core::services::work::SupplierSearch::Hits { hits, .. } => hits,
        other => panic!("{other:?}"),
    })
    .unwrap();
    assert!(!shown.contains("http"), "no URL in any DTO: {shown}");
    let data = a
        .app
        .work
        .image("PSMT", "itm_1", ImageKind::Swatch)
        .unwrap()
        .expect("a swatch");
    let b64 = data
        .strip_prefix("data:image/png;base64,")
        .expect("a PNG data URL");
    assert_eq!(unbase64(b64), png);
    let calls = a.fake_manager().calls_to("/s1.png");
    assert_eq!((calls.len(), calls[0].key_sent), (1, false));
}
