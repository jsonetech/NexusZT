//! CDP automation driver for the CME Group Trading Simulator Chrome PWA.
//!
//! Connects over Chrome DevTools Protocol (`http://127.0.0.1:9222` by default)
//! to read account balances, positions, orders, and the Options Grid, and to
//! submit Futures/Options orders or Flatten/Cancel actions.

use chromiumoxide::browser::Browser;
use chromiumoxide::page::Page;
use futures::StreamExt;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use thiserror::Error;

/// Default CDP endpoint for a Chrome/PWA instance launched with `--remote-debugging-port=9222`.
pub const DEFAULT_CME_SIM_CDP_URL: &str = "http://127.0.0.1:9222";

/// Errors returned by the CME Simulator CDP driver.
#[derive(Debug, Error)]
pub enum CmeSimError {
    /// Failed to connect to Chrome CDP endpoint.
    #[error("failed to connect to Chrome CDP at {url}: {message}")]
    Connect {
        /// CDP URL.
        url: String,
        /// Underlying error.
        message: String,
    },
    /// No matching CME Trading Simulator tab was found.
    #[error("no open Chrome tab found for CME Trading Simulator")]
    TabNotFound,
    /// JavaScript evaluation failed.
    #[error("CDP script evaluation failed: {0}")]
    Eval(String),
}

/// Order ticket parameters for CME Trading Simulator (Futures or Options).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CmeSimOrderRequest {
    /// Optional CDP URL (defaults to `http://127.0.0.1:9222`).
    pub cdp_url: Option<String>,
    /// `Futures` or `Options`.
    pub instrument_mode: String,
    /// `BUY` or `SELL`.
    pub side: String,
    /// Contract quantity (`>= 1`).
    pub quantity: u32,
    /// `Market`, `Limit`, `Stop`, or `Stop limit`.
    pub order_type: String,
    /// `DAY` or `GTC`.
    #[serde(default = "default_tif")]
    pub time_in_force: String,
    /// Limit price (required for `Limit` / `Stop limit`).
    pub limit_price: Option<f64>,
    /// Stop price (required for `Stop` / `Stop limit`).
    pub stop_price: Option<f64>,
    /// For `Options`: `PUT` or `CALL`.
    pub put_call: Option<String>,
    /// For `Options`: strike price.
    pub strike_price: Option<f64>,
}

fn default_tif() -> String {
    "DAY".to_owned()
}

async fn connect_cme_page(cdp_url: Option<&str>) -> Result<Page, CmeSimError> {
    let raw = cdp_url
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or(DEFAULT_CME_SIM_CDP_URL)
        .trim_end_matches('/');

    let ws_url = if raw.starts_with("http://") || raw.starts_with("https://") {
        let ver: Value = reqwest::get(format!("{raw}/json/version"))
            .await
            .map_err(|e| CmeSimError::Connect {
                url: raw.to_owned(),
                message: e.to_string(),
            })?
            .json()
            .await
            .map_err(|e| CmeSimError::Connect {
                url: raw.to_owned(),
                message: e.to_string(),
            })?;
        ver.get("webSocketDebuggerUrl")
            .and_then(Value::as_str)
            .ok_or_else(|| CmeSimError::Connect {
                url: raw.to_owned(),
                message: "missing webSocketDebuggerUrl in /json/version".to_owned(),
            })?
            .to_owned()
    } else {
        raw.to_owned()
    };

    let (browser, mut handler) =
        Browser::connect(&ws_url)
            .await
            .map_err(|e| CmeSimError::Connect {
                url: ws_url.clone(),
                message: e.to_string(),
            })?;

    tokio::spawn(async move { while handler.next().await.is_some() {} });
    tokio::time::sleep(std::time::Duration::from_millis(150)).await;

    let pages = browser.pages().await.map_err(|e| CmeSimError::Connect {
        url: ws_url,
        message: e.to_string(),
    })?;

    for page in &pages {
        if let Ok(Some(page_url)) = page.url().await {
            let lower = page_url.to_ascii_lowercase();
            if lower.contains("cmegroup") || lower.contains("simulator") {
                return Ok(page.clone());
            }
        }
    }

    pages.into_iter().next().ok_or(CmeSimError::TabNotFound)
}

async fn eval_json(cdp_url: Option<&str>, script: &str) -> Result<Value, CmeSimError> {
    let page = connect_cme_page(cdp_url).await?;
    let val = page
        .evaluate(script)
        .await
        .map_err(|e| CmeSimError::Eval(e.to_string()))?;
    Ok(val.into_value::<Value>().unwrap_or(Value::Null))
}

