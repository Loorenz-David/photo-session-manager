//! Atomic guide storage. IDs are stable across edits so illustrations and references keep their view.
use psm_core::{
    Error, Result,
    domain::attribute::CoreType,
    domain::dimension_guide::{
        DimensionGuide, EligibleDimensionField, ExampleSource, ExampleState, GuideDimension,
        GuideEntity, GuideLine, GuideLineSpec, GuideSetChange, GuideSetDiff, GuideView, LineDraft,
        ReferenceDrawing, ViewExample,
    },
    mechanisms::lengths,
};
use rusqlite::{Connection, OptionalExtension, params};
use std::collections::{BTreeSet, HashMap, HashSet};

fn db(error: rusqlite::Error) -> Error {
    Error::InvalidData(error.to_string())
}

const DRAFT_JSON: &str = "json_object('id',id,'view_id',view_id,'set_id',set_id,'line_id',line_id,'dimension_id',dimension_id,'sum_of',json(sum_of),'kind',kind,'placement',placement,'side',side,'beside',json(CASE WHEN beside=0 THEN 'false' ELSE 'true' END),'a',json_object('x',a_x,'y',a_y,'words',a_words),'b',json_object('x',b_x,'y',b_y,'words',b_words),'state',state,'sentence',sentence,'question',json(question),'add_field',add_field,'part',part,'reason',reason,'history',json(history),'last_proposal',json(last_proposal),'created_at',created_at)";

fn draft_from_json(text: String) -> Result<LineDraft> {
    serde_json::from_str(&text).map_err(|e| Error::InvalidData(e.to_string()))
}
fn enum_text<T: serde::Serialize>(value: &T) -> Result<String> {
    serde_json::to_value(value)
        .map_err(|e| Error::InvalidData(e.to_string()))?
        .as_str()
        .map(str::to_owned)
        .ok_or_else(|| Error::InvalidData("draft enum".into()))
}
pub fn draft_get(conn: &Connection, id: i64) -> Result<Option<LineDraft>> {
    conn.query_row(
        &format!("SELECT {DRAFT_JSON} FROM dimension_line_drafts WHERE id=?1"),
        [id],
        |r| r.get::<_, String>(0),
    )
    .optional()
    .map_err(db)?
    .map(draft_from_json)
    .transpose()
}
pub fn drafts(conn: &Connection, view_id: i64, set_id: Option<i64>) -> Result<Vec<LineDraft>> {
    let mut stmt=conn.prepare(&format!("SELECT {DRAFT_JSON} FROM dimension_line_drafts WHERE view_id=?1 AND set_id IS ?2 ORDER BY created_at,id")).map_err(db)?;
    stmt.query_map(params![view_id, set_id], |r| r.get::<_, String>(0))
        .map_err(db)?
        .map(|r| draft_from_json(r.map_err(db)?))
        .collect()
}
pub fn draft_put(conn: &Connection, d: &LineDraft) -> Result<LineDraft> {
    let sum_of = serde_json::to_string(&d.sum_of).map_err(|e| Error::InvalidData(e.to_string()))?;
    let question = d
        .question
        .as_ref()
        .map(serde_json::to_string)
        .transpose()
        .map_err(|e| Error::InvalidData(e.to_string()))?;
    let history =
        serde_json::to_string(&d.history).map_err(|e| Error::InvalidData(e.to_string()))?;
    let last_proposal = d
        .last_proposal
        .as_ref()
        .map(serde_json::to_string)
        .transpose()
        .map_err(|e| Error::InvalidData(e.to_string()))?;
    conn.execute("INSERT INTO dimension_line_drafts(id,view_id,set_id,line_id,dimension_id,sum_of,kind,placement,side,beside,a_x,a_y,b_x,b_y,a_words,b_words,state,sentence,question,add_field,part,reason,history,last_proposal,created_at) VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12,?13,?14,?15,?16,?17,?18,?19,?20,?21,?22,?23,?24,?25) ON CONFLICT(id) DO UPDATE SET view_id=excluded.view_id,set_id=excluded.set_id,line_id=excluded.line_id,dimension_id=excluded.dimension_id,sum_of=excluded.sum_of,kind=excluded.kind,placement=excluded.placement,side=excluded.side,beside=excluded.beside,a_x=excluded.a_x,a_y=excluded.a_y,b_x=excluded.b_x,b_y=excluded.b_y,a_words=excluded.a_words,b_words=excluded.b_words,state=excluded.state,sentence=excluded.sentence,question=excluded.question,add_field=excluded.add_field,part=excluded.part,reason=excluded.reason,history=excluded.history,last_proposal=excluded.last_proposal,created_at=excluded.created_at",
        params![(d.id>0).then_some(d.id),d.view_id,d.set_id,d.line_id,d.dimension_id,sum_of,enum_text(&d.kind)?,enum_text(&d.placement)?,enum_text(&d.side)?,d.beside,d.a.x,d.a.y,d.b.x,d.b.y,d.a.words,d.b.words,enum_text(&d.state)?,d.sentence,question,d.add_field,d.part,d.reason,history,last_proposal,d.created_at]).map_err(db)?;
    draft_get(
        conn,
        if d.id > 0 {
            d.id
        } else {
            conn.last_insert_rowid()
        },
    )?
    .ok_or_else(|| Error::NotFound("draft".into()))
}
pub fn draft_remove(conn: &Connection, id: i64) -> Result<()> {
    conn.execute("DELETE FROM dimension_line_drafts WHERE id=?1", [id])
        .map_err(db)?;
    Ok(())
}

