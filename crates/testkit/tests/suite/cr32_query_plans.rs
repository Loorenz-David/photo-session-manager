//! CR32·U1 (DB1, book 11 "The app's database stays fast as it grows" rule 1): every SQL statement
//! the app's code holds is planned by the bundled SQLite on a year-sized database; a read of a
//! whole growing table or an automatic index fails the suite unless a list below names it.
//!
//! `cargo test -p psm-testkit --test suite -- --nocapture cr32_query_plans::` prints the report.
use proc_macro2::{TokenStream, TokenTree};
use psm_infra::{paths::AppPaths, sqlite::store::SqliteStore};
use rusqlite::Connection;
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    path::{Path, PathBuf},
    sync::OnceLock,
};
use syn::{
    Attribute, Expr, ImplItem, Item, Lit, TraitItem,
    visit::{self, Visit},
};

/// DB1 (d): the app's code (not the research tool, the illustrate crate or the tests).
pub const ROOTS: &[&str] = &[
    "crates/core/src",
    "crates/infra/src",
    "crates/integrations/src",
    "crates/research/src",
    "apps/desktop/src-tauri/src",
];

/// DB1 (e): tables that grow with work (table, why).
pub const GROWING: &[(&str, &str)] = &[
    (
        "camera_baselines",
        "a row per calibration revision for a camera",
    ),
    ("looks", "a row per look the owner creates"),
    ("look_revisions", "a row per saved change to a look"),
    (
        "session_develop",
        "a row per saved session adjustment revision",
    ),
    ("photo_develop", "a row per photo (NE4, PC-1)"),
    (
        "develop_measures",
        "a row per native render and failure, the newest 5 000 of each kind (NE14, PC-9)",
    ),
    ("jobs", "a row per background task (several per photo)"),
    ("photos", "a row per capture"),
    ("sessions", "a row per session (~60 a week)"),
    ("items", "a row per item (one per session)"),
    ("item_links", "a row per item linked to the shop"),
    ("photo_links", "a row per photo published"),
    ("compositions", "a row per photo"),
    ("raw_state", "a row per RAW file"),
    ("photo_places", "a row per placed photo"),
    ("photo_denials", "a row per denied photo"),
    ("attribute_values", "a row per field of every item"),
    ("publish_runs", "a row per publish"),
    ("publish_items", "a row per item of every publish"),
    ("publish_item_stock", "stock rows of every publish item"),
    ("notifications", "a row per publish notice"),
    ("item_retention", "a row per item whose files were cleared"),
    ("archived_images", "a row per image of every cleared item"),
    ("item_stock", "stock rows of every item"),
    (
        "item_remote_titles",
        "a row per item checked against the shop",
    ),
    ("camera_exposures", "a row per shutter release"),
    ("camera_deliveries", "a row per file the camera delivered"),
    (
        "held_framings",
        "a row per exposure framed before its photo",
    ),
    (
        "capture_events",
        "a row per Capture One hook event (~15 a photo)",
    ),
    ("saved_pages", "a row per page kept for an item"),
    ("conversations", "a row per shop conversation"),
    (
        "conversation_messages",
        "every message of every conversation",
    ),
    ("conversation_outbox", "a row per message sent from the Mac"),
    (
        "research_runs",
        "a row per research, writer, look or drawing run",
    ),
    ("research_steps", "steps of every run"),
    ("research_calls", "a row per provider call"),
    (
        "research_call_costs",
        "a row per priced provider call (kept for spending)",
    ),
    ("research_outbound", "a row per photo sent to a provider"),
    ("research_stage_outputs", "outputs of every run's stages"),
    ("research_feedback", "a row per value the owner corrected"),
    ("writer_findings", "a row per writer finding of every item"),
    (
        "work_items",
        "a row per item a photographer's task work was booked on (MG3)",
    ),
    (
        "work_completions",
        "a row per publish commit owed to the work tracker; finals kept 30 days (MG7)",
    ),
    ("illustration_drawings", "a row per drawing made"),
    ("illustrations", "a row per drawn view of every session"),
    ("illustration_links", "a row per drawing shown on a photo"),
    ("illustration_taps", "a row per photo tapped for a drawing"),
    // UCm (§4.4): keyed by (session, view); read per session (`shot_choices`).
    (
        "illustration_shot_choices",
        "a row per view whose shot the owner chose",
    ),
    (
        "session_template_rules",
        "a row per session that uses a rule",
    ),
    // SC1 (projection L10): each Retake wide plate adds an arm, and each plate a row and its source.
    ("plates", "a row per plate taken (SC1)"),
    ("plate_sources", "a row per plate's source RAW (SC1)"),
    ("plate_arms", "a row per Retake wide plate pressed (SC1)"),
    (
        "plate_registrations",
        "a row per photo and wide plate aligned (SC2)",
    ),
    (
        "photo_cleanup",
        "a row per photo the person marked or switched (SC3)",
    ),
];

/// DB1 (e): tables bounded by what the owner sets up, not by work (table, why).
pub const SETTLED: &[(&str, &str)] = &[
    ("settings", "one row per setting key"),
    ("studio_sets", "the studio sets the owner sets up (SC1)"),
    (
        "roller_kinds",
        "the roller kinds the owner sets up per set (SC3)",
    ),
    (
        "work_instance",
        "one row: the last launch's instance id (MGCb)",
    ),
    ("attribute_definitions", "the shop's field schema"),
    (
        "attribute_definition_links",
        "the shop's field schema per type",
    ),
    ("attribute_presets", "saved values per item type and group"),
    (
        "attribute_saved_values",
        "values the owner saved for reuse per field",
    ),
    (
        "shooting_templates",
        "shooting templates, one per item type",
    ),
    ("template_containers", "the shots of the shooting templates"),
    ("template_rules", "the property rules of the templates"),
    ("template_rule_shots", "the shots of the property rules"),
    (
        "template_rule_conditions",
        "the conditions of the property rules",
    ),
    ("template_rule_changes", "the edits of the property rules"),
    ("template_comparisons", "the comparisons set up per type"),
    (
        "dimension_guide_set_views",
        "the guide sets set up per type",
    ),
    (
        "dimension_guide_set_dimensions",
        "the guide sets set up per type",
    ),
    (
        "dimension_guide_set_lines",
        "the guide sets set up per type",
    ),
    ("dimension_guide_set_changes", "the edits of the guide sets"),
    (
        "dimension_guide_dimensions",
        "the dimension guides set up per type",
    ),
    (
        "dimension_guide_views",
        "the dimension guides set up per type",
    ),
    (
        "dimension_guide_lines",
        "the dimension guides set up per type",
    ),
    (
        "dimension_guide_references",
        "the dimension guides set up per type",
    ),
    (
        "dimension_view_examples",
        "one example drawing per view and shot set up per type (VA3a)",
    ),
    (
        "dimension_line_drafts",
        "lines being drawn on the views set up per type, gone once confirmed (VA3a)",
    ),
    (
        "quick_pictures",
        "QP6 removes each row at its preview, or within 24 h: at most a day's shots",
    ),
    ("phone_pairings", "the paired phones"),
    ("conversation_sync", "one sync cursor per shop"),
    (
        "session_changes",
        "deleted at publish: bounded by the open sessions",
    ),
    (
        "studio_calibration",
        "a revision per contact-shadow calibration the owner runs on a set (SC7)",
    ),
];

