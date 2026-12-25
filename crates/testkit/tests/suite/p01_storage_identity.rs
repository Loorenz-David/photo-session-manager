use psm_core::{
    Error,
    domain::{
        item::ItemOrigin,
        photo::{Integrity, NewPhoto, PhotoSource},
    },
    mechanisms::{canon::canon, hash::sha256_file, naming::folder_key},
    ports::clock::Clock,
    services::integrity::IntegrityCheck,
};
use psm_testkit::TestApp;
use rusqlite::Connection;
use sha2::{Digest, Sha256};
use std::{collections::BTreeSet, fs, path::Path};
use unicode_normalization::UnicodeNormalization;

fn photo(
    app: &TestApp,
    path: &Path,
    session_id: i64,
    hash: Option<String>,
) -> psm_core::domain::photo::Photo {
    app.store()
        .photo_insert_or_get(NewPhoto {
            session_id,
            raw_path: path.to_string_lossy().into_owned(),
            raw_hash: hash,
            captured_at: Some(app.clock.now_ms()),
            source: PhotoSource::Capture,
            created_at: app.clock.now_ms(),
        })
        .unwrap()
}

fn item_session(app: &TestApp, sku: &str) -> i64 {
    app.items()
        .create_local(sku, "Chair", "Seating", None)
        .unwrap()
        .1
        .session
        .id
}

