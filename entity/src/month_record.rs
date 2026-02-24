use sea_orm::entity::prelude::*;
use serde::{Deserialize, Serialize};

/// One row per (tax_year, month_index).
/// month_index 0 = April, 11 = March  (UK tax year order)
#[derive(Clone, Debug, PartialEq, DeriveEntityModel, Serialize, Deserialize)]
#[sea_orm(table_name = "month_records")]
pub struct Model {
    #[sea_orm(primary_key)]
    pub id: i32,

    /// e.g. "2024-25"
    pub tax_year: String,

    /// 0–11  (0 = April … 11 = March)
    pub month_index: i32,

    // ── Business fields ──────────────────────────────
    /// Revenue excluding VAT (pence, to avoid float rounding)
    pub revenue_pence: i64,

    /// Business expenses (pence)
    pub expenses_pence: i64,

    /// Dividend the director chose to take this month (pence)
    pub dividend_pence: i64,
}

#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {}

impl ActiveModelBehavior for ActiveModel {}