/// DB1 (g): the kinds of a statement allowed to read a whole growing table.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum AllowKind {
    /// A list shown on purpose (the screen is named in the reason).
    List,
    /// Runs once per start, or once ever behind a flag.
    Start,
    /// DB4's size line and DB2's own walk, in the housekeeping thread.
    Housekeeping,
    /// A total over every row shown on purpose.
    Report,
}

/// DB1 (g): (file, text the statement contains, kind, reason).
pub const ALLOWED: &[(&str, &str, AllowKind, &str)] = &[
    (
        "crates/infra/src/sqlite/ensure.rs",
        "UPDATE item_retention SET shop_pictures_at = remote_checked_at",
        AllowKind::Start,
        "App open: MG3's shop-pictures fact backfill (MC-MG10 (c)), once ever: only in the open that adds the column",
    ),
    (
        "crates/infra/src/sqlite/conversations.rs",
        "SELECT i.sku, (SELECT s.id FROM sessions s WHERE s.item_id=i.id",
        AllowKind::List,
        "Pricing panel: its list of every conversation finds each one's session by SKU (09B §3)",
    ),
    (
        "crates/infra/src/sqlite/conversations.rs",
        "FROM conversations ORDER BY created_at, id",
        AllowKind::List,
        "Pricing panel: the list of every conversation (09B)",
    ),
    (
        "crates/infra/src/sqlite/labels.rs",
        "FROM items i ORDER BY i.id",
        AllowKind::List,
        "Labels page: every provider label row is matched to the local items (MC-L1.3)",
    ),
    (
        "crates/infra/src/sqlite/store.rs",
        "INSERT INTO compositions(photo_id,kind,shape,updated_at) SELECT",
        AllowKind::Start,
        "App open: compositions for photos that have none (backfill_compositions), once per start",
    ),
    (
        "crates/infra/src/sqlite/store.rs",
        "FROM compositions c WHERE c.state='ok' AND c.frame_w IS NOT NULL",
        AllowKind::Start,
        "App open: repair_compositions checks the stored framings, once per start",
    ),
    (
        "crates/infra/src/sqlite/store.rs",
        "FROM camera_exposures ORDER BY exposed_at,id",
        AllowKind::Report,
        "The whole capture ledger (exposures(None)); no app path asks it, only the suite's ledger checks",
    ),
    (
        "crates/infra/src/sqlite/store.rs",
        "SELECT id,sku,folder_key,barcode,item_type,title,origin,created_at,updated_at FROM items ORDER BY id",
        AllowKind::List,
        "New session's item search: every local item whose SKU, title or barcode contains the typed text (a substring match no index answers)",
    ),
    (
        "crates/infra/src/sqlite/store.rs",
        "FROM notifications n JOIN publish_items pi ON pi.run_id=n.run_id AND pi.session_id=n.session_id ORDER BY n.id DESC",
        AllowKind::List,
        "Notifications list over every session (the command without a session)",
    ),
    (
        "crates/infra/src/sqlite/store.rs",
        "SELECT s.id,i.sku,i.item_type,i.title,i.barcode FROM sessions s JOIN items i ON i.id=s.item_id WHERE s.id<>1 ORDER BY s.id",
        AllowKind::List,
        "Sessions page: every session",
    ),
    (
        "crates/infra/src/sqlite/store.rs",
        "SELECT (SELECT COUNT(*) FROM jobs),(SELECT COUNT(*) FROM photos)",
        AllowKind::Housekeeping,
        "DB4's db.size line: the housekeeping pass counts the jobs and photos (once a day)",
    ),
    (
        "crates/infra/src/sqlite/store.rs",
        "SELECT source, hook, payload FROM capture_events ORDER BY id",
        AllowKind::Report,
        "The whole hook log (event_rows); no app path asks it, only the suite's hook checks",
    ),
    (
        "crates/infra/src/sqlite/store.rs",
        "UPDATE raw_state SET adjusted_gen=adjusted_gen+1 WHERE EXISTS",
        AllowKind::Start,
        "mark_previews_stale_once: once ever, behind its setting flag",
    ),
    (
        "crates/research/src/illustrator/trigger.rs",
        "SELECT id FROM sessions WHERE item_id IS NOT NULL ORDER BY id",
        AllowKind::Start,
        "Illustrator: the runner's first turn after start looks at every session (DI5.2)",
    ),
    (
        "crates/research/src/illustrator/redo.rs",
        "SELECT id,item_id FROM sessions s WHERE published_at IS NOT NULL",
        AllowKind::Report,
        "Redo published drawings: the pass the owner starts counts and visits every published session with a drawing, once per press (DS9, MC-DI11)",
    ),
    (
        "crates/research/src/schema.rs",
        "SELECT c.id FROM research_calls c WHERE NOT EXISTS",
        AllowKind::Start,
        "Research schema upgrade: the cost ledger backfill, once ever",
    ),
    (
        "crates/research/src/schema.rs",
        "SELECT id,run_id,started_at FROM research_calls",
        AllowKind::Start,
        "Research schema upgrade: the cost ledger backfill, once ever",
    ),
    (
        "crates/research/src/schema.rs",
        "SELECT id,session_id,trigger,queued_at,started_at,cost_micro_usd FROM research_runs",
        AllowKind::Start,
        "Research schema upgrade: the cost ledger backfill, once ever",
    ),
    (
        "crates/research/src/spending.rs",
        "FROM research_call_costs ORDER BY id",
        AllowKind::Report,
        "Settings → AI spending: the totals over every cost row (SP4)",
    ),
    (
        "crates/research/src/spending.rs",
        "SELECT s.id, CASE WHEN i.item_type",
        AllowKind::Report,
        "Settings → AI spending: the names of the costliest sessions (SP4)",
    ),
    (
        "crates/research/src/store.rs",
        "FROM research_runs ORDER BY id",
        AllowKind::Report,
        "The research export the owner starts writes every run",
    ),
    (
        "crates/research/src/store.rs",
        "FROM research_runs WHERE trigger NOT IN ('browse','look','write','illustrate','setup') ORDER BY id",
        AllowKind::Report,
        "Every research run (runs(None)): only the research tool's export asks it; every app path names a session",
    ),
    (
        "crates/research/src/store.rs",
        "FROM research_outbound ORDER BY id",
        AllowKind::Report,
        "Every photo sent (outbound(None)); no app path asks it (the export reads per run)",
    ),
    (
        "crates/research/src/store.rs",
        "FROM research_calls ORDER BY id",
        AllowKind::Start,
        "MC-A11 purge (at launch, then at most hourly, only when a record expired): keeps the files a remaining call names; the records themselves last record_days",
    ),
    (
        "crates/infra/src/sqlite/develop.rs",
        "FROM photo_develop d JOIN photos p ON p.id=d.photo_id WHERE d.preview_path IS NOT NULL",
        AllowKind::Start,
        "NE4 Task 4: the missing native preview check, once per App build when an engine is bound (and when one is bound later)",
    ),
    (
        "crates/infra/src/sqlite/develop.rs",
        "SELECT id FROM looks WHERE removed_at IS NULL ORDER BY id",
        AllowKind::List,
        "Settings › Looks: the list of every look not removed (NE10 `looks_list`)",
    ),
    (
        "crates/infra/src/sqlite/develop.rs",
        "SELECT DISTINCT camera_key FROM camera_baselines ORDER BY camera_key",
        AllowKind::List,
        "Settings › Looks: the Camera baseline card lists every camera with a baseline (NE10 `baselines_list`)",
    ),
    (
        "crates/infra/src/sqlite/develop.rs",
        "OR EXISTS(SELECT 1 FROM photos p WHERE NOT EXISTS(SELECT 1 FROM photo_develop d WHERE d.photo_id=p.id))",
        AllowKind::Report,
        "Health: whether any photo still needs Capture One (NE12, MC-ND14 §5), asked only when `development.source` is native and no unpinned Capture One row exists; it stops at the first photo without a develop row",
    ),
    (
        "crates/infra/src/sqlite/develop.rs",
        "SELECT kind,ms,at FROM develop_measures ORDER BY id",
        AllowKind::Report,
        "Readiness report (NE14, PC-9): M-ND1's counts and M-ND4's p95 over every kept measure; the table keeps the newest 5 000 of each kind",
    ),
    (
        "crates/infra/src/sqlite/develop.rs",
        "SELECT raw_info FROM photo_develop WHERE raw_info IS NOT NULL ORDER BY photo_id DESC LIMIT 1",
        AllowKind::Report,
        "Readiness report (NE14, PC-9 M-ND2): the most recent photo's camera; it walks photo_develop's primary key newest first and stops at the first row with RAW facts (no index holds raw_info)",
    ),
    (
        "crates/infra/src/sqlite/studio.rs",
        "SELECT p.raw_path,c.decision_key FROM photo_cleanup c JOIN photos p ON p.id=c.photo_id WHERE c.decision_key IS NOT NULL",
        AllowKind::Housekeeping,
        "Storage budget (SC6 L10): the decision files of every row's current decision key are kept; read in the housekeeping thread only when the budget lists derived candidates under pressure",
    ),
];