#[test]
fn c1a_open_creates_all_domain_columns() {
    let app = TestApp::new().unwrap();
    let conn = Connection::open(app.app.paths.db()).unwrap();
    let expected: &[(&str, &[&str])] = &[
        ("settings", &["key", "value"]),
        (
            "capture_events",
            &["id", "source", "hook", "payload", "received_at", "error"],
        ),
        (
            "items",
            &[
                "id",
                "sku",
                "folder_key",
                "folder_key_ci",
                "barcode",
                "item_type",
                "title",
                "origin",
                "created_at",
                "updated_at",
            ],
        ),
        (
            "item_links",
            &[
                "item_id",
                "integration",
                "external_id",
                "external_url",
                "last_synced_at",
                "create_pending",
                "tags_base",
                "item_type_base",
            ],
        ),
        (
            "sessions",
            &[
                "id",
                "item_id",
                "published_at",
                "published_seq",
                "change_seq",
                "last_activity_at",
                "created_at",
                "undo_slot",
                "arranged_at",
                // NE12 (10M MC-ND14 §1): the session's development source.
                "development_source",
            ],
        ),
        (
            "photos",
            &[
                "id",
                "uid",
                "session_id",
                "raw_path",
                "raw_hash",
                "integrity",
                "provider_ref",
                "original_preview_path",
                "adjusted_preview_path",
                "orientation",
                "classification",
                "position",
                "captured_at",
                "source",
                "created_at",
                "thumbnail_path",
            ],
        ),
        (
            "compositions",
            &[
                "photo_id",
                "kind",
                "shape",
                "orientation",
                "quarter_turns",
                "flip",
                "straighten",
                "x",
                "y",
                "w",
                "h",
                "frame_w",
                "frame_h",
                "frame_source",
                "geometry",
                "origin",
                "revision",
                "state",
                "review_reason",
                "updated_at",
                // NE16 (book `10M` MC-ND13 §2): the four-point perspective.
                "perspective",
            ],
        ),
        (
            "raw_state",
            &[
                "raw_path",
                "path_key",
                "adjusted_gen",
                "rendered_gen",
                "retouch_gen",
                "last_own_write_at",
                "style_applied_at",
                "settings_fingerprint",
            ],
        ),
        (
            "photo_links",
            &[
                "id",
                "photo_id",
                "integration",
                "item_id",
                "role",
                "slot",
                "external_id",
                "revision",
                "retouch_gen",
                "composition_rev",
                "superseded_ids",
                "upload_state",
                "export_sha256",
                "error",
                "updated_at",
            ],
        ),
        (
            "attribute_definitions",
            &[
                "integration",
                "key",
                "label",
                "core_type",
                "choices",
                "validations",
                "grp",
                "description",
                "writable",
            ],
        ),
        (
            "attribute_definition_links",
            &["integration", "key", "platform_type", "platform_meta"],
        ),
        ("attribute_presets", &["item_type", "grp", "layout"]),
        (
            "attribute_values",
            &[
                "item_id",
                "key",
                "value",
                "valid",
                "provenance",
                "ai_confidence",
                "ai_status",
                "ai_reason",
                "ai_sources",
                "updated_at",
                "ai_prior",
                "ai_evidence",
            ],
        ),
        (
            "dimension_guide_dimensions",
            &[
                "id",
                "item_type",
                "position",
                "attribute_key",
                "label",
                "hint",
                "required",
                "count_key",
            ],
        ),
        (
            "dimension_guide_views",
            &[
                "id",
                "item_type",
                "position",
                "name",
                "container_id",
                "detail_of",
                // DS1: ensure_drawn_at_columns adds this after detail_of.
                "drawn_at",
            ],
        ),
        (
            "dimension_guide_lines",
            &["id", "view_id", "dimension_id", "position", "spec"],
        ),
        (
            "dimension_guide_references",
            &[
                "view_id",
                "drawing_sha",
                "geometry",
                "kept_at",
                "from_illustration_id",
            ],
        ),
        (
            "dimension_guide_set_changes",
            &[
                "set_id",
                "entity",
                "target_id",
                "left_out",
                "container_id",
                "spec",
                // DS1: ensure_drawn_at_columns adds this before the later tape columns.
                "drawn_at",
                "count_key",
                "count_changed",
            ],
        ),
        (
            "dimension_guide_set_dimensions",
            &[
                "id",
                "set_id",
                "position",
                "attribute_key",
                "label",
                "hint",
                "required",
                "count_key",
            ],
        ),
        (
            "dimension_guide_set_views",
            &[
                "id",
                "set_id",
                "position",
                "name",
                "container_id",
                "detail_of",
                // DS1: ensure_drawn_at_columns adds this after detail_of.
                "drawn_at",
            ],
        ),
        (
            "dimension_guide_set_lines",
            &[
                "id",
                "set_id",
                "view_id",
                "dimension_id",
                "position",
                "spec",
            ],
        ),
        (
            "dimension_view_examples",
            &[
                "view_id",
                "container_id",
                "state",
                "drawing_sha",
                "source",
                "reason",
                "run_id",
                "updated_at",
            ],
        ),
        (
            "dimension_line_drafts",
            &[
                "id",
                "view_id",
                "set_id",
                "line_id",
                "dimension_id",
                "sum_of",
                "kind",
                "placement",
                "side",
                "beside",
                "a_x",
                "a_y",
                "b_x",
                "b_y",
                "a_words",
                "b_words",
                "state",
                "sentence",
                "question",
                "add_field",
                "part",
                "reason",
                "history",
                "last_proposal",
                "created_at",
            ],
        ),
        (
            "illustration_drawings",
            &[
                "id",
                "session_id",
                "item_id",
                "source_photo_id",
                "run_id",
                "drawing_sha",
                "other_sha",
                "source",
                "check_outcome",
                "reason",
                "findings",
                "iou",
                "created_at",
            ],
        ),
        (
            "illustrations",
            &[
                "id",
                "session_id",
                "item_id",
                "view_id",
                "drawing_id",
                "source_photo_id",
                "state",
                "approved",
                "reason",
                "geometry",
                "human_points",
                "values_snapshot",
                "webp_sha",
                "changed_at",
                "approved_by",
                "lines_snapshot",
                "export_shape",
                "layout_version",
                "not_on_piece",
                "framing",
                // DS5 (`ensure_delivered_format_columns`, MC-DI13): the delivered file's format
                // and the sheet key.
                "file_format",
                "sheet_key",
            ],
        ),
        // ID4 (`ensure_illustrator_tables`): one row per uploaded drawing version.
        (
            "illustration_links",
            &[
                "illustration_id",
                "integration",
                "item_id",
                "role",
                "webp_sha",
                "external_id",
                "upload_state",
                "updated_at",
            ],
        ),
        // IC4 (`ensure_illustrator_tables`, TP1): the photographer's tap on the piece, per photo.
        (
            "illustration_taps",
            &["photo_id", "x", "y", "composition_rev", "tapped_at"],
        ),
        // UCm (`ensure_illustrator_tables`, §4.4): the owner's chosen shot per (session, view).
        (
            "illustration_shot_choices",
            &["session_id", "view_id", "photo_id", "chosen_at"],
        ),
        (
            "publish_runs",
            &[
                "id",
                "integration",
                "created_at",
                "confirmed_at",
                "confirmed_summary",
            ],
        ),
        (
            "publish_items",
            &[
                "id",
                "run_id",
                "session_id",
                "create_item",
                "title",
                "frozen_main",
                "frozen_condition",
                "frozen_attributes",
                "announced_removals",
                "confirmed_change_seq",
                "step",
                "failed_step",
                "uploaded",
                "total",
                "error",
                "finished_at",
                "frozen_item_type",
                // H4 (migration 021): the details-only publish.
                "details_only",
                "frozen_attribute_origin",
                "pending_conflicts",
                "resolved_attributes",
                "released_at",
                // MG7 (`ensure_work_tables`, which runs before the illustrator's step): the
                // photographer frozen at confirmation (R-MG8).
                "frozen_worker",
                // ID4 (`ensure_illustrator_tables`): the drawings a confirmed publish sends.
                "frozen_illustrations",
            ],
        ),
        (
            "research_feedback",
            &[
                "id",
                "item_id",
                "key",
                "suggested_value",
                "confidence",
                "final_value",
                "action",
                "at",
                "step_token",
            ],
        ),
        (
            "jobs",
            &[
                "id",
                "kind",
                "target",
                "payload",
                "status",
                "attempts",
                "next_attempt_at",
                "error",
                "created_at",
                "updated_at",
            ],
        ),
        (
            "notifications",
            &["id", "session_id", "run_id", "kind", "text", "created_at"],
        ),
        (
            "camera_exposures",
            &[
                "id",
                "capture_id",
                "exposed_at",
                "initiated",
                "session_id",
                "status",
                "expected_files",
                "created_at",
                // LV2 (`ensure_live_columns`): the exposure's current-shot binding.
                "shot_bound",
                "shot_container_id",
                // SC1 (`ensure_studio_tables`): `plate` marks the wide plate's exposure.
                "kind",
            ],
        ),
        (
            "camera_deliveries",
            &[
                "id",
                "exposure_id",
                "camera_filename",
                "file_key",
                "sha256",
                "size",
                "via",
                "completed_at",
                "association",
                "outcome",
                "session_id",
                "written_path",
                "final_path",
                "state",
                "created_at",
            ],
        ),
        // P62 (010_retention.sql): the keep-files pin, the clearing time, the archived images.
        // H1 (020_remote_items.sql): bring-back and remote-read times, each picture's size.
        (
            "item_retention",
            &[
                "item_id",
                "keep_files",
                "cleared_at",
                "restored_at",
                "remote_checked_at",
                "blocked_reason",
                "blocked_seq",
                "blocked_missing",
                // MG3 (`ensure_work_tables`): the write-once shop-pictures fact (MC-MG10 (c)).
                "shop_pictures_at",
            ],
        ),
        (
            "archived_images",
            &["item_id", "role", "position", "media_id", "url", "bytes"],
        ),
        // P65 (011_item_stock.sql): the stock a new item is created with, and the frozen copy.
        (
            "item_stock",
            &[
                "item_id",
                "integration",
                "location_id",
                "location_name",
                "quantity",
            ],
        ),
        (
            "publish_item_stock",
            &[
                "publish_item_id",
                "location_id",
                "location_name",
                "quantity",
            ],
        ),
        // P66 (changelog 46 (2)): when a photo was denied and when its files were deleted.
        (
            "photo_denials",
            &["photo_id", "denied_at", "files_deleted_at"],
        ),
        // P67 (changelog 46 (3), (4)): saved values per item type and field, and the title last
        // read from the linked product.
        (
            "attribute_saved_values",
            &["item_type", "key", "value", "saved_at"],
        ),
        ("item_remote_titles", &["item_id", "integration", "title"]),
        // R7·U1 (`master_plan_research.md` §6.4): the engine's five tables, created by
        // `psm_research::schema::ensure` when the app opens.
        (
            "research_runs",
            &[
                "id",
                "item_id",
                "session_id",
                "trigger",
                "state",
                "stage_reached",
                "queued_at",
                "started_at",
                "finished_at",
                "cost_micro_usd",
                "settings_snapshot",
                "form_snapshot",
                "input_snapshot",
                "error",
            ],
        ),
        (
            "research_steps",
            &[
                "id",
                "run_id",
                "seq",
                "stage",
                "kind",
                "summary",
                "detail",
                "source_url",
                "source_title",
                "photo_ids",
                "field_keys",
                "created_at",
            ],
        ),
        (
            "research_calls",
            &[
                "id",
                "run_id",
                "stage",
                "unit_key",
                "attempt",
                "provider",
                "model",
                "effort",
                "state",
                "request",
                "response",
                "usage",
                "cost_micro_usd",
                "started_at",
                "finished_at",
                "duration_ms",
                "error_class",
                "error_text",
                "redaction_hit",
            ],
        ),
        (
            "research_call_costs",
            &[
                "id",
                "call_id",
                "run_id",
                "session_id",
                "deleted_session",
                "source",
                "stage",
                "started_at",
                "cost_micro_usd",
            ],
        ),
        (
            "research_outbound",
            &[
                "id", "run_id", "call_id", "photo_id", "provider", "sent_at", "sha256",
            ],
        ),
        (
            "research_stage_outputs",
            &[
                "run_id",
                "stage",
                "unit_key",
                "fingerprint",
                "output",
                "reused_from_run_id",
                "committed_at",
            ],
        ),
        // W2 (`master_plan_writer.md` §4 Storage): the writer's findings and questions, created
        // by `psm_research::schema::ensure` beside the engine's tables.
        (
            "writer_findings",
            &[
                "id",
                "item_id",
                "session_id",
                "run_id",
                "kind",
                "type",
                "keys",
                "text_field",
                "identity",
                "text",
                "mode",
                "state",
                "answer",
                "created_at",
                "resolved_at",
            ],
        ),
        (
            "shooting_templates",
            &["id", "item_type", "type_key", "created_at", "updated_at"],
        ),
        (
            "template_containers",
            &[
                "id",
                "template_id",
                "final_no",
                "shoot_no",
                "example_file",
                "split",
                "shape",
                "zoom",
                "name",
                "description",
                // CR7 (`ensure_template_columns`): the shot's frame position.
                "frame_x",
                "frame_y",
                // NE6 (`ensure_template_columns`): the look the shot names.
                "look_id",
                // SC3 (`ensure_studio_tables`): the shot's clean-up preset.
                "cleanup",
            ],
        ),
        (
            "photo_places",
            &[
                "photo_id",
                "slot",
                "place_by_hand",
                "frame_by_hand",
                "released",
                "key_at",
                "key_name",
                "pending_zoom",
                // LV2 (`ensure_live_columns`): the photo's binding at arrival.
                "shot_bound",
                "shot_container_id",
                // CR7 (`ensure_template_columns`): the pending frame position beside `pending_zoom`.
                "pending_frame_x",
                "pending_frame_y",
            ],
        ),
        // CR8 (`ensure_template_rule_tables`): property rules on a template and the rule a
        // session's slots were written with.
        (
            "template_rules",
            &[
                "id",
                "template_id",
                "position",
                "name",
                "auto_name",
                "created_at",
                "updated_at",
                // CR10 ET6: a set's own orders.
                "final_order",
                "shoot_order",
            ],
        ),
        (
            "template_rule_conditions",
            &[
                "id",
                "rule_id",
                "position",
                "integration",
                "key",
                "kind",
                "test",
                "rule_values",
                "unit",
                // CR19 NC8: the exact test beside the old-readable `test`.
                "test_exact",
            ],
        ),
        (
            "template_rule_changes",
            &[
                "rule_id",
                "container_id",
                "left_out",
                "split",
                "shape",
                "zoom",
                "frame_x",
                "frame_y",
                "example_file",
                "name",
                "description",
                // NE6 (`ensure_template_rule_tables`): the set's look of the type shot.
                "look_id",
                // SC3 (`ensure_studio_tables`): the set's clean-up of the type shot.
                "cleanup",
            ],
        ),
        (
            "template_rule_shots",
            &[
                "id",
                "rule_id",
                "example_file",
                "name",
                "description",
                "split",
                "shape",
                "zoom",
                "frame_x",
                "frame_y",
                "final_after",
                "final_rank",
                "shoot_after",
                "shoot_rank",
                // NE6 (`ensure_template_rule_tables`): the added shot's look.
                "look_id",
                // SC3 (`ensure_studio_tables`): the added shot's clean-up preset.
                "cleanup",
            ],
        ),
        (
            "session_template_rules",
            &["session_id", "rule_id", "slots"],
        ),
        // CR11 CP1 (`ensure_template_rule_tables`): one comparison per card per set.
        (
            "template_comparisons",
            &[
                "template_id",
                "rule_id",
                "container_id",
                "other_template_id",
                "other_rule_id",
                "other_container_id",
                "created_at",
            ],
        ),
        // CR14 QP2 (`ensure_quick_pictures`): the live frame kept at each exposure.
        (
            "quick_pictures",
            &[
                "exposure_id",
                "file",
                "width",
                "height",
                "seq",
                "age_ms",
                "created_at",
            ],
        ),
        // CR16 QF1 (`ensure_held_framings`): the framing held on an exposure's quick picture.
        (
            "held_framings",
            &[
                "exposure_id",
                "values_json",
                "revision",
                "photo_id",
                "photo_revision",
                "updated_at",
            ],
        ),
        // LV2 (`ensure_live_columns`): one row per paired phone (only the token's hash).
        (
            "phone_pairings",
            &[
                "id",
                "name",
                "token_sha256",
                "created_at",
                "last_seen_at",
                "revoked_at",
            ],
        ),
        (
            "session_changes",
            &["id", "session_id", "seq", "kind", "raw_path", "at"],
        ),
        (
            "saved_pages",
            &["id", "item_id", "url", "title", "saved_at"],
        ),
        // C1 (migration 019): the conversations copy, its sync state and the outbox.
        (
            "conversation_sync",
            &[
                "id",
                "state",
                "store_id",
                "store_name",
                "shop_domain",
                "server",
                "visible_stores",
                "cursor",
                "first_sync_done",
                "last_ok_at",
                "last_error",
                "last_error_at",
                // L1 (migration 022): whether the saved key may read labels.
                "labels_access",
            ],
        ),
        (
            "conversations",
            &[
                "id",
                "store_id",
                "product_id",
                "sku",
                "product_title",
                "topic",
                "blocking",
                "status",
                "resolved_by",
                "created_at",
                "updated_at",
                "last_activity_at",
                "read_mark",
            ],
        ),
        (
            "conversation_messages",
            &[
                "id",
                "conversation_id",
                "position",
                "author_kind",
                "author_name",
                "text",
                "quote",
                "reply_to",
                "attachments",
                "created_at",
                "edited_at",
            ],
        ),
        // MG3 (`ensure_work_tables`): accepted task work and the stored work reference.
        (
            "work_items",
            &[
                "item_id",
                "task_first_at",
                "task_last_at",
                "work_ref",
                "work_ref_at",
            ],
        ),
        // MG7 (`ensure_work_tables`): the completion outbox (MC-MG12 §3).
        (
            "work_completions",
            &[
                "id",
                "session_id",
                "item_id",
                "session_ref",
                "worker_id",
                "item_ref",
                "work_ref",
                "untracked",
                "state",
                "attempts",
                "next_at",
                "held_reason",
                "result",
                "final_at",
                "created_at",
            ],
        ),
        // MGCb (`ensure_work_tables`): the last launch reconciliation's instance id (one row).
        ("work_instance", &["id", "instance_id", "launched_at"]),
        (
            "conversation_outbox",
            &[
                "client_mutation_id",
                "conversation_id",
                "text",
                "reply_to",
                "attachment_media_ids",
                "state",
                "failure",
                "server_message_id",
                "created_at",
                "updated_at",
            ],
        ),
        // NE1 (`ensure_develop_tables`): camera baselines, looks and their revisions, the session layer.
        (
            "camera_baselines",
            &[
                "camera_key",
                "rev",
                "calibration",
                "tone_curve",
                "chart_edition",
                "delta_e_mean",
                "delta_e_max",
                "created_at",
            ],
        ),
        (
            "looks",
            &[
                "id",
                "name",
                "reference_photo_id",
                "removed_at",
                "created_at",
            ],
        ),
        (
            "look_revisions",
            &[
                "look_id",
                "rev",
                "global",
                "subject",
                "background",
                "matched",
                "created_at",
            ],
        ),
        (
            "session_develop",
            &["session_id", "rev", "overrides", "created_at"],
        ),
        // NE4 (`ensure_develop_tables`): every photo's develop row (PC-1); `raw_info` caches
        // the engine's report on the RAW (camera key, frame size).
        (
            "photo_develop",
            &[
                "photo_id",
                "source",
                "look_id",
                "overrides",
                "by_hand",
                "pin_state",
                "baseline_rev",
                "look_rev",
                "session_rev",
                "engine",
                "resolved_json",
                "resolved_hash",
                "analysis_key",
                "adjusted_gen",
                "rendered_gen",
                "retouch_gen",
                "render_key",
                "preview_path",
                "thumbnail_path",
                "raw_info",
                "updated_at",
            ],
        ),
        // NE14 (`ensure_develop_tables`): render timings and failed develops for the readiness
        // report (PC-9).
        ("develop_measures", &["id", "kind", "ms", "at"]),
        // SC1 (`ensure_studio_tables`): the studio's sets, their plates, each plate's source RAW
        // and each Retake wide plate (book `10M` MC-SR7, master plan §4.4).
        (
            "studio_sets",
            &[
                "id",
                "name",
                "active",
                "rev",
                "set_region",
                "reference_white",
                "even_background",
                "methods",
                "created_at",
            ],
        ),
        (
            "plates",
            &[
                "id",
                "set_id",
                "shot_key",
                "kind",
                "file",
                "raw_hash",
                "camera_key",
                "focal_mm",
                "captured_at",
                "superseded_by",
            ],
        ),
        ("plate_sources", &["path", "raw_hash", "plate_id"]),
        (
            "plate_arms",
            &[
                "id",
                "set_id",
                "session_id",
                "armed_at",
                "ended_at",
                "ended_by",
            ],
        ),
        (
            "plate_registrations",
            &[
                "photo_id", "plate_id", "key", "outcome", "h", "rms", "inliers", "matches", "at",
                // SC11: the registration's analysis extents (coverage beyond the frame).
                "plate_w", "plate_h", "photo_w", "photo_h",
            ],
        ),
        // SC3 (`ensure_studio_tables`): the set's roller kinds and each photo's clean-up row.
        (
            "roller_kinds",
            &[
                "id",
                "set_id",
                "name",
                "role",
                "height_mm",
                "finders",
                "params",
                "threshold",
                "rev",
            ],
        ),
        (
            "photo_cleanup",
            &[
                "photo_id",
                "set_id",
                "enabled",
                "marks",
                "rev",
                "decision_key",
                "result_hash",
                "status",
                "reasons",
                "found",
                "methods",
                "plate_id",
                "wide_plate_id",
                "calibration_rev",
                "engine",
                "updated_at",
                "even_override",
                "pinned",
                "pinned_evening",
            ],
        ),
        // SC7 (`ensure_studio_tables`): each set's contact-shadow calibration revisions.
        ("studio_calibration", &["set_id", "rev", "contact_shadow"]),
    ];
    let actual_tables: BTreeSet<String> = conn.prepare("SELECT name FROM sqlite_master WHERE type='table' AND name NOT LIKE 'sqlite_%' AND name NOT LIKE '__rusqlite_%'").unwrap().query_map([], |r| r.get(0)).unwrap().map(Result::unwrap).collect();
    let expected_tables: BTreeSet<String> = expected
        .iter()
        .map(|(name, _)| (*name).to_owned())
        .collect();
    assert_eq!(actual_tables, expected_tables);
    for (table, columns) in expected {
        let actual: Vec<String> = conn
            .prepare(&format!("PRAGMA table_info({table})"))
            .unwrap()
            .query_map([], |r| r.get(1))
            .unwrap()
            .map(Result::unwrap)
            .collect();
        assert_eq!(actual, *columns, "{table}");
    }
}