/// Read Practice/Challenge Funds, P/L, Margin, Available, and Mode from the top bar.
pub async fn get_account_summary(cdp_url: Option<&str>) -> Result<Value, CmeSimError> {
    let script = r#"(() => {
        const text = document.body ? document.body.innerText : '';
        const mode = (text.includes('Challenge mode') || text.includes('CHALLENGE FUNDS') || text.includes('Modo Desaf')) ? 'Challenge' : 'Practice';
        const grab = (pattern) => {
            const re = new RegExp('(?:' + pattern + ')[\\s\\S]{0,40}?(\\$[\\d,.-]+)', 'i');
            const m = text.match(re);
            return m ? m[1] : null;
        };
        return {
            url: window.location.href,
            mode,
            funds: grab('PRACTICE FUNDS|FONDOS DE PRACTICO|CHALLENGE FUNDS'),
            profit_loss: grab('PROFIT/LOSS|PyG'),
            margin: grab('MARGIN|MARGEN'),
            available: grab('AVAILABLE|DISPONIBLE'),
        };
    })()"#;
    eval_json(cdp_url, script).await
}

/// Read open/closed positions from the Positions Window (supports `<table>` and virtualized ARIA grids).
pub async fn list_positions(cdp_url: Option<&str>) -> Result<Value, CmeSimError> {
    let script = r#"(() => {
        const extractCells = (row) => Array.from(row.querySelectorAll('td, [role="gridcell"]')).map(c => (c.innerText || '').trim());
        const rows = Array.from(document.querySelectorAll('table tr, [role="row"]'));
        const positions = [];
        for (const r of rows) {
            const cells = extractCells(r);
            const posCell = cells.find(c => /^(Long|Short|Largo|Corto)\s+\d+/i.test(c));
            if (cells.length >= 6 && posCell) {
                positions.push({
                    symbol: cells[0],
                    contract: cells[1] || null,
                    month: cells[2] || null,
                    strike: cells[3] || null,
                    call_put: cells[4] || null,
                    position: posCell,
                    average_px: cells[6] || null,
                    unrealized_pl: cells[7] || null,
                    realized_pl: cells[8] || null,
                });
            }
        }
        return { count: positions.length, items: positions };
    })()"#;
    eval_json(cdp_url, script).await
}

/// Read orders from the Orders Window (supports `<table>` and virtualized ARIA grids).
pub async fn list_orders(cdp_url: Option<&str>) -> Result<Value, CmeSimError> {
    let script = r#"(() => {
        const extractCells = (row) => Array.from(row.querySelectorAll('td, [role="gridcell"]')).map(c => (c.innerText || '').trim());
        const rows = Array.from(document.querySelectorAll('table tr, [role="row"]'));
        const orders = [];
        for (const r of rows) {
            const cells = extractCells(r);
            const side = (cells[0] || '').toUpperCase();
            if (cells.length >= 6 && (side === 'BUY' || side === 'SELL' || side === 'COMPRAR' || side === 'VENDER')) {
                orders.push({
                    side: cells[0],
                    symbol: cells[1],
                    month: cells[2] || null,
                    strike: cells[3] || null,
                    call_put: cells[4] || null,
                    qty: cells[5] || null,
                    leaves: cells[6] || null,
                    type: cells[7] || null,
                    fill_px: cells[8] || null,
                    status: cells[11] || cells[9] || null,
                });
            }
        }
        return { count: orders.length, items: orders };
    })()"#;
    eval_json(cdp_url, script).await
}

/// Read strikes, Call Bid/Offer, and Put Bid/Offer from the Options Grid widget.
pub async fn read_options_grid(cdp_url: Option<&str>) -> Result<Value, CmeSimError> {
    let script = r#"(() => {
        const extractCells = (row) => Array.from(row.querySelectorAll('td, [role="gridcell"]')).map(c => (c.innerText || '').trim());
        const rows = Array.from(document.querySelectorAll('table tr, [role="row"]'));
        const strikes = [];
        for (const r of rows) {
            const cells = extractCells(r);
            if (cells.length >= 9 && /^\d+(\.\d+)?$/.test(cells[6] || '')) {
                strikes.push({
                    call_bid: cells[4],
                    call_offer: cells[5],
                    strike: cells[6],
                    put_bid: cells[7],
                    put_offer: cells[8],
                });
            }
        }
        return { count: strikes.length, strikes };
    })()"#;
    eval_json(cdp_url, script).await
}