/// DB1 (d): statements the check cannot plan (file, text the statement contains, reason).
pub const UNEXPLAINED: &[(&str, &str, &str)] = &[
    (
        "crates/infra/src/sqlite/ensure.rs",
        "INSERT INTO sqlite_sequence(name,seq) SELECT '{table}'",
        "the ensure step names the table whose sequence it seeds",
    ),
    (
        "crates/infra/src/sqlite/guide.rs",
        "DELETE FROM {table} WHERE set_id=?1",
        "a guide set's delete names each of its own (settled) tables in turn",
    ),
    (
        "crates/infra/src/sqlite/session_delete.rs",
        "DELETE FROM {table} WHERE item_id=?1",
        "the session delete names each dependent table of a fixed list in turn",
    ),
    (
        "crates/infra/src/sqlite/session_delete.rs",
        "DELETE FROM {table} WHERE photo_id IN",
        "the session delete names each dependent table of a fixed list in turn",
    ),
    (
        "crates/infra/src/sqlite/session_delete.rs",
        "DELETE FROM {table} WHERE run_id IN",
        "the session delete names each dependent table of a fixed list in turn",
    ),
    (
        "crates/infra/src/sqlite/session_delete.rs",
        "DELETE FROM {table} WHERE session_id IN",
        "the session delete names each dependent table of a fixed list in turn",
    ),
    (
        "crates/infra/src/sqlite/session_delete.rs",
        "UPDATE {table} SET session_id=NULL WHERE session_id=?1",
        "the session delete names each dependent table of a fixed list in turn",
    ),
    (
        "crates/infra/src/sqlite/store.rs",
        "SELECT COALESCE(MAX({rank}), -1) + 1 FROM template_rule_shots",
        "a rule's shot order names its rank column (settled table)",
    ),
    (
        "crates/infra/src/sqlite/store.rs",
        "SELECT DISTINCT s.rule_id FROM template_rule_shots s JOIN template_rules r",
        "a rule's shot order names its column (settled tables)",
    ),
    (
        "crates/infra/src/sqlite/store.rs",
        "SELECT id, {column} FROM template_rules",
        "the rule editor names the rule column (settled table)",
    ),
    (
        "crates/infra/src/sqlite/guide.rs",
        "SELECT rowid,drawn_at FROM {table} WHERE drawn_at IS NOT NULL AND {scope}",
        "DS1 key rename reads each of three fixed guide tables with its fixed scope",
    ),
    (
        "crates/infra/src/sqlite/guide.rs",
        "UPDATE {table} SET drawn_at=?2 WHERE rowid=?1",
        "DS1 key rename updates each of three fixed guide tables; table comes from the same fixed list",
    ),
    (
        "crates/infra/src/sqlite/store.rs",
        "FROM camera_deliveries WHERE {condition} ORDER BY id",
        "the ledger's caller passes the delivery condition (deliveries_where)",
    ),
    (
        "crates/infra/src/sqlite/store.rs",
        "FROM research_feedback {filter} ORDER BY id",
        "the caller passes the feedback filter (feedback_rows)",
    ),
    (
        "crates/infra/src/sqlite/store.rs",
        "JOIN sessions s ON s.id=p.session_id WHERE {filter} GROUP BY r.raw_path",
        "the preview scope (all, open sessions, one session) passes its filter",
    ),
    (
        "crates/infra/src/sqlite/store.rs",
        "SELECT s.id, i.id, i.sku, r.cleared_at IS NOT NULL",
        "the session list's caller passes its predicate",
    ),
    (
        "crates/infra/src/sqlite/store.rs",
        "UPDATE photos SET {column}=?3",
        "the RAW rename names each path column of a fixed list in turn",
    ),
    (
        "crates/infra/src/sqlite/store.rs",
        "UPDATE template_containers SET {column}=?2",
        "the template editor names the column (settled table)",
    ),
    (
        "crates/infra/src/sqlite/store.rs",
        "UPDATE template_rule_shots SET {rank}={rank}+?3",
        "a rule's shot order names its rank column (settled table)",
    ),
    (
        "crates/infra/src/sqlite/store.rs",
        "UPDATE template_rules SET {column}=?2",
        "the rule editor names the rule column (settled table)",
    ),
    (
        "crates/research/src/schema.rs",
        "FROM research_call_costs_v1",
        "the old cost table exists only during its schema upgrade",
    ),
    (
        "crates/research/src/store.rs",
        "FROM illustration_drawings WHERE {filter} ORDER BY id",
        "the caller passes the drawing filter (drawings_where)",
    ),
    (
        "crates/research/src/store.rs",
        "FROM illustrations WHERE {filter} ORDER BY id",
        "the caller passes the illustration filter (illustrations_where)",
    ),
];

