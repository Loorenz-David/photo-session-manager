-- CR32 (DB1, book 11 "The app's database stays fast as it grows" rule 1): the indexes the app's
-- frequent questions need, for tables a numbered migration made. Only CREATE INDEX IF NOT EXISTS.
CREATE INDEX IF NOT EXISTS jobs_due ON jobs(status, next_attempt_at);
CREATE INDEX IF NOT EXISTS jobs_kind_due ON jobs(kind, status, next_attempt_at);
CREATE INDEX IF NOT EXISTS jobs_target ON jobs(target, kind);
CREATE INDEX IF NOT EXISTS photos_raw_path ON photos(raw_path);
CREATE INDEX IF NOT EXISTS sessions_item ON sessions(item_id);
CREATE INDEX IF NOT EXISTS publish_items_session ON publish_items(session_id);
CREATE INDEX IF NOT EXISTS publish_items_step ON publish_items(step);
CREATE INDEX IF NOT EXISTS photo_links_item ON photo_links(item_id);
CREATE INDEX IF NOT EXISTS notifications_session ON notifications(session_id);
CREATE INDEX IF NOT EXISTS attribute_values_key ON attribute_values(key);
CREATE INDEX IF NOT EXISTS camera_exposures_session ON camera_exposures(session_id, exposed_at);
CREATE INDEX IF NOT EXISTS camera_deliveries_exposure ON camera_deliveries(exposure_id);
CREATE INDEX IF NOT EXISTS camera_deliveries_session ON camera_deliveries(session_id);
CREATE INDEX IF NOT EXISTS camera_deliveries_state_completed ON camera_deliveries(state, completed_at);
CREATE INDEX IF NOT EXISTS photo_denials_files_deleted_at ON photo_denials(files_deleted_at, denied_at);
CREATE INDEX IF NOT EXISTS item_retention_cleared_at ON item_retention(cleared_at, item_id);
CREATE INDEX IF NOT EXISTS template_containers_template_id ON template_containers(template_id);
CREATE INDEX IF NOT EXISTS attribute_values_provenance_status_item ON attribute_values(provenance, ai_status, item_id);
CREATE INDEX IF NOT EXISTS item_links_integration_item ON item_links(integration, item_id);
CREATE INDEX IF NOT EXISTS items_folder_key ON items(folder_key);
CREATE INDEX IF NOT EXISTS sessions_unpublished ON sessions(published_at, id);
CREATE INDEX IF NOT EXISTS jobs_payload_photo_id ON jobs(CASE WHEN json_valid(payload) THEN json_extract(payload,'$.photo_id') END);
CREATE INDEX IF NOT EXISTS conversation_outbox_state ON conversation_outbox(state, created_at);
CREATE INDEX IF NOT EXISTS items_sku_lower ON items(lower(sku));
