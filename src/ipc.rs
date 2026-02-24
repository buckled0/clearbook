use sea_orm::DatabaseConnection;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::db;

// ─── Message shapes ──────────────────────────────────────────────────────────

/// Every message the frontend sends has a `cmd` field and an optional `payload`.
#[derive(Debug, Deserialize)]
pub struct IpcMessage {
    pub cmd:     String,
    pub payload: Option<Value>,
}

/// Response envelope sent back to the frontend via `window.__ipc_response(json)`.
#[derive(Debug, Serialize)]
pub struct IpcResponse {
    pub ok:   bool,
    pub data: Value,
}

// ─── Payload shapes ──────────────────────────────────────────────────────────

#[derive(Debug, Deserialize)]
struct SaveMonthPayload {
    tax_year:    String,
    month_index: i32,
    revenue:     f64,
    expenses:    f64,
    dividend:    f64,
}

#[derive(Debug, Deserialize)]
struct LoadYearPayload {
    tax_year: String,
}

// ─── Dispatcher ──────────────────────────────────────────────────────────────

/// Handle one IPC message, returns the JSON string to eval back in the webview.
pub async fn handle(db: &DatabaseConnection, raw: &str) -> String {
    let response = match dispatch(db, raw).await {
        Ok(data) => IpcResponse { ok: true,  data },
        Err(e)   => IpcResponse { ok: false, data: Value::String(e) },
    };
    // We call a global JS function the frontend exposes
    format!(
        "window.__ipcResponse({})",
        serde_json::to_string(&response).unwrap()
    )
}

async fn dispatch(db: &DatabaseConnection, raw: &str) -> Result<Value, String> {
    let msg: IpcMessage = serde_json::from_str(raw)
        .map_err(|e| format!("Bad IPC JSON: {e}"))?;

    match msg.cmd.as_str() {
        // ── load_year ─────────────────────────────────────────────────────
        // payload: { tax_year: "2024-25" }
        // returns: [ { month_index, revenue, expenses, dividend }, ... ]
        "load_year" => {
            let p: LoadYearPayload = parse_payload(msg.payload)?;
            let rows = db::load_year(db, &p.tax_year)
                .await
                .map_err(|e| e.to_string())?;

            let arr: Vec<Value> = rows
                .into_iter()
                .map(|(idx, rev, exp, div)| {
                    serde_json::json!({
                        "month_index": idx,
                        "revenue":     rev,
                        "expenses":    exp,
                        "dividend":    div,
                    })
                })
                .collect();

            Ok(Value::Array(arr))
        }

        // ── save_month ────────────────────────────────────────────────────
        // payload: { tax_year, month_index, revenue, expenses, dividend }
        // returns: { saved: true }
        "save_month" => {
            let p: SaveMonthPayload = parse_payload(msg.payload)?;
            db::save_month(db, &p.tax_year, p.month_index, p.revenue, p.expenses, p.dividend)
                .await
                .map_err(|e| e.to_string())?;
            Ok(serde_json::json!({ "saved": true }))
        }

        other => Err(format!("Unknown command: {other}")),
    }
}

fn parse_payload<T: for<'de> Deserialize<'de>>(payload: Option<Value>) -> Result<T, String> {
    let v = payload.ok_or("Missing payload")?;
    serde_json::from_value(v).map_err(|e| format!("Bad payload: {e}"))
}