// ---------------------------------------------------------------------------------------------
// The collector (DB1 (d))

/// One statement the code holds: its file relative to the repository root and its text.
#[derive(Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
pub struct Statement {
    pub file: String,
    pub text: String,
    pub unresolved: bool,
}

const FORMAT_MACROS: &[&str] = &[
    "format",
    "format_args",
    "write",
    "writeln",
    "print",
    "println",
    "eprint",
    "eprintln",
    "panic",
];

fn is_sql(s: &str) -> bool {
    let s = s.trim_start();
    [
        "SELECT ", "INSERT ", "UPDATE ", "DELETE ", "WITH ", "REPLACE ",
    ]
    .iter()
    .any(|prefix| s.starts_with(prefix))
}

fn cfg_test(attrs: &[Attribute]) -> bool {
    attrs.iter().any(|a| {
        a.path().is_ident("cfg")
            && a.meta
                .require_list()
                .is_ok_and(|list| list.tokens.to_string().trim() == "test")
    })
}

#[derive(Default)]
struct Strings {
    /// (text, is a format string)
    strings: Vec<(String, bool)>,
    consts: BTreeMap<String, String>,
}

impl Strings {
    /// The literals of a macro's tokens; a nested `name!(…)` is read with its own name.
    fn tokens(&mut self, tokens: TokenStream, format: bool) {
        let trees: Vec<TokenTree> = tokens.into_iter().collect();
        let mut i = 0;
        while i < trees.len() {
            match &trees[i] {
                TokenTree::Ident(name)
                    if matches!(trees.get(i + 1), Some(TokenTree::Punct(p)) if p.as_char() == '!')
                        && matches!(trees.get(i + 2), Some(TokenTree::Group(_))) =>
                {
                    if let Some(TokenTree::Group(g)) = trees.get(i + 2) {
                        let nested = FORMAT_MACROS.contains(&name.to_string().as_str());
                        self.tokens(g.stream(), nested);
                    }
                    i += 3;
                    continue;
                }
                TokenTree::Literal(lit) => {
                    if let Ok(Lit::Str(s)) = syn::parse_str::<Lit>(&lit.to_string()) {
                        self.strings.push((s.value(), format));
                    }
                }
                TokenTree::Group(g) => self.tokens(g.stream(), format),
                _ => {}
            }
            i += 1;
        }
    }
    fn constant(&mut self, ident: &syn::Ident, expr: &Expr) {
        if let Expr::Lit(e) = expr
            && let Lit::Str(s) = &e.lit
        {
            self.consts.insert(ident.to_string(), s.value());
        }
    }
}

impl<'ast> Visit<'ast> for Strings {
    fn visit_item(&mut self, item: &'ast Item) {
        let attrs: &[Attribute] = match item {
            Item::Const(v) => &v.attrs,
            Item::Fn(v) => &v.attrs,
            Item::Impl(v) => &v.attrs,
            Item::Mod(v) => &v.attrs,
            Item::Static(v) => &v.attrs,
            Item::Trait(v) => &v.attrs,
            Item::Struct(v) => &v.attrs,
            Item::Enum(v) => &v.attrs,
            Item::Macro(v) => &v.attrs,
            _ => &[],
        };
        if !cfg_test(attrs) {
            visit::visit_item(self, item);
        }
    }
    fn visit_impl_item(&mut self, item: &'ast ImplItem) {
        let attrs: &[Attribute] = match item {
            ImplItem::Fn(v) => &v.attrs,
            ImplItem::Const(v) => &v.attrs,
            _ => &[],
        };
        if !cfg_test(attrs) {
            visit::visit_impl_item(self, item);
        }
    }
    fn visit_trait_item(&mut self, item: &'ast TraitItem) {
        let attrs: &[Attribute] = match item {
            TraitItem::Fn(v) => &v.attrs,
            TraitItem::Const(v) => &v.attrs,
            _ => &[],
        };
        if !cfg_test(attrs) {
            visit::visit_trait_item(self, item);
        }
    }
    fn visit_item_const(&mut self, item: &'ast syn::ItemConst) {
        self.constant(&item.ident, &item.expr);
        visit::visit_item_const(self, item);
    }
    fn visit_impl_item_const(&mut self, item: &'ast syn::ImplItemConst) {
        self.constant(&item.ident, &item.expr);
        visit::visit_impl_item_const(self, item);
    }
    fn visit_lit_str(&mut self, s: &'ast syn::LitStr) {
        self.strings.push((s.value(), false));
    }
    fn visit_macro(&mut self, m: &'ast syn::Macro) {
        let format = m
            .path
            .segments
            .last()
            .is_some_and(|s| FORMAT_MACROS.contains(&s.ident.to_string().as_str()));
        self.tokens(m.tokens.clone(), format);
    }
}

/// A format string's `{NAME}` becomes the text of a same-file `const NAME: &str`; `{{`/`}}`
/// become braces; any other placeholder leaves the statement unresolved.
fn resolve(s: &str, consts: &BTreeMap<String, String>) -> (String, bool) {
    let mut out = String::new();
    let mut chars = s.chars().peekable();
    let mut unresolved = false;
    while let Some(c) = chars.next() {
        if c == '{' {
            if chars.peek() == Some(&'{') {
                chars.next();
                out.push('{');
                continue;
            }
            let mut name = String::new();
            for next in chars.by_ref() {
                if next == '}' {
                    break;
                }
                name.push(next);
            }
            let bare = !name.is_empty()
                && !name.starts_with(|c: char| c.is_ascii_digit())
                && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_');
            match consts.get(&name) {
                Some(value) if bare => out.push_str(value),
                _ => {
                    unresolved = true;
                    out.push('{');
                    out.push_str(&name);
                    out.push('}');
                }
            }
        } else if c == '}' && chars.peek() == Some(&'}') {
            chars.next();
            out.push('}');
        } else {
            out.push(c);
        }
    }
    (out, unresolved)
}

/// A literal split at `;` outside quotes; each non-empty part is one statement.
fn split_sql(s: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut start = 0;
    let mut quote = None;
    for (i, c) in s.char_indices() {
        if let Some(q) = quote {
            if c == q {
                quote = None;
            }
        } else if c == '\'' || c == '"' {
            quote = Some(c);
        } else if c == ';' {
            let part = s[start..i].trim();
            if !part.is_empty() {
                out.push(part.into());
            }
            start = i + 1;
        }
    }
    let part = s[start..].trim();
    if !part.is_empty() {
        out.push(part.into());
    }
    out
}

