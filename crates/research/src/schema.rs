//! `psm_research::schema::ensure`: the engine's five tables in the app database file, created by
//! an idempotent step outside the numbered migration list (`master_plan_research.md` §6.4). Run
//! by whoever opens the store for research.

use psm_core::Result;
use psm_infra::sqlite::store::SqliteStore;

pub fn ensure(store: &SqliteStore) -> Result<()> {
    store.research_transaction(|tx| {
        crate::store::create_tables(tx.conn())?;
        tx.conn().execute("INSERT OR IGNORE INTO research_call_costs SELECT id,run_id,stage,started_at,cost_micro_usd FROM research_calls", []).map_err(crate::store::db)?;
        Ok(())
    })
}
