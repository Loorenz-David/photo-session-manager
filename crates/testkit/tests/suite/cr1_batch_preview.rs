use psm_testkit::TestApp;

#[test]
fn cr1_c5a_preview_keeps_requested_order_and_names() {
    let app = TestApp::with_fake_shop().unwrap();
    let a = app
        .items()
        .create_local("S4", "Oak chair", "Chair", None)
        .unwrap()
        .1
        .session
        .id;
    let b = app
        .items()
        .create_local("S5", "Oak table", "", None)
        .unwrap()
        .1
        .session
        .id;
    let preview = app.app.publish.as_ref().unwrap().preview(&[b, a]).unwrap();
    assert_eq!(
        preview
            .items
            .iter()
            .map(|item| (item.session_id, item.name.as_str(), item.sku.as_str()))
            .collect::<Vec<_>>(),
        vec![(b, "Oak table", "S5"), (a, "Chair", "S4")]
    );
}

#[test]
fn cr1_c5b_single_preview_keeps_other_fields() {
    let app = TestApp::with_fake_shop().unwrap();
    let id = app
        .items()
        .create_local("S6", "Lamp title", "Lamp", None)
        .unwrap()
        .1
        .session
        .id;
    let preview = app.app.publish.as_ref().unwrap().preview(&[id]).unwrap();
    let item = &preview.items[0];
    assert_eq!((&item.name[..], &item.sku[..]), ("Lamp", "S6"));
    assert_eq!(item.session_id, id);
    assert!(item.main.is_empty());
    assert!(item.condition.is_empty());
}