/// A prevalidated guide line and the draft removal are committed together.
pub fn draft_commit(conn: &mut Connection, d: &LineDraft, spec: &GuideLineSpec) -> Result<i64> {
    let tx = conn.transaction().map_err(db)?;
    if draft_get(&tx, d.id)?.is_none() {
        return Err(Error::NotFound("draft".into()));
    }
    let spec_text = serde_json::to_string(spec).map_err(|e| Error::InvalidData(e.to_string()))?;
    let dimension = if let Some(dimension) = d.dimension_id {
        dimension
    } else {
        use psm_core::mechanisms::dimension_guide::SUM_SLOT_BASE;
        let largest:Option<i64>=tx.query_row("SELECT MAX(dimension_id) FROM (SELECT dimension_id FROM dimension_guide_lines WHERE view_id=?1 AND dimension_id>=?2 UNION ALL SELECT dimension_id FROM dimension_guide_set_lines WHERE view_id=?1 AND dimension_id>=?2)",params![d.view_id,SUM_SLOT_BASE],|r|r.get(0)).map_err(db)?;
        largest.map_or(SUM_SLOT_BASE, |id| id + 1)
    };
    let id = if let Some(set_id) = d.set_id {
        let set_line = d.line_id.and_then(|id| {
            tx.query_row(
                "SELECT id FROM dimension_guide_set_lines WHERE id=?1 AND set_id=?2",
                params![id, set_id],
                |r| r.get::<_, i64>(0),
            )
            .optional()
            .ok()
            .flatten()
        });
        if let Some(old) = set_line {
            let old_dim: i64 = tx
                .query_row(
                    "SELECT dimension_id FROM dimension_guide_set_lines WHERE id=?1",
                    [old],
                    |r| r.get(0),
                )
                .map_err(db)?;
            if old_dim == dimension {
                tx.execute(
                    "UPDATE dimension_guide_set_lines SET spec=?2 WHERE id=?1",
                    params![old, spec_text],
                )
                .map_err(db)?;
                old
            } else {
                let id = insert_set_line(&tx, set_id, d.view_id, dimension, &spec_text)?;
                tx.execute("DELETE FROM dimension_guide_set_lines WHERE id=?1", [old])
                    .map_err(db)?;
                id
            }
        } else {
            if let Some(old) = d.line_id {
                let old_dim: Option<i64> = tx
                    .query_row(
                        "SELECT dimension_id FROM dimension_guide_lines WHERE id=?1",
                        [old],
                        |r| r.get(0),
                    )
                    .optional()
                    .map_err(db)?;
                if old_dim == Some(dimension) {
                    tx.execute("INSERT INTO dimension_guide_set_changes(set_id,entity,target_id,left_out,spec) VALUES (?1,'line',?2,0,?3) ON CONFLICT(set_id,entity,target_id) DO UPDATE SET left_out=0,spec=excluded.spec",params![set_id,old,spec_text]).map_err(db)?;
                    old
                } else {
                    tx.execute("INSERT INTO dimension_guide_set_changes(set_id,entity,target_id,left_out) VALUES (?1,'line',?2,1) ON CONFLICT(set_id,entity,target_id) DO UPDATE SET left_out=1,spec=NULL",params![set_id,old]).map_err(db)?;
                    insert_set_line(&tx, set_id, d.view_id, dimension, &spec_text)?
                }
            } else {
                insert_set_line(&tx, set_id, d.view_id, dimension, &spec_text)?
            }
        }
    } else if let Some(old) = d.line_id {
        let old_dim: i64 = tx
            .query_row(
                "SELECT dimension_id FROM dimension_guide_lines WHERE id=?1",
                [old],
                |r| r.get(0),
            )
            .map_err(db)?;
        if old_dim == dimension {
            tx.execute(
                "UPDATE dimension_guide_lines SET spec=?2 WHERE id=?1",
                params![old, spec_text],
            )
            .map_err(db)?;
            old
        } else {
            let id = insert_line(&tx, d.view_id, dimension, &spec_text)?;
            tx.execute("DELETE FROM dimension_guide_lines WHERE id=?1", [old])
                .map_err(db)?;
            // As `replace` does for a removed line: its set changes go with it.
            tx.execute(
                "DELETE FROM dimension_guide_set_changes WHERE entity='line' AND target_id=?1",
                [old],
            )
            .map_err(db)?;
            id
        }
    } else {
        insert_line(&tx, d.view_id, dimension, &spec_text)?
    };
    draft_remove(&tx, d.id)?;
    tx.commit().map_err(db)?;
    Ok(id)
}
fn insert_line(conn: &Connection, view: i64, dimension: i64, spec: &str) -> Result<i64> {
    conn.execute("INSERT INTO dimension_guide_lines(view_id,dimension_id,position,spec) VALUES (?1,?2,(SELECT COALESCE(MAX(position),-1)+1 FROM dimension_guide_lines WHERE view_id=?1),?3)",params![view,dimension,spec]).map_err(db)?;
    Ok(conn.last_insert_rowid())
}
fn insert_set_line(
    conn: &Connection,
    set: i64,
    view: i64,
    dimension: i64,
    spec: &str,
) -> Result<i64> {
    conn.execute("INSERT INTO dimension_guide_set_lines(set_id,view_id,dimension_id,position,spec) VALUES (?1,?2,?3,(SELECT COALESCE(MAX(position),-1)+1 FROM dimension_guide_set_lines WHERE set_id=?1 AND view_id=?2),?4)",params![set,view,dimension,spec]).map_err(db)?;
    Ok(conn.last_insert_rowid())
}

