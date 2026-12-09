//! `DeskEngine` — orchestrates the `S0`–`S9` cycle, SQLite `TradeJournal`,
//! `R-14` idempotency ledger, and `R-13` kill-switch.

use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;
use std::time::{SystemTime, UNIX_EPOCH};

use rusqlite::{params, Connection};

use crate::adapter::{PaperShadowAdapter, TradingPlatform};
use crate::config::{AutonomyLevel, DeskConfig};
use crate::intelligence::CorpusStore;
use crate::risk_gate::RiskManager;
use crate::types::{
    AccountState, DeskError, ExecutionReport, JournalEntry, MarketSnapshot, RiskDecision,
    RiskVerdict, TradePlan,
};

/// Core HERMES DESK v2.0 runtime.
pub struct DeskEngine {
    config: Mutex<DeskConfig>,
    kill_switch: AtomicBool,
    journal: Mutex<Connection>,
    corpus: CorpusStore,
}

fn now_secs() -> i64 {
    i64::try_from(
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |d| d.as_secs()),
    )
    .unwrap_or(0)
}

impl DeskEngine {
    /// Open an in-memory `DeskEngine` (for tests and ephemeral gateway runs).
    ///
    /// # Errors
    ///
    /// Returns [`DeskError::Storage`] if SQLite initialization fails.
    pub fn open_in_memory(config: DeskConfig) -> Result<Self, DeskError> {
        let conn = Connection::open_in_memory()?;
        Self::init(config, conn, CorpusStore::open_in_memory()?)
    }

    /// Open a file-backed `DeskEngine` storing journal and corpus in `dir`.
    ///
    /// # Errors
    ///
    /// Returns [`DeskError::Storage`] if SQLite initialization fails.
    pub fn open_in_dir(config: DeskConfig, dir: &Path) -> Result<Self, DeskError> {
        if !dir.as_os_str().is_empty() {
            let _ = std::fs::create_dir_all(dir);
        }
        let journal = Connection::open(dir.join("desk_journal.db"))?;
        let corpus = CorpusStore::open(&dir.join("desk_corpus.db"))?;
        Self::init(config, journal, corpus)
    }