#[test]
fn c1b_unassigned_is_one_null_item_session() {
    let app = TestApp::new().unwrap();
    let unassigned = app.sessions().unassigned().unwrap();
    assert_eq!(unassigned.session.id, 1);
    assert_eq!(unassigned.session.item_id, None);
    let conn = Connection::open(app.app.paths.db()).unwrap();
    let count: i64 = conn
        .query_row(
            "SELECT COUNT(*) FROM sessions WHERE item_id IS NULL",
            [],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(count, 1);
}

#[test]
fn c2a_canon_normalizes_nfd_filename() {
    let dir = tempfile::tempdir().unwrap();
    let nfc = dir.path().join("caf\u{e9}.ARW");
    fs::write(&nfc, b"raw").unwrap();
    let nfd = dir.path().join("cafe\u{301}.ARW");
    assert_eq!(canon(&nfd).unwrap(), canon(&nfc).unwrap());
    let result = canon(&nfd).unwrap();
    assert_eq!(result, result.nfc().collect::<String>());
}

#[test]
fn c2b_canon_converges_tmp_private_tmp() {
    let dir = tempfile::tempdir_in("/tmp").unwrap();
    let path = dir.path().join("x.ARW");
    fs::write(&path, b"raw").unwrap();
    let private = Path::new("/private").join(path.strip_prefix("/").unwrap());
    assert_eq!(canon(&path).unwrap(), canon(&private).unwrap());
}

#[test]
fn c2c_canon_rejects_relative() {
    assert!(matches!(
        canon(Path::new("Capture/x.ARW")),
        Err(Error::RelativePath)
    ));
}

#[test]
fn c2d_canon_uses_disk_case() {
    let dir = tempfile::tempdir().unwrap();
    let disk = dir.path().join("Foo.ARW");
    let lower = dir.path().join("foo.arw");
    fs::write(&disk, b"raw").unwrap();
    if !lower.exists() {
        eprintln!("skip C2(d): temporary volume is case-sensitive");
        return;
    }
    assert_eq!(canon(&lower).unwrap(), canon(&disk).unwrap());
    assert!(canon(&lower).unwrap().ends_with("/Foo.ARW"));
}

#[test]
fn c2e_canon_resolves_parent_but_keeps_file_symlink() {
    use std::os::unix::fs::symlink;
    let dir = tempfile::tempdir().unwrap();
    let real = dir.path().join("real");
    fs::create_dir(&real).unwrap();
    fs::write(real.join("y.ARW"), b"raw").unwrap();
    symlink("y.ARW", real.join("x.ARW")).unwrap();
    symlink("real", dir.path().join("link")).unwrap();
    assert_eq!(
        canon(&dir.path().join("link/x.ARW")).unwrap(),
        format!("{}/x.ARW", real.canonicalize().unwrap().display())
    );
}

#[test]
fn c2f_canon_removes_parent_dotdot_and_trailing_slash() {
    let dir = tempfile::tempdir().unwrap();
    fs::create_dir(dir.path().join("a")).unwrap();
    fs::create_dir(dir.path().join("b")).unwrap();
    fs::write(dir.path().join("b/x.ARW"), b"raw").unwrap();
    let input = format!("{}/a/../b/x.ARW/", dir.path().display());
    assert_eq!(
        canon(Path::new(&input)).unwrap(),
        canon(&dir.path().join("b/x.ARW")).unwrap()
    );
}

#[test]
fn c3a_store_deduplicates_normalized_raw_path() {
    let app = TestApp::new().unwrap();
    let session = item_session(&app, "SKU");
    assert_eq!(session, 2);
    let nfc = app.dir.path().join("caf\u{e9}.ARW");
    let nfd = app.dir.path().join("cafe\u{301}.ARW");
    fs::write(&nfc, b"raw").unwrap();
    let first = photo(&app, &nfd, session, None);
    let second = photo(&app, &nfc, session, None);
    assert_eq!(first.id, second.id);
    assert_eq!(first.raw_path, canon(&nfc).unwrap());
    assert_eq!(app.sessions().get(session).unwrap().photo_count, 1);
}

#[test]
fn c4a_sha256_streams_without_changing_raw() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("five-mib.ARW");
    let mut bytes = vec![0u8; 5 * 1024 * 1024];
    let mut state = 0x1234_5678u32;
    for byte in &mut bytes {
        state ^= state << 13;
        state ^= state >> 17;
        state ^= state << 5;
        *byte = state as u8;
    }
    fs::write(&path, &bytes).unwrap();
    let modified = fs::metadata(&path).unwrap().modified().unwrap();
    let expected: String = Sha256::digest(&bytes)
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect();
    let actual = sha256_file(&path).unwrap();
    assert_eq!(actual.len(), 64);
    assert_eq!(actual, expected);
    assert_eq!(fs::read(&path).unwrap(), bytes);
    assert_eq!(fs::metadata(&path).unwrap().modified().unwrap(), modified);
}