/// The statements of one source file (`file` relative to the repository root).
pub fn collect_source(file: &str, source: &str) -> Vec<Statement> {
    let ast = syn::parse_file(source).unwrap_or_else(|e| panic!("{file}: {e}"));
    let mut strings = Strings::default();
    strings.visit_file(&ast);
    let mut out = BTreeSet::new();
    for (literal, format) in strings.strings {
        if !is_sql(&literal) {
            continue;
        }
        let (text, unresolved) = if format {
            resolve(&literal, &strings.consts)
        } else {
            (literal, false)
        };
        for part in split_sql(&text) {
            out.insert(Statement {
                file: file.into(),
                text: part,
                unresolved,
            });
        }
    }
    out.into_iter().collect()
}

fn repo_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn visit_dir(root: &Path, dir: &Path, out: &mut Vec<Statement>) {
    let mut entries: Vec<_> = fs::read_dir(root.join(dir))
        .unwrap()
        .map(|e| e.unwrap().path())
        .collect();
    entries.sort();
    for path in entries {
        let relative = path.strip_prefix(root).unwrap().to_path_buf();
        if path.is_dir() {
            visit_dir(root, &relative, out);
        } else if path.extension().is_some_and(|e| e == "rs") {
            let file = relative.to_string_lossy().replace('\\', "/");
            out.extend(collect_source(&file, &fs::read_to_string(&path).unwrap()));
        }
    }
}

/// Every statement of the five roots, plus `extra` (file, source) pairs.
pub fn collect(extra: &[(&str, &str)]) -> Vec<Statement> {
    let root = repo_root();
    let mut out = Vec::new();
    for dir in ROOTS {
        visit_dir(&root, Path::new(dir), &mut out);
    }
    for (file, source) in extra {
        out.extend(collect_source(file, source));
    }
    out.sort();
    out.dedup();
    out
}

// ---------------------------------------------------------------------------------------------
// The year (DB1 (e))

pub const YEAR_SESSIONS: i64 = 3_000;
pub const YEAR_ITEMS: i64 = 3_000;
pub const YEAR_PHOTOS: i64 = 60_000;
pub const YEAR_JOBS: i64 = 400_000;
pub const YEAR_OTHER: i64 = 1_000;

const JOB_KINDS: &[&str] = &[
    "hash",
    "render_preview",
    "original_preview",
    "mirror_tag",
    "publish_step",
    "render_export",
    "render_master",
    "render_output",
    "research",
];

struct Seed {
    _temp: tempfile::TempDir,
    path: PathBuf,
}
static SEED: OnceLock<Seed> = OnceLock::new();

/// The year-sized database (built once per test run).
pub fn seed_path() -> &'static Path {
    &SEED.get_or_init(build_seed).path
}

fn target_rows(table: &str) -> i64 {
    match table {
        "sessions" => YEAR_SESSIONS,
        "items" => YEAR_ITEMS,
        "photos" => YEAR_PHOTOS,
        "jobs" => YEAR_JOBS,
        _ => YEAR_OTHER,
    }
}

fn column_value(table: &str, name: &str, ty: &str) -> String {
    let kinds = JOB_KINDS
        .iter()
        .enumerate()
        .map(|(i, k)| format!("WHEN {i} THEN '{k}'"))
        .collect::<Vec<_>>()
        .join(" ");
    match (table, name) {
        (_, "id") => "n+1".into(),
        // Queued and running together are 1 % of the jobs; the rest are finished.
        ("jobs", "status") => "CASE WHEN n%200=0 THEN 'queued' WHEN n%200=1 THEN 'running' \
                               WHEN n%10=3 THEN 'failed' ELSE 'done' END"
            .into(),
        ("jobs", "kind") => format!("CASE n%{} {kinds} END", JOB_KINDS.len()),
        ("jobs", "target") => "'/Capture/K'||(n%3000)||'/F'||(n%60000)||'.ARW'".into(),
        ("jobs", "payload") => "'{\"photo_id\":'||(n%60000+1)||'}'".into(),
        ("photos", "raw_path") => "'/Capture/K'||(n%3000)||'/F'||n||'.ARW'".into(),
        ("photos", "session_id") => "n%3000+1".into(),
        ("camera_exposures", "initiated") => "'app'".into(),
        ("camera_exposures", "status") => {
            "CASE WHEN n%500=0 THEN 'expecting' ELSE 'received' END".into()
        }
        ("camera_exposures", "session_id") => "n%3000+1".into(),
        // SC1: ordinary exposures (`plate` marks the few wide plates).
        ("camera_exposures", "kind") => "NULL".into(),
        ("plates", "kind") => "'wide'".into(),
        ("plate_arms", "ended_by") => "CASE WHEN n%500=0 THEN NULL ELSE 'exposure' END".into(),
        ("plate_arms", "ended_at") => "CASE WHEN n%500=0 THEN NULL ELSE n+1 END".into(),
        ("plate_registrations", "outcome") => "'stale'".into(),
        // SC4: a decided photo (the column's CHECK lists the statuses).
        ("photo_cleanup", "status") => "'applied'".into(),
        ("camera_deliveries", "via") => "'cable'".into(),
        ("camera_deliveries", "association") => "'filename'".into(),
        ("camera_deliveries", "outcome") => "'photo'".into(),
        ("camera_deliveries", "state") => "CASE WHEN n%500=0 THEN 'pending' ELSE 'done' END".into(),
        ("camera_deliveries", "session_id") => "n%3000+1".into(),
        ("camera_deliveries", "final_path") => "'/Capture/K'||(n%3000)||'/F'||n||'.ARW'".into(),
        _ => {
            let ty = ty.to_ascii_uppercase();
            if ty.contains("INT") || ty.contains("REAL") {
                "n+1".into()
            } else {
                "'v'||n".into()
            }
        }
    }
}

fn build_seed() -> Seed {
    let temp = tempfile::tempdir().unwrap();
    let paths = AppPaths::for_dir(temp.path());
    let store = SqliteStore::open(&paths).unwrap();
    psm_research::schema::ensure(&store).unwrap();
    drop(store);
    let mut conn = Connection::open(paths.db()).unwrap();
    conn.execute_batch("PRAGMA foreign_keys=OFF").unwrap();
    let tx = conn.transaction().unwrap();
    for &(table, _) in GROWING {
        let count = target_rows(table);
        let columns: Vec<(String, String)> = {
            let mut stmt = tx
                .prepare(&format!("PRAGMA table_info(\"{table}\")"))
                .unwrap();
            stmt.query_map([], |r| Ok((r.get(1)?, r.get(2)?)))
                .unwrap()
                .collect::<rusqlite::Result<_>>()
                .unwrap()
        };
        let names = columns
            .iter()
            .map(|(n, _)| format!("\"{n}\""))
            .collect::<Vec<_>>()
            .join(",");
        let values = columns
            .iter()
            .map(|(n, t)| column_value(table, n, t))
            .collect::<Vec<_>>()
            .join(",");
        let sql = format!(
            "WITH RECURSIVE seq(n) AS (SELECT 0 UNION ALL SELECT n+1 FROM seq WHERE n+1<{count}) \
             INSERT OR IGNORE INTO \"{table}\"({names}) SELECT {values} FROM seq"
        );
        tx.execute_batch(&sql)
            .unwrap_or_else(|e| panic!("seed {table}: {e}: {sql}"));
    }
    tx.commit().unwrap();
    conn.execute_batch("ANALYZE").unwrap();
    Seed {
        _temp: temp,
        path: paths.db(),
    }
}