    fn init(
        config: DeskConfig,
        journal: Connection,
        corpus: CorpusStore,
    ) -> Result<Self, DeskError> {
        journal.execute_batch(
            "CREATE TABLE IF NOT EXISTS trade_journal (
                client_order_id TEXT PRIMARY KEY,
                snapshot_id TEXT NOT NULL,
                symbol TEXT NOT NULL,
                risk_decision TEXT NOT NULL,
                status TEXT NOT NULL,
                ts_utc INTEGER NOT NULL
            );",
        )?;
        Ok(Self {
            config: Mutex::new(config),
            kill_switch: AtomicBool::new(false),
            journal: Mutex::new(journal),
            corpus,
        })
    }

    /// Access the fundamental document [`CorpusStore`].
    #[must_use]
    pub fn corpus(&self) -> &CorpusStore {
        &self.corpus
    }

    /// Whether the human kill-switch (`R-13`) is currently engaged.
    #[must_use]
    pub fn is_kill_switch_active(&self) -> bool {
        self.kill_switch.load(Ordering::Relaxed)
    }

    /// Engage or release the human kill-switch (`R-13`).
    pub fn set_kill_switch(&self, active: bool) {
        self.kill_switch.store(active, Ordering::Relaxed);
    }

    /// Current [`AutonomyLevel`].
    #[must_use]
    pub fn autonomy_level(&self) -> AutonomyLevel {
        self.config
            .lock()
            .map(|c| c.autonomy_level)
            .unwrap_or(AutonomyLevel::L0)
    }

    /// Update [`AutonomyLevel`].
    pub fn set_autonomy_level(&self, level: AutonomyLevel) {
        if let Ok(mut cfg) = self.config.lock() {
            cfg.autonomy_level = level;
        }
    }

    /// Clone the current [`DeskConfig`].
    #[must_use]
    pub fn config(&self) -> DeskConfig {
        self.config.lock().map(|c| c.clone()).unwrap_or_default()
    }

    /// List recent journal entries (`R-12`).
    #[must_use]
    pub fn recent_journal(&self, limit: usize) -> Vec<JournalEntry> {
        let Ok(guard) = self.journal.lock() else {
            return Vec::new();
        };
        let Ok(mut stmt) = guard.prepare(
            "SELECT client_order_id, snapshot_id, symbol, risk_decision, status, ts_utc
             FROM trade_journal ORDER BY ts_utc DESC LIMIT ?1",
        ) else {
            return Vec::new();
        };
        let rows = stmt
            .query_map(params![i64::try_from(limit).unwrap_or(20)], |r| {
                let dec_str: String = r.get(3)?;
                let risk_decision = match dec_str.as_str() {
                    "APPROVED" => RiskDecision::Approved,
                    "REDUCED" => RiskDecision::Reduced,
                    _ => RiskDecision::Rejected,
                };
                Ok(JournalEntry {
                    client_order_id: r.get(0)?,
                    snapshot_id: r.get(1)?,
                    symbol: r.get(2)?,
                    risk_decision,
                    status: r.get(4)?,
                    ts_utc: r.get(5)?,
                })
            })
            .ok();
        rows.map(|iter| iter.flatten().collect())
            .unwrap_or_default()
    }

    fn check_and_record_idempotency(
        &self,
        plan: &TradePlan,
        decision: RiskDecision,
        status: &str,
    ) -> Result<(), DeskError> {
        let guard = self
            .journal
            .lock()
            .map_err(|_| rusqlite::Error::InvalidQuery)?;
        let exists: i64 = guard.query_row(
            "SELECT COUNT(*) FROM trade_journal WHERE client_order_id = ?1",
            params![plan.client_order_id],
            |r| r.get(0),
        )?;
        if exists > 0 {
            return Err(DeskError::DuplicateOrder(plan.client_order_id.clone()));
        }
        let dec_str = match decision {
            RiskDecision::Approved => "APPROVED",
            RiskDecision::Reduced => "REDUCED",
            RiskDecision::Rejected => "REJECTED",
        };
        guard.execute(
            "INSERT INTO trade_journal (client_order_id, snapshot_id, symbol, risk_decision, status, ts_utc)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            params![
                plan.client_order_id,
                plan.snapshot_id,
                plan.symbol,
                dec_str,
                status,
                now_secs()
            ],
        )?;
        Ok(())
    }

    /// Execute one deterministic `S0`–`S9` cycle (`RiskManager` -> `A12` Execution -> `Journal`).
    ///
    /// Uses `PaperShadowAdapter` when `platform` is `None` or `autonomy_level < L2`.
    ///
    /// # Errors
    ///
    /// Returns [`DeskError::DuplicateOrder`] on replayed `client_order_id` (`R-14`)
    /// or [`DeskError::Adapter`] if the live platform fails.
    pub async fn run_cycle(
        &self,
        snapshot: &MarketSnapshot,
        account: &AccountState,
        plan: &TradePlan,
        platform: Option<&dyn TradingPlatform>,
    ) -> Result<(RiskVerdict, ExecutionReport), DeskError> {
        let cfg = self.config();
        let ks = self.is_kill_switch_active();
        let (verdict, permit_opt) = RiskManager::evaluate(&cfg, ks, snapshot, account, plan);

        let Some(permit) = permit_opt else {
            self.check_and_record_idempotency(plan, verdict.decision, &verdict.reason)?;
            return Ok((
                verdict.clone(),
                ExecutionReport {
                    client_order_id: plan.client_order_id.clone(),
                    broker_order_id: "NONE".to_owned(),
                    mode: "VETOED".to_owned(),
                    executed: false,
                    fill_price: None,
                    message: verdict.reason,
                },
            ));
        };

        if cfg.autonomy_level < AutonomyLevel::L2 {
            let msg = format!(
                "Shadow mode ({:?}): plan validated ({} lots) but not sent live",
                cfg.autonomy_level,
                permit.order().lots
            );
            self.check_and_record_idempotency(plan, verdict.decision, &msg)?;
            return Ok((
                verdict,
                ExecutionReport {
                    client_order_id: plan.client_order_id.clone(),
                    broker_order_id: "SHADOW".to_owned(),
                    mode: format!("{:?}", cfg.autonomy_level),
                    executed: false,
                    fill_price: Some(permit.order().price),
                    message: msg,
                },
            ));
        }

        self.check_and_record_idempotency(plan, verdict.decision, "DISPATCHING")?;
        let shadow = PaperShadowAdapter;
        let adapter: &dyn TradingPlatform = platform.unwrap_or(&shadow);
        let report = adapter.place_order(permit.order()).await?;
        Ok((verdict, report))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::OrderSide;

    #[tokio::test]
    async fn l0_shadows_and_enforces_idempotency_and_l2_executes() {
        let engine = DeskEngine::open_in_memory(DeskConfig::default()).expect("open");
        let snap = MarketSnapshot {
            snapshot_id: "s1".into(),
            data_hash: "h1".into(),
            quote_age_s: 1,
            spread_mult: 1.0,
            symbol: "EURUSD".into(),
            bid: 1.1000,
            ask: 1.1002,
        };
        let acct = AccountState {
            balance: 10_000.0,
            equity: 10_000.0,
            margin_level_pct: 500.0,
            daily_dd_pct: 0.0,
            total_dd_pct: 0.0,
            open_heat_pct: 0.0,
            open_positions: 0,
        };
        let plan = TradePlan {
            client_order_id: "cid-1".into(),
            symbol: "EURUSD".into(),
            side: OrderSide::Buy,
            entry_price: 1.1002,
            stop_loss: Some(1.0952),
            take_profit: Some(1.1102),
            lots: 0.10,
            risk_pct: 0.5,
            rr_net: 2.0,
            ev_r: 0.3,
            ica_score: 0.75,
            strategy_id: "test".into(),
            snapshot_id: "s1".into(),
        };

        let (v, r) = engine
            .run_cycle(&snap, &acct, &plan, None)
            .await
            .expect("l0");
        assert_eq!(v.decision, RiskDecision::Approved);
        assert!(!r.executed);
        assert_eq!(r.broker_order_id, "SHADOW");

        // R-14: Duplicate client_order_id is blocked.
        let dup = engine.run_cycle(&snap, &acct, &plan, None).await;
        assert!(matches!(dup, Err(DeskError::DuplicateOrder(_))));

        // L2 executes through TradingPlatform.
        engine.set_autonomy_level(AutonomyLevel::L2);
        let mut plan2 = plan.clone();
        plan2.client_order_id = "cid-2".into();
        let (_, r2) = engine
            .run_cycle(&snap, &acct, &plan2, None)
            .await
            .expect("l2");
        assert!(r2.executed);
        assert_eq!(r2.broker_order_id, "PAPER-cid-2");
    }
}