/// A `dimension_view_examples` row as read: state, drawing_sha, source, reason, run_id, updated_at.
type ExampleRow = (
    String,
    Option<String>,
    Option<String>,
    Option<String>,
    Option<i64>,
    i64,
);

pub fn view_example_get(
    conn: &Connection,
    view_id: i64,
    container_id: i64,
) -> Result<Option<ViewExample>> {
    let row: Option<ExampleRow> = conn
        .query_row("SELECT state,drawing_sha,source,reason,run_id,updated_at FROM dimension_view_examples WHERE view_id=?1 AND container_id=?2",
            params![view_id, container_id], |r| Ok((r.get(0)?,r.get(1)?,r.get(2)?,r.get(3)?,r.get(4)?,r.get(5)?)))
        .optional().map_err(db)?;
    row.map(|(state, drawing_sha, source, reason, run_id, updated_at)| {
        let state = match state.as_str() {
            "generating" => ExampleState::Generating,
            "ready" => ExampleState::Ready,
            "failed" => ExampleState::Failed,
            _ => return Err(Error::InvalidData("unknown example state".into())),
        };
        let source = match source.as_deref() {
            Some("style") => Some(ExampleSource::Style),
            Some("reference") => Some(ExampleSource::Reference),
            Some("piece") => Some(ExampleSource::Piece),
            None => None,
            _ => return Err(Error::InvalidData("unknown example source".into())),
        };
        Ok(ViewExample {
            view_id,
            container_id,
            state,
            drawing_sha,
            source,
            reason,
            run_id,
            updated_at,
        })
    })
    .transpose()
}

pub fn view_example_set(conn: &Connection, row: &ViewExample) -> Result<()> {
    let state = match row.state {
        ExampleState::Generating => "generating",
        ExampleState::Ready => "ready",
        ExampleState::Failed => "failed",
    };
    let source = row.source.map(|s| match s {
        ExampleSource::Style => "style",
        ExampleSource::Reference => "reference",
        ExampleSource::Piece => "piece",
    });
    conn.execute("INSERT INTO dimension_view_examples(view_id,container_id,state,drawing_sha,source,reason,run_id,updated_at) VALUES (?1,?2,?3,?4,?5,?6,?7,?8) ON CONFLICT(view_id,container_id) DO UPDATE SET state=excluded.state,drawing_sha=excluded.drawing_sha,source=excluded.source,reason=excluded.reason,run_id=excluded.run_id,updated_at=excluded.updated_at",
        params![row.view_id,row.container_id,state,row.drawing_sha,source,row.reason,row.run_id,row.updated_at]).map_err(db)?;
    Ok(())
}

pub fn owner(conn: &Connection, entity: GuideEntity, id: i64) -> Result<Option<String>> {
    let sql = match entity {
        GuideEntity::Dimension => "SELECT item_type FROM dimension_guide_dimensions WHERE id=?1",
        GuideEntity::View => "SELECT item_type FROM dimension_guide_views WHERE id=?1",
        GuideEntity::Line => {
            "SELECT v.item_type FROM dimension_guide_lines l JOIN dimension_guide_views v ON v.id=l.view_id WHERE l.id=?1"
        }
    };
    conn.query_row(sql, [id], |r| r.get(0))
        .optional()
        .map_err(db)
}

pub fn set_of_view(conn: &Connection, view_id: i64) -> Result<Option<i64>> {
    conn.query_row(
        "SELECT set_id FROM dimension_guide_set_views WHERE id=?1",
        [view_id],
        |r| r.get(0),
    )
    .optional()
    .map_err(db)
}