/// A second connection on the year-sized database (the plans are asked here).
pub fn connection() -> Connection {
    Connection::open(seed_path()).unwrap()
}

// ---------------------------------------------------------------------------------------------
// The judge (DB1 (f))

/// The `EXPLAIN QUERY PLAN` details of a statement, from the bundled SQLite.
pub fn plan(conn: &Connection, sql: &str) -> rusqlite::Result<Vec<String>> {
    let mut stmt = conn.prepare(&format!("EXPLAIN QUERY PLAN {sql}"))?;
    let mut rows = stmt.raw_query();
    let mut details = Vec::new();
    while let Some(row) = rows.next()? {
        details.push(row.get(3)?);
    }
    Ok(details)
}

fn ident(word: &str) -> String {
    word.trim_start_matches(|c: char| !c.is_ascii_alphanumeric() && c != '_')
        .chars()
        .take_while(|c| c.is_ascii_alphanumeric() || *c == '_')
        .collect::<String>()
        .to_ascii_lowercase()
}

const NOT_ALIAS: &[&str] = &[
    "where",
    "on",
    "set",
    "order",
    "group",
    "limit",
    "left",
    "inner",
    "right",
    "join",
    "using",
    "cross",
    "natural",
    "indexed",
    "not",
    "values",
    "select",
    "union",
    "except",
    "intersect",
    "having",
    "window",
    "returning",
    "default",
    "full",
    "outer",
    "as",
];

/// Each name a plan row can use for a table: the table itself and its aliases
/// (`FROM` / `JOIN` / `UPDATE` / `INTO <table> [AS] <alias>`).
pub fn aliases(sql: &str) -> BTreeMap<String, BTreeSet<String>> {
    let words: Vec<&str> = sql.split_whitespace().collect();
    let mut map: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    for (i, word) in words.iter().enumerate() {
        let upper = word.trim_start_matches('(').to_ascii_uppercase();
        if !["FROM", "JOIN", "UPDATE", "INTO"].contains(&upper.as_str()) {
            continue;
        }
        let Some(raw) = words.get(i + 1) else {
            continue;
        };
        let table = ident(raw);
        if table.is_empty() {
            continue;
        }
        map.entry(table.clone()).or_default().insert(table.clone());
        if raw.ends_with(')') || raw.ends_with(',') {
            continue;
        }
        let mut next = words.get(i + 2).copied().unwrap_or("");
        if next.eq_ignore_ascii_case("AS") {
            next = words.get(i + 3).copied().unwrap_or("");
        }
        let alias = ident(next);
        if !alias.is_empty() && !NOT_ALIAS.contains(&alias.as_str()) {
            map.entry(alias).or_default().insert(table);
        }
    }
    map
}

/// One plan row the check refuses.
#[derive(Clone, Debug)]
pub struct Finding {
    pub file: String,
    pub kind: &'static str,
    pub table: String,
    pub detail: String,
    pub sql: String,
}

/// The findings of one explained statement: a `SCAN` of a growing table (aliases resolved,
/// whatever follows) is `scan`; any `AUTOMATIC` is `automatic`.
pub fn judge(stmt: &Statement, details: &[String]) -> Vec<Finding> {
    let aliases = aliases(&stmt.text);
    let growing: BTreeSet<&str> = GROWING.iter().map(|g| g.0).collect();
    let mut out = Vec::new();
    for detail in details {
        let object = ident(detail.split_whitespace().nth(1).unwrap_or(""));
        let tables: BTreeSet<String> = aliases
            .get(&object)
            .cloned()
            .unwrap_or_else(|| BTreeSet::from([object.clone()]));
        if detail.contains("AUTOMATIC") {
            out.push(Finding {
                file: stmt.file.clone(),
                kind: "automatic",
                table: tables.iter().next().cloned().unwrap_or_default(),
                detail: detail.clone(),
                sql: stmt.text.clone(),
            });
        }
        if detail.starts_with("SCAN ")
            && let Some(table) = tables.iter().find(|t| growing.contains(t.as_str()))
        {
            out.push(Finding {
                file: stmt.file.clone(),
                kind: "scan",
                table: table.clone(),
                detail: detail.clone(),
                sql: stmt.text.clone(),
            });
        }
    }
    out
}

// ---------------------------------------------------------------------------------------------
// The check

fn matches(stmt: &Statement, file: &str, contains: &str) -> bool {
    stmt.file == file && stmt.text.contains(contains)
}

fn allowed_entry(stmt: &Statement) -> Option<usize> {
    ALLOWED.iter().position(|(f, c, _, _)| matches(stmt, f, c))
}

fn unexplained_entry(stmt: &Statement) -> Option<usize> {
    UNEXPLAINED.iter().position(|(f, c, _)| matches(stmt, f, c))
}

/// What the check found for every collected statement.
#[derive(Debug, Default)]
pub struct Report {
    pub collected: Vec<Statement>,
    pub explained: Vec<Statement>,
    /// (statement, its ALLOWED entry, its findings)
    pub allowed: Vec<(Statement, usize, Vec<Finding>)>,
    /// (statement, its UNEXPLAINED entry, if any)
    pub unexplained: Vec<(Statement, Option<usize>)>,
    /// Statements with findings and no ALLOWED entry.
    pub failing: Vec<Statement>,
    pub findings: Vec<Finding>,
}

impl Report {
    pub fn unlisted_unexplained(&self) -> Vec<&Statement> {
        self.unexplained
            .iter()
            .filter(|(_, entry)| entry.is_none())
            .map(|(s, _)| s)
            .collect()
    }
    pub fn line(&self) -> String {
        format!(
            "query_plans collected={} explained={} allowed={} unexplained={} findings={}",
            self.collected.len(),
            self.explained.len(),
            self.allowed.len(),
            self.unexplained.len(),
            self.failing.len()
        )
    }
    pub fn print(&self) {
        println!("{}", self.line());
        for f in &self.findings {
            println!(
                "finding {} {} {} | {} | {}",
                f.file, f.kind, f.table, f.detail, f.sql
            );
        }
        for (s, entry, _) in &self.allowed {
            let (_, _, kind, reason) = ALLOWED[*entry];
            println!("allowed {} {kind:?}: {reason} | {}", s.file, s.text);
        }
        for (s, entry) in &self.unexplained {
            match entry {
                Some(e) => println!("unexplained {}: {} | {}", s.file, UNEXPLAINED[*e].2, s.text),
                None => println!("unexplained NOT LISTED {} | {}", s.file, s.text),
            }
        }
    }
}