/// Fill and optionally submit an order in the CME Trading Simulator Order Ticket.
///
/// When `dry_run` is `true` (e.g. `L0` shadow mode), fills the ticket without
/// clicking the final Submit button.
pub async fn submit_order(req: &CmeSimOrderRequest, dry_run: bool) -> Result<Value, CmeSimError> {
    let payload = json!({
        "instrumentMode": req.instrument_mode,
        "side": req.side,
        "quantity": req.quantity,
        "orderType": req.order_type,
        "tif": req.time_in_force,
        "limitPrice": req.limit_price,
        "stopPrice": req.stop_price,
        "putCall": req.put_call,
        "strikePrice": req.strike_price,
        "dryRun": dry_run,
    });
    let script = format!(
        r#"(() => {{
            const cfg = {payload};
            const aliases = {{
                'BUY': ['BUY', 'COMPRAR', 'BUY MKT', 'COMPRAR MKT'],
                'SELL': ['SELL', 'VENDER', 'SELL MKT', 'VENDER MKT'],
                'FUTURES': ['FUTURES', 'FUTUROS'],
                'OPTIONS': ['OPTIONS', 'OPCIONES'],
                'DAY': ['DAY', 'DÍA', 'DIA'],
                'PUT': ['PUT'],
                'CALL': ['CALL']
            }};
            const clickByText = (txt) => {{
                const key = (txt || '').trim().toUpperCase();
                const targets = aliases[key] || [key];
                const el = Array.from(document.querySelectorAll('button, [role="button"]'))
                    .find(b => b.innerText && targets.includes(b.innerText.trim().toUpperCase()));
                if (el) {{ el.click(); return true; }}
                return false;
            }};
            clickByText(cfg.instrumentMode);
            clickByText(cfg.side);
            clickByText(cfg.tif);
            if (cfg.instrumentMode.toUpperCase() === 'OPTIONS') {{
                if (cfg.putCall) clickByText(cfg.putCall);
                if (cfg.strikePrice !== null && cfg.strikePrice !== undefined) {{
                    const sel = Array.from(document.querySelectorAll('select'))
                        .find(s => Array.from(s.options).some(o => o.value == cfg.strikePrice || o.text.includes(String(cfg.strikePrice))));
                    if (sel) {{
                        const opt = Array.from(sel.options).find(o => o.value == cfg.strikePrice || o.text.includes(String(cfg.strikePrice)));
                        if (opt) {{
                            sel.value = opt.value;
                            sel.dispatchEvent(new Event('change', {{ bubbles: true }}));
                        }}
                    }}
                }}
            }}
            if (cfg.limitPrice !== null && cfg.limitPrice !== undefined) {{
                const inp = document.querySelector('input[placeholder*="Limit" i], input[aria-label*="Limit" i], input[name*="limit" i]');
                if (inp) {{
                    inp.value = String(cfg.limitPrice);
                    inp.dispatchEvent(new Event('input', {{ bubbles: true }}));
                    inp.dispatchEvent(new Event('change', {{ bubbles: true }}));
                }}
            }}
            let submitted = false;
            if (!cfg.dryRun) {{
                submitted = clickByText(cfg.side);
            }}
            const visibleButtons = Array.from(document.querySelectorAll('button, [role="button"]'))
                .map(b => (b.innerText || '').trim())
                .filter(t => t.length > 0 && t.length < 40);
            return {{
                dry_run: cfg.dryRun,
                submitted,
                visible_buttons: visibleButtons.slice(0, 40),
                order: cfg,
            }};
        }})()"#
    );
    eval_json(req.cdp_url.as_deref(), &script).await
}

/// Click `FLATTEN` / `FLATTEN ALL` / `APLANADO` in the DOM or Positions Window.
pub async fn flatten_all(cdp_url: Option<&str>) -> Result<Value, CmeSimError> {
    let script = r#"(() => {
        const btn = Array.from(document.querySelectorAll('button, [role="button"]'))
            .find(b => {
                const t = (b.innerText || '').trim().toUpperCase();
                return t.includes('FLATTEN') || t.includes('APLANAD') || t.includes('APLANAR');
            });
        if (!btn) return { clicked: false, reason: 'FLATTEN / APLANADO button not found' };
        btn.click();
        return { clicked: true, label: btn.innerText.trim() };
    })()"#;
    eval_json(cdp_url, script).await
}

/// Click `CANCEL ALL` / `CANCELAR TODO` in the Orders Window / Price Ladder.
pub async fn cancel_all(cdp_url: Option<&str>) -> Result<Value, CmeSimError> {
    let script = r#"(() => {
        const btn = Array.from(document.querySelectorAll('button, [role="button"]'))
            .find(b => {
                const t = (b.innerText || '').trim().toUpperCase();
                return t.includes('CANCEL ALL') || t.includes('CANCELAR TODO');
            });
        if (!btn) return { clicked: false, reason: 'CANCEL ALL / CANCELAR TODO button not found' };
        btn.click();
        return { clicked: true, label: btn.innerText.trim() };
    })()"#;
    eval_json(cdp_url, script).await
}