#[test]
fn c4b_changed_raw_sets_integrity_without_rehashing_record() {
    let app = TestApp::new().unwrap();
    let path = app.dir.path().join("changed.ARW");
    fs::write(&path, b"original").unwrap();
    let hash = sha256_file(&path).unwrap();
    let stored = photo(&app, &path, item_session(&app, "A"), Some(hash.clone()));
    use std::io::Write;
    fs::OpenOptions::new()
        .append(true)
        .open(&path)
        .unwrap()
        .write_all(b"changed")
        .unwrap();
    assert_eq!(
        IntegrityCheck::new(app.store()).verify(stored.id).unwrap(),
        Integrity::RawChanged
    );
    let stored = app.store().photo(stored.id).unwrap();
    assert_eq!(stored.integrity, Integrity::RawChanged);
    assert_eq!(stored.raw_hash, Some(hash));
}

#[test]
fn c4c_missing_raw_sets_integrity_without_rehashing_record() {
    let app = TestApp::new().unwrap();
    let path = app.dir.path().join("missing.ARW");
    fs::write(&path, b"original").unwrap();
    let hash = sha256_file(&path).unwrap();
    let stored = photo(&app, &path, item_session(&app, "A"), Some(hash.clone()));
    fs::remove_file(path).unwrap();
    assert_eq!(
        IntegrityCheck::new(app.store()).verify(stored.id).unwrap(),
        Integrity::RawMissing
    );
    let stored = app.store().photo(stored.id).unwrap();
    assert_eq!(stored.integrity, Integrity::RawMissing);
    assert_eq!(stored.raw_hash, Some(hash));
}