/// Plans every statement on `conn` and sorts each into explained, allowed, unexplained or failing.
pub fn check_on(conn: &Connection, collected: Vec<Statement>) -> Report {
    let mut report = Report::default();
    for stmt in &collected {
        let details = if stmt.unresolved {
            None
        } else {
            plan(conn, &stmt.text).ok()
        };
        let Some(details) = details else {
            report
                .unexplained
                .push((stmt.clone(), unexplained_entry(stmt)));
            continue;
        };
        let hits = judge(stmt, &details);
        if hits.is_empty() {
            report.explained.push(stmt.clone());
        } else if let Some(entry) = allowed_entry(stmt) {
            report.allowed.push((stmt.clone(), entry, hits));
        } else {
            report.failing.push(stmt.clone());
            report.findings.extend(hits);
        }
    }
    report.collected = collected;
    report
}

/// The check over the tree plus `extra` sources, on the year-sized database.
pub fn check(extra: &[(&str, &str)]) -> Report {
    let report = check_on(&connection(), collect(extra));
    report.print();
    report
}

fn tree() -> &'static Report {
    static TREE: OnceLock<Report> = OnceLock::new();
    TREE.get_or_init(|| check(&[]))
}

fn one_statement(file: &str, contains: &str) -> Statement {
    let found: Vec<_> = tree()
        .collected
        .iter()
        .filter(|s| matches(s, file, contains))
        .collect();
    assert_eq!(found.len(), 1, "{file} | {contains}: {found:?}");
    found[0].clone()
}

/// C3: the statement's plan has no `SCAN <table>` (aliases resolved), no `AUTOMATIC`, and it is
/// not in `ALLOWED`.
fn assert_indexed(file: &str, contains: &str, table: &str, no_temp_tree: bool) {
    let stmt = one_statement(file, contains);
    assert!(!stmt.unresolved, "{stmt:?}");
    let details = plan(&connection(), &stmt.text).unwrap();
    let aliases = aliases(&stmt.text);
    for detail in &details {
        let object = ident(detail.split_whitespace().nth(1).unwrap_or(""));
        let names = aliases.get(&object).cloned().unwrap_or_default();
        assert!(
            !(detail.starts_with("SCAN ") && (object == table || names.contains(table))),
            "{detail} in {details:?}"
        );
        assert!(!detail.contains("AUTOMATIC"), "{detail} in {details:?}");
        if no_temp_tree {
            assert!(
                !detail.contains("USE TEMP B-TREE"),
                "{detail} in {details:?}"
            );
        }
    }
    assert_eq!(allowed_entry(&stmt), None, "{stmt:?} is in ALLOWED");
}

// ---------------------------------------------------------------------------------------------
// CR32·C1 the app as built

#[test]
fn cr32_c1a_every_statement_explained_allowed_or_listed() {
    let report = tree();
    assert!(
        report.findings.is_empty(),
        "findings: {:#?}",
        report.findings
    );
    assert!(
        report.unlisted_unexplained().is_empty(),
        "unexplained and not listed: {:#?}",
        report.unlisted_unexplained()
    );
    assert!(!report.collected.is_empty());
    assert_eq!(
        report.explained.len()
            + report.allowed.len()
            + report.unexplained.len()
            + report.failing.len(),
        report.collected.len(),
        "{}",
        report.line()
    );
}

#[test]
fn cr32_c1b_every_list_entry_is_live_with_a_reason() {
    let report = tree();
    for (i, (file, contains, kind, reason)) in ALLOWED.iter().enumerate() {
        let hits: Vec<_> = report
            .collected
            .iter()
            .filter(|s| matches(s, file, contains))
            .collect();
        assert_eq!(hits.len(), 1, "ALLOWED {file} | {contains}: {hits:?}");
        assert!(
            matches!(
                kind,
                AllowKind::List | AllowKind::Start | AllowKind::Housekeeping | AllowKind::Report
            ) && !reason.trim().is_empty(),
            "ALLOWED {file} | {contains}"
        );
        assert!(
            report.allowed.iter().any(|(_, e, _)| *e == i),
            "ALLOWED {file} | {contains} is no longer a finding"
        );
    }
    for (i, (file, contains, reason)) in UNEXPLAINED.iter().enumerate() {
        let hits: Vec<_> = report
            .collected
            .iter()
            .filter(|s| matches(s, file, contains))
            .collect();
        assert_eq!(hits.len(), 1, "UNEXPLAINED {file} | {contains}: {hits:?}");
        assert!(!reason.trim().is_empty(), "UNEXPLAINED {file} | {contains}");
        assert!(
            report.unexplained.iter().any(|(_, e)| *e == Some(i)),
            "UNEXPLAINED {file} | {contains} is no longer unexplained"
        );
    }
}

#[test]
fn cr32_c1c_every_table_classified_once() {
    let conn = connection();
    let tables: Vec<String> = conn
        .prepare(
            "SELECT name FROM sqlite_master WHERE type='table' AND name NOT LIKE 'sqlite_%' \
             AND name NOT LIKE 'rusqlite_%' ORDER BY name",
        )
        .unwrap()
        .query_map([], |r| r.get(0))
        .unwrap()
        .collect::<rusqlite::Result<_>>()
        .unwrap();
    assert!(!tables.is_empty());
    for table in &tables {
        let growing = GROWING.iter().filter(|g| g.0 == table).count();
        let settled = SETTLED.iter().filter(|s| s.0 == table).count();
        assert_eq!(
            growing + settled,
            1,
            "{table}: GROWING {growing}, SETTLED {settled}"
        );
    }
    for (table, reason) in GROWING.iter().chain(SETTLED) {
        assert!(
            tables.iter().any(|t| t == table),
            "{table} is not in the schema"
        );
        assert!(!reason.trim().is_empty(), "{table} has no reason");
    }
}

#[test]
fn cr32_c1d_the_seed_is_a_year() {
    let conn = connection();
    let count = |sql: &str| -> i64 { conn.query_row(sql, [], |r| r.get(0)).unwrap() };
    assert_eq!(count("SELECT COUNT(*) FROM sessions"), 3_000);
    assert_eq!(count("SELECT COUNT(*) FROM items"), 3_000);
    assert_eq!(count("SELECT COUNT(*) FROM photos"), 60_000);
    assert_eq!(count("SELECT COUNT(*) FROM jobs"), 400_000);
    assert!(count("SELECT COUNT(*) FROM jobs WHERE status IN ('queued','running')") <= 4_000);
    for (table, _) in GROWING {
        let n = count(&format!("SELECT COUNT(*) FROM \"{table}\""));
        assert!(n >= 1_000, "{table} has {n} rows");
    }
}

// ---------------------------------------------------------------------------------------------
// CR32·C2 the check catches what it must (each plants one statement beside the tree)

const PLANTED: &str = "crates/infra/src/sqlite/planted.rs";

fn planted(source: &str) -> Report {
    check(&[(PLANTED, source)])
}