pub fn read(conn: &Connection, item_type: &str) -> Result<DimensionGuide> {
    let mut guide = DimensionGuide::empty(item_type);
    let mut stmt = conn.prepare("SELECT id,position,attribute_key,label,hint,required,count_key FROM dimension_guide_dimensions WHERE item_type=?1 ORDER BY position,id").map_err(db)?;
    guide.dimensions = stmt
        .query_map([item_type], |r| {
            Ok(GuideDimension {
                id: r.get(0)?,
                item_type: item_type.into(),
                position: r.get(1)?,
                attribute_key: r.get(2)?,
                label: r.get(3)?,
                hint: r.get(4)?,
                required: r.get::<_, i64>(5)? != 0,
                field_missing: false,
                count_key: r.get(6)?,
            })
        })
        .map_err(db)?
        .collect::<rusqlite::Result<_>>()
        .map_err(db)?;
    let mut stmt = conn.prepare("SELECT id,position,name,container_id,detail_of,drawn_at FROM dimension_guide_views WHERE item_type=?1 ORDER BY position,id").map_err(db)?;
    guide.views = stmt
        .query_map([item_type], |r| {
            Ok(GuideView {
                id: r.get(0)?,
                item_type: item_type.into(),
                position: r.get(1)?,
                name: r.get(2)?,
                container_id: r.get(3)?,
                detail_of: r.get(4)?,
                drawn_at: r
                    .get::<_, Option<String>>(5)?
                    .map(|s| serde_json::from_str(&s).expect("stored Drawn at JSON")),
            })
        })
        .map_err(db)?
        .collect::<rusqlite::Result<_>>()
        .map_err(db)?;
    let mut stmt = conn.prepare("SELECT l.id,l.view_id,l.dimension_id,l.position,l.spec FROM dimension_guide_lines l JOIN dimension_guide_views v ON v.id=l.view_id WHERE v.item_type=?1 ORDER BY v.position,l.position,l.id").map_err(db)?;
    let rows = stmt
        .query_map([item_type], |r| {
            Ok((
                r.get::<_, i64>(0)?,
                r.get::<_, i64>(1)?,
                r.get::<_, i64>(2)?,
                r.get::<_, i64>(3)?,
                r.get::<_, String>(4)?,
            ))
        })
        .map_err(db)?
        .collect::<rusqlite::Result<Vec<_>>>()
        .map_err(db)?;
    guide.lines = rows
        .into_iter()
        .map(|(id, view_id, dimension_id, position, spec)| {
            Ok(GuideLine {
                id,
                view_id,
                dimension_id,
                position,
                spec: serde_json::from_str::<GuideLineSpec>(&spec)
                    .map_err(|e| Error::InvalidData(e.to_string()))?,
            })
        })
        .collect::<Result<_>>()?;
    let mut stmt = conn.prepare("SELECT r.view_id,r.drawing_sha,r.geometry,r.kept_at FROM dimension_guide_references r JOIN dimension_guide_views v ON v.id=r.view_id WHERE v.item_type=?1 ORDER BY v.position").map_err(db)?;
    guide.references = stmt
        .query_map([item_type], |r| {
            Ok(ReferenceDrawing {
                view_id: r.get(0)?,
                drawing_sha: r.get(1)?,
                geometry: r.get(2)?,
                kept_at: r.get(3)?,
            })
        })
        .map_err(db)?
        .collect::<rusqlite::Result<_>>()
        .map_err(db)?;
    Ok(guide)
}

/// LC3 (a): the fields a guide line can show: Dimension fields with unit lengths (as before), and
/// every decimal and list-of-decimals field (a length in centimetres), ordered by key.
pub fn fields(conn: &Connection) -> Result<Vec<EligibleDimensionField>> {
    let mut stmt = conn.prepare("SELECT key,label,validations,core_type FROM attribute_definitions WHERE core_type IN ('dimension','decimal','decimal_list') ORDER BY key").map_err(db)?;
    let rows = stmt
        .query_map([], |r| {
            Ok((
                r.get::<_, String>(0)?,
                r.get::<_, String>(1)?,
                r.get::<_, String>(2)?,
                r.get::<_, String>(3)?,
            ))
        })
        .map_err(db)?
        .collect::<rusqlite::Result<Vec<_>>>()
        .map_err(db)?;
    rows.into_iter()
        .filter_map(|(key, label, raw, kind)| {
            let core_type = CoreType::parse(&kind)?;
            let value: serde_json::Value = match serde_json::from_str(&raw) {
                Ok(value) => value,
                Err(error) => return Some(Err(Error::InvalidData(error.to_string()))),
            };
            if core_type == CoreType::Dimension {
                value.get("unit_lengths_dmm")?;
            }
            Some(Ok(EligibleDimensionField {
                key,
                label,
                unit_names: value
                    .get("unit_names")
                    .cloned()
                    .unwrap_or(serde_json::Value::Null),
                core_type,
            }))
        })
        .collect()
}

/// LC3 (b): the keys of decimal and decimal-list fields used by a dimension of any guide.
pub fn length_keys(conn: &Connection) -> Result<BTreeSet<String>> {
    let mut stmt = conn
        .prepare(
            "SELECT DISTINCT key FROM attribute_definitions WHERE core_type IN ('decimal','decimal_list') \
             AND (key IN (SELECT attribute_key FROM dimension_guide_dimensions) OR key IN (SELECT attribute_key FROM dimension_guide_set_dimensions))",
        )
        .map_err(db)?;
    stmt.query_map([], |r| r.get::<_, String>(0))
        .map_err(db)?
        .collect::<rusqlite::Result<BTreeSet<_>>>()
        .map_err(db)
}

