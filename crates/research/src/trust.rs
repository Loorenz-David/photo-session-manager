//! UCi (book 08A §7B, 08C §7A.5): the owner's trusted fields and texts as read from the
//! settings, and each field's record of checks (contract TR, master_plan_uc_review §5).

use psm_core::{Result, mechanisms::review::TrustedKeys};
use serde::{Deserialize, Serialize};

use crate::{config::ResearchSettings, service::ResearchService, writer::config::WriterSettings};

/// TR: the record looks at the latest this many checks of a field (over all items).
pub const TRUST_RECORD_WINDOW: u32 = 100;

/// TR: "*accepted_unchanged* of *checked* approved unchanged" for one field.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TrustRecord {
    pub key: String,
    pub accepted_unchanged: u32,
    pub checked: u32,
}

/// The trust in force: research = `research.trusted_keys ∩ fill_keys` (D-R13: an unticked fill
/// key keeps its switch but has no effect); writer = `writer.trusted_keys ∩` the writer's five
/// text keys (D-R12: anything else is ignored).
pub fn trusted_keys(research: &ResearchSettings, writer: &WriterSettings) -> TrustedKeys {
    let texts: Vec<String> = crate::writer::input::text_keys(writer)
        .into_iter()
        .map(|(_, key)| key)
        .collect();
    TrustedKeys {
        research: research
            .trusted_keys
            .iter()
            .filter(|k| research.fill_keys.contains(k))
            .cloned()
            .collect(),
        writer: writer
            .trusted_keys
            .iter()
            .filter(|k| texts.contains(k))
            .cloned()
            .collect(),
    }
}

/// The person's checks a record counts (a `trusted` acceptance at publish is not one, D-R14).
const CHECKS: &str = "'accepted','edited','cleared','kept_previous'";

impl ResearchService {
    /// The trust in force now (the live `research` and `writer` slots).
    pub fn trusted(&self) -> TrustedKeys {
        trusted_keys(&self.settings(), &self.writer_settings())
    }

    /// TR: per key, in the order given, the latest [`TRUST_RECORD_WINDOW`] checks of that key
    /// (newest `at`, then `id`, first): `checked` = how many, `accepted_unchanged` = how many of
    /// them are `accepted`. No checks → `0 of 0`.
    pub fn trust_records(&self, keys: &[String]) -> Result<Vec<TrustRecord>> {
        self.store.research_transaction(|tx| {
            let sql = format!(
                "SELECT COUNT(*), COALESCE(SUM(action = 'accepted'), 0) FROM (
                    SELECT action FROM research_feedback
                    WHERE key = ?1 AND action IN ({CHECKS})
                    ORDER BY at DESC, id DESC LIMIT ?2)"
            );
            let mut statement = tx.conn().prepare(&sql).map_err(crate::store::db)?;
            keys.iter()
                .map(|key| {
                    let (checked, accepted_unchanged) = statement
                        .query_row(rusqlite::params![key, TRUST_RECORD_WINDOW], |r| {
                            Ok((r.get::<_, u32>(0)?, r.get::<_, u32>(1)?))
                        })
                        .map_err(crate::store::db)?;
                    Ok(TrustRecord {
                        key: key.clone(),
                        accepted_unchanged,
                        checked,
                    })
                })
                .collect()
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn uci_c2e_trust_is_the_intersection_with_fill_keys_and_the_writer_texts() {
        let research = ResearchSettings {
            trusted_keys: vec!["country".into(), "wood".into()],
            fill_keys: vec!["country".into()],
            ..ResearchSettings::default()
        };
        let writer = WriterSettings {
            trusted_keys: vec!["product.title".into(), "legacy.key".into()],
            ..WriterSettings::default()
        };
        let trusted = trusted_keys(&research, &writer);
        assert_eq!(
            trusted.research.into_iter().collect::<Vec<_>>(),
            vec!["country".to_owned()]
        );
        assert_eq!(
            trusted.writer.into_iter().collect::<Vec<_>>(),
            vec!["product.title".to_owned()]
        );
    }
}