#[test]
fn c4d_unchanged_raw_stays_ok() {
    let app = TestApp::new().unwrap();
    let path = app.dir.path().join("good.ARW");
    fs::write(&path, b"original").unwrap();
    let hash = sha256_file(&path).unwrap();
    let stored = photo(&app, &path, item_session(&app, "A"), Some(hash));
    assert_eq!(
        IntegrityCheck::new(app.store()).verify(stored.id).unwrap(),
        Integrity::Ok
    );
    assert_eq!(
        app.store().photo(stored.id).unwrap().integrity,
        Integrity::Ok
    );
}

#[test]
fn c5a_folder_key_replaces_non_ascii_and_spaces() {
    assert_eq!(folder_key("Ab c/é.1").unwrap(), "Ab_c__.1");
}

#[test]
fn c5b_folder_key_replaces_leading_dot_or_underscore() {
    assert_eq!(folder_key(".hidden").unwrap(), "-hidden");
    assert_eq!(folder_key("_x").unwrap(), "-x");
}

#[test]
fn c5c_folder_key_enforces_length() {
    assert!(matches!(folder_key(""), Err(Error::InvalidValue(_))));
    assert!(matches!(
        folder_key(&"a".repeat(101)),
        Err(Error::InvalidValue(_))
    ));
    assert_eq!(folder_key(&"a".repeat(100)).unwrap(), "a".repeat(100));
}