/// LC4 (a)–(c), (e): the dimension `id` (an Original one, or `set_id`'s own one) shows
/// `attribute_key`; its label becomes `None` when it was `None` or the old field's own label; every
/// drawing of a view with a line of this dimension has its values snapshot re-keyed (the old key
/// removed, the new field's current value under the new key) so no redraw follows by itself.
/// Nothing else of a drawing changes; no session change is recorded. One transaction.
pub fn dimension_field(
    conn: &mut Connection,
    set_id: Option<i64>,
    id: i64,
    attribute_key: &str,
) -> Result<()> {
    let tx = conn.transaction().map_err(db)?;
    let old: Option<(String, Option<String>)> = match set_id {
        None => tx
            .query_row(
                "SELECT attribute_key,label FROM dimension_guide_dimensions WHERE id=?1",
                [id],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
            .optional(),
        Some(set_id) => tx
            .query_row(
                "SELECT attribute_key,label FROM dimension_guide_set_dimensions WHERE set_id=?1 AND id=?2",
                params![set_id, id],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
            .optional(),
    }
    .map_err(db)?;
    let (old_key, label) = old.ok_or_else(|| Error::NotFound("dimension".into()))?;
    if old_key == attribute_key {
        return Ok(());
    }
    // PC-2: the old key and every size that names it change in this transaction.
    for table in [
        "dimension_guide_views",
        "dimension_guide_set_changes",
        "dimension_guide_set_views",
    ] {
        if set_id.is_some() && table == "dimension_guide_views" {
            continue;
        }
        let scope = match (set_id, table) {
            (None, "dimension_guide_views") => {
                "item_type=(SELECT item_type FROM dimension_guide_dimensions WHERE id=?1)"
            }
            (None, _) => {
                "set_id IN (SELECT r.id FROM template_rules r JOIN shooting_templates t ON t.id=r.template_id WHERE t.item_type=(SELECT item_type FROM dimension_guide_dimensions WHERE id=?1))"
            }
            (Some(_), _) => "set_id=?1",
        };
        let query =
            format!("SELECT rowid,drawn_at FROM {table} WHERE drawn_at IS NOT NULL AND {scope}");
        let rows: Vec<(i64, String)> = tx
            .prepare(&query)
            .map_err(db)?
            .query_map([set_id.unwrap_or(id)], |r| Ok((r.get(0)?, r.get(1)?)))
            .map_err(db)?
            .collect::<rusqlite::Result<_>>()
            .map_err(db)?;
        for (rowid, text) in rows {
            let mut value: psm_core::domain::dimension_guide::DrawnAt =
                serde_json::from_str(&text).map_err(|e| Error::InvalidData(e.to_string()))?;
            for key in value.horizontal.iter_mut().chain(value.vertical.iter_mut()) {
                if *key == old_key {
                    *key = attribute_key.to_owned();
                }
            }
            tx.execute(
                &format!("UPDATE {table} SET drawn_at=?2 WHERE rowid=?1"),
                params![
                    rowid,
                    serde_json::to_string(&value).map_err(|e| Error::InvalidData(e.to_string()))?
                ],
            )
            .map_err(db)?;
        }
    }
    let field_label = |key: &str| -> Result<Option<String>> {
        tx.query_row(
            "SELECT label FROM attribute_definitions WHERE key=?1 ORDER BY integration LIMIT 1",
            [key],
            |r| r.get(0),
        )
        .optional()
        .map_err(db)
    };
    let label = match label {
        Some(label) if Some(&label) != field_label(&old_key)?.as_ref() => Some(label),
        _ => None,
    };
    match set_id {
        None => tx.execute(
            "UPDATE dimension_guide_dimensions SET attribute_key=?2,label=?3 WHERE id=?1",
            params![id, attribute_key, label],
        ),
        Some(set_id) => tx.execute(
            "UPDATE dimension_guide_set_dimensions SET attribute_key=?3,label=?4 WHERE set_id=?1 AND id=?2",
            params![set_id, id, attribute_key, label],
        ),
    }
    .map_err(db)?;
    let core_type: Option<String> = tx
        .query_row(
            "SELECT core_type FROM attribute_definitions WHERE key=?1 ORDER BY integration LIMIT 1",
            [attribute_key],
            |r| r.get(0),
        )
        .optional()
        .map_err(db)?;
    let core_type = core_type.as_deref().and_then(CoreType::parse);
    if core_type != Some(CoreType::DecimalList) {
        match set_id {
            None => {
                tx.execute(
                    "UPDATE dimension_guide_dimensions SET count_key=NULL WHERE id=?1",
                    [id],
                )
                .map_err(db)?;
                tx.execute("UPDATE dimension_guide_set_changes SET count_key=NULL,count_changed=0 WHERE entity='dimension' AND target_id=?1", [id]).map_err(db)?;
            }
            Some(set_id) => {
                tx.execute("UPDATE dimension_guide_set_dimensions SET count_key=NULL WHERE set_id=?1 AND id=?2", params![set_id,id]).map_err(db)?;
            }
        }
    }
    let mut views: Vec<i64> = tx
        .prepare(
            "SELECT view_id FROM dimension_guide_lines WHERE dimension_id=?1 OR EXISTS (SELECT 1 FROM json_each(spec,'$.sum_of') WHERE value=?1) \
             UNION SELECT view_id FROM dimension_guide_set_lines WHERE dimension_id=?1 OR EXISTS (SELECT 1 FROM json_each(spec,'$.sum_of') WHERE value=?1)",
        )
        .map_err(db)?
        .query_map([id], |r| r.get(0))
        .map_err(db)?
        .collect::<rusqlite::Result<_>>()
        .map_err(db)?;
    views.sort_unstable();
    for view_id in views {
        let rows: Vec<(i64, i64, String)> = tx
            .prepare("SELECT id,item_id,values_snapshot FROM illustrations WHERE view_id=?1")
            .map_err(db)?
            .query_map([view_id], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))
            .map_err(db)?
            .collect::<rusqlite::Result<_>>()
            .map_err(db)?;
        for (illustration_id, item_id, snapshot) in rows {
            let mut snapshot: serde_json::Map<String, serde_json::Value> =
                serde_json::from_str(&snapshot).unwrap_or_default();
            snapshot.remove(&old_key);
            let current: Option<(String, bool, Option<String>)> = tx
                .query_row(
                    "SELECT value,valid,ai_status FROM attribute_values WHERE item_id=?1 AND key=?2",
                    params![item_id, attribute_key],
                    |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
                )
                .optional()
                .map_err(db)?;
            let entry = current
                .filter(|(_, valid, status)| *valid && status.as_deref() != Some("cleared"))
                .and_then(|(value, _, _)| serde_json::from_str::<serde_json::Value>(&value).ok())
                .zip(core_type)
                .and_then(|(value, core_type)| lengths::snapshot_value(core_type, &value));
            if let Some(entry) = entry {
                snapshot.insert(attribute_key.to_owned(), entry);
            }
            tx.execute(
                "UPDATE illustrations SET values_snapshot=?2 WHERE id=?1",
                params![
                    illustration_id,
                    serde_json::Value::Object(snapshot).to_string()
                ],
            )
            .map_err(db)?;
        }
    }
    tx.commit().map_err(db)
}

pub fn replace(conn: &mut Connection, guide: &DimensionGuide) -> Result<DimensionGuide> {
    let tx = conn.transaction().map_err(db)?;
    let old = read(&tx, &guide.item_type)?;
    let retained_views: HashSet<_> = guide
        .views
        .iter()
        .filter(|v| v.id > 0)
        .map(|v| v.id)
        .collect();
    let retained_dimensions: HashSet<_> = guide.dimensions.iter().map(|d| d.id).collect();
    let retained_lines: HashSet<_> = guide.lines.iter().map(|l| l.id).collect();
    for dimension in &old.dimensions {
        if !retained_dimensions.contains(&dimension.id) {
            tx.execute("DELETE FROM dimension_line_drafts WHERE dimension_id=?1 OR EXISTS (SELECT 1 FROM json_each(dimension_line_drafts.sum_of) WHERE value=?1)",[dimension.id]).map_err(db)?;
            tx.execute("DELETE FROM dimension_guide_set_lines WHERE EXISTS (SELECT 1 FROM json_each(spec,'$.sum_of') WHERE value=?1)", [dimension.id]).map_err(db)?;
            tx.execute(
                "DELETE FROM dimension_guide_set_changes WHERE entity='dimension' AND target_id=?1",
                [dimension.id],
            )
            .map_err(db)?;
            tx.execute(
                "DELETE FROM dimension_guide_set_lines WHERE dimension_id=?1",
                [dimension.id],
            )
            .map_err(db)?;
        }
    }
    for line in &old.lines {
        if !retained_lines.contains(&line.id) {
            tx.execute(
                "DELETE FROM dimension_guide_set_changes WHERE entity='line' AND target_id=?1",
                [line.id],
            )
            .map_err(db)?;
        }
    }
    for view in &old.views {
        if !retained_views.contains(&view.id) {
            tx.execute(
                "DELETE FROM dimension_line_drafts WHERE view_id=?1",
                [view.id],
            )
            .map_err(db)?;
            tx.execute(
                "DELETE FROM dimension_view_examples WHERE view_id=?1",
                [view.id],
            )
            .map_err(db)?;
            tx.execute(
                "DELETE FROM dimension_guide_set_changes WHERE entity='view' AND target_id=?1",
                [view.id],
            )
            .map_err(db)?;
            tx.execute(
                "DELETE FROM dimension_guide_set_lines WHERE view_id=?1",
                [view.id],
            )
            .map_err(db)?;
            tx.execute(
                "UPDATE dimension_guide_set_views SET detail_of=NULL WHERE detail_of=?1",
                [view.id],
            )
            .map_err(db)?;
        }
        tx.execute(
            "DELETE FROM dimension_guide_references WHERE view_id=?1",
            [view.id],
        )
        .map_err(db)?;
        if !retained_views.contains(&view.id) {
            tx.execute("DELETE FROM illustrations WHERE view_id=?1", [view.id])
                .map_err(db)?;
        }
        tx.execute(
            "DELETE FROM dimension_guide_lines WHERE view_id=?1",
            [view.id],
        )
        .map_err(db)?;
    }
    tx.execute(
        "DELETE FROM dimension_guide_dimensions WHERE item_type=?1",
        [&guide.item_type],
    )
    .map_err(db)?;
    tx.execute(
        "DELETE FROM dimension_guide_views WHERE item_type=?1",
        [&guide.item_type],
    )
    .map_err(db)?;
    let mut dimension_ids = HashMap::new();
    for dimension in &guide.dimensions {
        tx.execute("INSERT INTO dimension_guide_dimensions(id,item_type,position,attribute_key,label,hint,required,count_key) VALUES (?1,?2,?3,?4,?5,?6,?7,?8)",
            params![if dimension.id > 0 {Some(dimension.id)} else {None},guide.item_type,dimension.position,dimension.attribute_key,dimension.label,dimension.hint,dimension.required,dimension.count_key]).map_err(db)?;
        dimension_ids.insert(
            dimension.id,
            if dimension.id > 0 {
                dimension.id
            } else {
                tx.last_insert_rowid()
            },
        );
    }
    let mut view_ids = HashMap::new();
    for view in &guide.views {
        tx.execute("INSERT INTO dimension_guide_views(id,item_type,position,name,container_id,detail_of,drawn_at) VALUES (?1,?2,?3,?4,?5,NULL,?6)",
            params![if view.id > 0 {Some(view.id)} else {None},guide.item_type,view.position,view.name,view.container_id,view.drawn_at.as_ref().map(serde_json::to_string).transpose().map_err(|e| Error::InvalidData(e.to_string()))?]).map_err(db)?;
        view_ids.insert(
            view.id,
            if view.id > 0 {
                view.id
            } else {
                tx.last_insert_rowid()
            },
        );
    }
    for view in &guide.views {
        if let Some(detail_of) = view.detail_of {
            tx.execute(
                "UPDATE dimension_guide_views SET detail_of=?1 WHERE id=?2",
                params![view_ids.get(&detail_of), view_ids.get(&view.id)],
            )
            .map_err(db)?;
        }
    }
    for line in &guide.lines {
        let spec =
            serde_json::to_string(&line.spec).map_err(|e| Error::InvalidData(e.to_string()))?;
        tx.execute("INSERT INTO dimension_guide_lines(id,view_id,dimension_id,position,spec) VALUES (?1,?2,?3,?4,?5)",
            params![if line.id > 0 {Some(line.id)} else {None},view_ids.get(&line.view_id),dimension_ids.get(&line.dimension_id).copied().unwrap_or(line.dimension_id),line.position,spec]).map_err(db)?;
    }
    for reference in &guide.references {
        let view_id = view_ids
            .get(&reference.view_id)
            .ok_or_else(|| Error::InvalidData("reference view missing".into()))?;
        tx.execute("INSERT INTO dimension_guide_references(view_id,drawing_sha,geometry,kept_at) VALUES (?1,?2,?3,?4) ON CONFLICT(view_id) DO UPDATE SET drawing_sha=excluded.drawing_sha,geometry=excluded.geometry,kept_at=excluded.kept_at",
            params![view_id,reference.drawing_sha,reference.geometry,reference.kept_at]).map_err(db)?;
    }
    tx.commit().map_err(db)?;
    read(conn, &guide.item_type)
}

fn entity_name(entity: GuideEntity) -> &'static str {
    match entity {
        GuideEntity::Dimension => "dimension",
        GuideEntity::View => "view",
        GuideEntity::Line => "line",
    }
}
fn parse_entity(name: &str) -> Result<GuideEntity> {
    match name {
        "dimension" => Ok(GuideEntity::Dimension),
        "view" => Ok(GuideEntity::View),
        "line" => Ok(GuideEntity::Line),
        _ => Err(Error::InvalidData(format!("unknown guide entity {name}"))),
    }
}