#[test]
fn cr32_c2a_a_planted_scan_is_one_finding() {
    let report = planted(r#"fn f() { let _ = "SELECT id FROM jobs WHERE payload=?1"; }"#);
    assert!(report.unlisted_unexplained().is_empty());
    let found: Vec<_> = report
        .findings
        .iter()
        .map(|f| (f.file.as_str(), f.kind, f.table.as_str()))
        .collect();
    assert_eq!(found, vec![(PLANTED, "scan", "jobs")]);
}

#[test]
fn cr32_c2b_a_scan_behind_an_alias_is_one_finding() {
    let report =
        planted(r#"fn f() { let _ = "SELECT p.id FROM photos p WHERE p.provider_ref=?1"; }"#);
    let found: Vec<_> = report
        .findings
        .iter()
        .map(|f| (f.file.as_str(), f.kind, f.table.as_str()))
        .collect();
    assert_eq!(found, vec![(PLANTED, "scan", "photos")]);
}

/// Its plan on the bundled SQLite holds `SEARCH m USING AUTOMATIC COVERING INDEX (r=?)` (a join
/// on an unindexed column of a materialized CTE).
pub const AUTOMATIC_SHAPE: &str = "WITH m AS MATERIALIZED \
     (SELECT provider_ref AS r FROM photos WHERE session_id=?1) \
     SELECT j.id FROM jobs j JOIN m ON m.r=j.payload WHERE j.target=?2";

#[test]
fn cr32_c2c_an_automatic_index_is_one_finding() {
    println!(
        "C2(c) plan: {:?}",
        plan(&connection(), AUTOMATIC_SHAPE).unwrap()
    );
    let report = planted(&format!("fn f() {{ let _ = {AUTOMATIC_SHAPE:?}; }}"));
    let found: Vec<_> = report
        .findings
        .iter()
        .map(|f| (f.file.as_str(), f.kind))
        .collect();
    assert_eq!(found, vec![(PLANTED, "automatic")]);
}

#[test]
fn cr32_c2d_a_placeholder_it_cannot_resolve_fails_the_check() {
    let report =
        planted(r#"fn f() { let _ = format!("SELECT {unknown} FROM jobs WHERE id=?1"); }"#);
    let unlisted: Vec<_> = report
        .unlisted_unexplained()
        .into_iter()
        .map(|s| (s.file.as_str(), s.text.as_str()))
        .collect();
    assert_eq!(
        unlisted,
        vec![(PLANTED, "SELECT {unknown} FROM jobs WHERE id=?1")]
    );
    assert!(report.findings.is_empty());
}

#[test]
fn cr32_c2e_a_placeholder_it_resolves_is_explained() {
    let report = planted(
        r#"const COLS: &str = "id, uid";
           fn f() { let _ = format!("SELECT {COLS} FROM photos WHERE id=?1"); }"#,
    );
    let stmt = Statement {
        file: PLANTED.into(),
        text: "SELECT id, uid FROM photos WHERE id=?1".into(),
        unresolved: false,
    };
    assert!(report.explained.contains(&stmt), "{stmt:?}");
    assert!(report.findings.is_empty());
    assert!(report.unlisted_unexplained().is_empty());
}

#[test]
fn cr32_c2f_test_code_is_not_collected_and_settled_tables_are_no_finding() {
    let report = planted(
        r#"#[cfg(test)] mod t { fn f() { let _ = "SELECT id FROM jobs WHERE payload=?1"; } }
           fn g() { let _ = "SELECT key FROM settings WHERE value=?1"; }"#,
    );
    let planted: Vec<_> = report
        .collected
        .iter()
        .filter(|s| s.file == PLANTED)
        .map(|s| s.text.as_str())
        .collect();
    assert_eq!(planted, vec!["SELECT key FROM settings WHERE value=?1"]);
    assert!(report.findings.is_empty());
    assert!(
        report
            .explained
            .iter()
            .any(|s| s.file == PLANTED && s.text == "SELECT key FROM settings WHERE value=?1")
    );
}

// ---------------------------------------------------------------------------------------------
// CR32·C3 the frequent questions are indexed

const STORE: &str = "crates/infra/src/sqlite/store.rs";
const RESEARCH_STORE: &str = "crates/research/src/store.rs";

#[test]
fn cr32_c3a_the_claim_of_one_kind() {
    assert_indexed(
        STORE,
        "SELECT id FROM jobs WHERE kind=?2 AND status='queued' AND next_attempt_at<=?1",
        "jobs",
        true,
    );
}

#[test]
fn cr32_c3b_the_claim_of_other_kinds() {
    assert_indexed(
        STORE,
        "kind NOT IN (SELECT value FROM json_each(?2)) ORDER BY next_attempt_at,id",
        "jobs",
        true,
    );
}

#[test]
fn cr32_c3c_a_photo_by_its_file() {
    assert_indexed(
        STORE,
        "SELECT id FROM photos WHERE raw_path=?1 ORDER BY id LIMIT 1",
        "photos",
        false,
    );
}

#[test]
fn cr32_c3d_a_job_of_a_file() {
    assert_indexed(
        STORE,
        "kind='mirror_tag' AND target=?1 AND status='queued'",
        "jobs",
        false,
    );
}

#[test]
fn cr32_c3e_running_jobs_of_a_kind() {
    assert_indexed(
        STORE,
        "SELECT COUNT(*) FROM jobs WHERE kind=?1 AND status=?2 AND",
        "jobs",
        false,
    );
}

#[test]
fn cr32_c3f_a_sessions_item() {
    assert_indexed(
        STORE,
        "SELECT id FROM sessions WHERE item_id=?1 ORDER BY id DESC LIMIT 1",
        "sessions",
        false,
    );
}

#[test]
fn cr32_c3g_a_sessions_publish_items() {
    assert_indexed(
        STORE,
        "SELECT EXISTS(SELECT 1 FROM publish_items WHERE session_id=?1 AND confirmed_change_seq",
        "publish_items",
        false,
    );
}

#[test]
fn cr32_c3h_an_items_photo_links() {
    assert_indexed(
        STORE,
        "FROM photo_links WHERE integration='shopify' AND item_id=?1 ORDER BY id",
        "photo_links",
        false,
    );
}

#[test]
fn cr32_c3i_a_sessions_notifications() {
    assert_indexed(
        STORE,
        "FROM notifications n JOIN publish_items pi ON pi.run_id=n.run_id AND pi.session_id=n.session_id WHERE n.session_id=?1",
        "notifications",
        false,
    );
}

#[test]
fn cr32_c3j_a_sessions_research_runs() {
    assert_indexed(
        RESEARCH_STORE,
        "FROM research_runs WHERE session_id=?1 ORDER BY id",
        "research_runs",
        false,
    );
}

#[test]
fn cr32_c3k_a_drawing_by_its_view() {
    assert_indexed(
        "crates/infra/src/sqlite/guide.rs",
        "DELETE FROM illustrations WHERE view_id=?1",
        "illustrations",
        false,
    );
}

#[test]
fn cr32_c3l_a_drawing_by_its_file() {
    assert_indexed(
        RESEARCH_STORE,
        "EXISTS(SELECT 1 FROM illustration_drawings WHERE drawing_sha=?1 OR other_sha=?1)",
        "illustration_drawings",
        false,
    );
}