#[test]
fn c5d_create_refuses_case_insensitive_folder_collision() {
    let app = TestApp::new().unwrap();
    app.items().create_local("abc", "A", "Chair", None).unwrap();
    let collision = app.items().create_local("ABC", "B", "Chair", None);
    assert!(
        matches!(collision, Err(Error::SkuCollision { existing_sku }) if existing_sku == "abc")
    );
    let second = app
        .items()
        .create_local("abd", "C", "Chair", None)
        .unwrap()
        .0;
    assert_eq!(second.id, 2);
    let conn = Connection::open(app.app.paths.db()).unwrap();
    let count: i64 = conn
        .query_row("SELECT COUNT(*) FROM items", [], |r| r.get(0))
        .unwrap();
    assert_eq!(count, 2);
}

#[test]
fn c6a_create_local_creates_one_session_at_clock_time() {
    let app = TestApp::new().unwrap();
    app.clock.advance(1234);
    let (item, session) = app
        .items()
        .create_local("A", "A chair", "Chair", None)
        .unwrap();
    assert_eq!(item.origin, ItemOrigin::Local);
    assert_eq!(session.session.item_id, Some(item.id));
    assert_eq!(item.created_at, app.clock.now_ms());
    let conn = Connection::open(app.app.paths.db()).unwrap();
    let count: i64 = conn
        .query_row(
            "SELECT COUNT(*) FROM sessions WHERE item_id=?1",
            [item.id],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(count, 1);
}

#[test]
fn c6b_sku_change_freezes_key_after_first_photo_and_checks_stored_key() {
    let app = TestApp::new().unwrap();
    let (item, session) = app
        .items()
        .create_local("A", "A chair", "Chair", None)
        .unwrap();
    let first = app
        .items()
        .update_identity(item.id, Some("B"), None)
        .unwrap();
    assert_eq!(
        (&first.sku, &first.folder_key),
        (&"B".to_owned(), &"B".to_owned())
    );
    let path = app.dir.path().join("photo.ARW");
    fs::write(&path, b"raw").unwrap();
    photo(&app, &path, session.session.id, None);
    let second = app
        .items()
        .update_identity(item.id, Some("C"), None)
        .unwrap();
    assert_eq!(
        (&second.sku, &second.folder_key),
        (&"C".to_owned(), &"B".to_owned())
    );
    let other = app
        .items()
        .create_local("X", "Another", "Chair", None)
        .unwrap()
        .0;
    let result = app.items().update_identity(other.id, Some("b"), None);
    assert!(matches!(result, Err(Error::SkuCollision { existing_sku }) if existing_sku == "C"));
    assert_eq!(app.store().item(other.id).unwrap().sku, "X");
}

#[test]
fn c7a_item_and_session_timestamps_are_integer_milliseconds() {
    let app = TestApp::new().unwrap();
    app.clock.advance(1_761_400_000_123);
    let (item, session) = app
        .items()
        .create_local("A", "Chair", "Seating", None)
        .unwrap();
    assert_eq!(item.created_at, 1_761_400_000_123);
    assert_eq!(session.session.created_at, 1_761_400_000_123);
    assert_eq!(session.session.last_activity_at, 1_761_400_000_123);
}