pub fn set_read(conn: &Connection, set_id: i64, item_type: &str) -> Result<GuideSetDiff> {
    let mut diff = GuideSetDiff::empty(set_id);
    let mut stmt = conn.prepare("SELECT entity,target_id,left_out,container_id,spec,count_key,count_changed,drawn_at FROM dimension_guide_set_changes WHERE set_id=?1 ORDER BY entity,target_id").map_err(db)?;
    let rows = stmt
        .query_map([set_id], |r| {
            Ok((
                r.get::<_, String>(0)?,
                r.get::<_, i64>(1)?,
                r.get::<_, bool>(2)?,
                r.get::<_, Option<i64>>(3)?,
                r.get::<_, Option<String>>(4)?,
                r.get::<_, Option<String>>(5)?,
                r.get::<_, bool>(6)?,
                r.get::<_, Option<String>>(7)?,
            ))
        })
        .map_err(db)?
        .collect::<rusqlite::Result<Vec<_>>>()
        .map_err(db)?;
    for (entity, target_id, left_out, container_id, spec, count_key, count_changed, drawn_at) in
        rows
    {
        diff.changes.push(GuideSetChange {
            set_id,
            entity: parse_entity(&entity)?,
            target_id,
            left_out,
            container_id,
            spec: spec
                .map(|s| serde_json::from_str(&s).map_err(|e| Error::InvalidData(e.to_string())))
                .transpose()?,
            count_key,
            count_changed,
            drawn_at: drawn_at
                .map(|s| serde_json::from_str(&s).map_err(|e| Error::InvalidData(e.to_string())))
                .transpose()?,
        });
    }
    let mut stmt = conn.prepare("SELECT id,position,attribute_key,label,hint,required,count_key FROM dimension_guide_set_dimensions WHERE set_id=?1 ORDER BY position,id").map_err(db)?;
    diff.dimensions = stmt
        .query_map([set_id], |r| {
            Ok(GuideDimension {
                id: r.get(0)?,
                item_type: item_type.into(),
                position: r.get(1)?,
                attribute_key: r.get(2)?,
                label: r.get(3)?,
                hint: r.get(4)?,
                required: r.get(5)?,
                field_missing: false,
                count_key: r.get(6)?,
            })
        })
        .map_err(db)?
        .collect::<rusqlite::Result<_>>()
        .map_err(db)?;
    let mut stmt = conn.prepare("SELECT id,position,name,container_id,detail_of,drawn_at FROM dimension_guide_set_views WHERE set_id=?1 ORDER BY position,id").map_err(db)?;
    diff.views = stmt
        .query_map([set_id], |r| {
            Ok(GuideView {
                id: r.get(0)?,
                item_type: item_type.into(),
                position: r.get(1)?,
                name: r.get(2)?,
                container_id: r.get(3)?,
                detail_of: r.get(4)?,
                drawn_at: r
                    .get::<_, Option<String>>(5)?
                    .map(|s| serde_json::from_str(&s).expect("stored Drawn at JSON")),
            })
        })
        .map_err(db)?
        .collect::<rusqlite::Result<_>>()
        .map_err(db)?;
    let mut stmt = conn.prepare("SELECT id,view_id,dimension_id,position,spec FROM dimension_guide_set_lines WHERE set_id=?1 ORDER BY position,id").map_err(db)?;
    let rows = stmt
        .query_map([set_id], |r| {
            Ok((
                r.get::<_, i64>(0)?,
                r.get::<_, i64>(1)?,
                r.get::<_, i64>(2)?,
                r.get::<_, i64>(3)?,
                r.get::<_, String>(4)?,
            ))
        })
        .map_err(db)?
        .collect::<rusqlite::Result<Vec<_>>>()
        .map_err(db)?;
    for (id, view_id, dimension_id, position, spec) in rows {
        diff.lines.push(GuideLine {
            id,
            view_id,
            dimension_id,
            position,
            spec: serde_json::from_str(&spec).map_err(|e| Error::InvalidData(e.to_string()))?,
        });
    }
    Ok(diff)
}

pub fn set_replace(
    conn: &mut Connection,
    diff: &GuideSetDiff,
    item_type: &str,
) -> Result<GuideSetDiff> {
    let tx = conn.transaction().map_err(db)?;
    let old = set_read(&tx, diff.set_id, item_type)?;
    let retained_views: HashSet<_> = diff.views.iter().map(|v| v.id).collect();
    for view in &old.views {
        if !retained_views.contains(&view.id) {
            tx.execute("DELETE FROM illustrations WHERE view_id=?1", [view.id])
                .map_err(db)?;
        }
    }
    for table in [
        "dimension_guide_set_changes",
        "dimension_guide_set_dimensions",
        "dimension_guide_set_views",
        "dimension_guide_set_lines",
    ] {
        tx.execute(
            &format!("DELETE FROM {table} WHERE set_id=?1"),
            [diff.set_id],
        )
        .map_err(db)?;
    }
    for change in &diff.changes {
        tx.execute("INSERT INTO dimension_guide_set_changes(set_id,entity,target_id,left_out,container_id,spec,count_key,count_changed,drawn_at) VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9)", params![diff.set_id,entity_name(change.entity),change.target_id,change.left_out,change.container_id,change.spec.as_ref().map(serde_json::to_string).transpose().map_err(|e| Error::InvalidData(e.to_string()))?,change.count_key,change.count_changed,change.drawn_at.as_ref().map(serde_json::to_string).transpose().map_err(|e| Error::InvalidData(e.to_string()))?]).map_err(db)?;
    }
    let mut dimensions = HashMap::new();
    for d in &diff.dimensions {
        tx.execute("INSERT INTO dimension_guide_set_dimensions(id,set_id,position,attribute_key,label,hint,required,count_key) VALUES (?1,?2,?3,?4,?5,?6,?7,?8)",params![(d.id > 0).then_some(d.id),diff.set_id,d.position,d.attribute_key,d.label,d.hint,d.required,d.count_key]).map_err(db)?;
        dimensions.insert(
            d.id,
            if d.id > 0 {
                d.id
            } else {
                tx.last_insert_rowid()
            },
        );
    }
    let mut views = HashMap::new();
    for v in &diff.views {
        tx.execute("INSERT INTO dimension_guide_set_views(id,set_id,position,name,container_id,detail_of,drawn_at) VALUES (?1,?2,?3,?4,?5,NULL,?6)",params![(v.id > 0).then_some(v.id),diff.set_id,v.position,v.name,v.container_id,v.drawn_at.as_ref().map(serde_json::to_string).transpose().map_err(|e| Error::InvalidData(e.to_string()))?]).map_err(db)?;
        views.insert(
            v.id,
            if v.id > 0 {
                v.id
            } else {
                tx.last_insert_rowid()
            },
        );
    }
    for v in &diff.views {
        if let Some(detail_of) = v.detail_of {
            tx.execute(
                "UPDATE dimension_guide_set_views SET detail_of=?1 WHERE id=?2",
                params![
                    views.get(&detail_of).copied().unwrap_or(detail_of),
                    views[&v.id]
                ],
            )
            .map_err(db)?;
        }
    }
    for l in &diff.lines {
        tx.execute("INSERT INTO dimension_guide_set_lines(id,set_id,view_id,dimension_id,position,spec) VALUES (?1,?2,?3,?4,?5,?6)",params![(l.id > 0).then_some(l.id),diff.set_id,views.get(&l.view_id).copied().unwrap_or(l.view_id),dimensions.get(&l.dimension_id).copied().unwrap_or(l.dimension_id),l.position,serde_json::to_string(&l.spec).map_err(|e| Error::InvalidData(e.to_string()))?]).map_err(db)?;
    }
    tx.commit().map_err(db)?;
    set_read(conn, diff.set_id, item_type)
}

pub fn set_delete(conn: &Connection, set_id: i64) -> Result<()> {
    conn.execute(
        "DELETE FROM dimension_line_drafts WHERE set_id=?1",
        [set_id],
    )
    .map_err(db)?;
    conn.execute("DELETE FROM illustrations WHERE view_id IN (SELECT id FROM dimension_guide_set_views WHERE set_id=?1)", [set_id]).map_err(db)?;
    for table in [
        "dimension_guide_set_changes",
        "dimension_guide_set_dimensions",
        "dimension_guide_set_views",
        "dimension_guide_set_lines",
    ] {
        conn.execute(&format!("DELETE FROM {table} WHERE set_id=?1"), [set_id])
            .map_err(db)?;
    }
    Ok(())
}
