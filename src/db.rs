use std::path::PathBuf;

use sea_orm::{
    ActiveModelTrait, ActiveValue::Set, ColumnTrait, DatabaseConnection,
    EntityTrait, QueryFilter, Statement, ConnectionTrait,
};

use entity::month_record::{self, ActiveModel, Entity as MonthRecord};

pub fn db_path() -> PathBuf {
    let base = dirs::data_local_dir().unwrap_or_else(|| PathBuf::from("."));
    let dir  = base.join("clearbook");
    std::fs::create_dir_all(&dir).ok();
    dir.join("clearbook.db")
}

/// Open the database and ensure the schema exists (no migration crate needed).
pub async fn init() -> Result<DatabaseConnection, sea_orm::DbErr> {
    let path = db_path();
    let url  = format!("sqlite://{}?mode=rwc", path.display());
    let db   = sea_orm::Database::connect(&url).await?;

    // Create table if it doesn't exist — idempotent, safe to run every launch.
    db.execute(Statement::from_string(
        sea_orm::DatabaseBackend::Sqlite,
        r#"
        CREATE TABLE IF NOT EXISTS month_records (
            id              INTEGER PRIMARY KEY AUTOINCREMENT,
            tax_year        TEXT    NOT NULL,
            month_index     INTEGER NOT NULL,
            revenue_pence   INTEGER NOT NULL DEFAULT 0,
            expenses_pence  INTEGER NOT NULL DEFAULT 0,
            dividend_pence  INTEGER NOT NULL DEFAULT 0,
            UNIQUE (tax_year, month_index)
        )
        "#,
    ))
    .await?;

    Ok(db)
}

// ─── Pence helpers ───────────────────────────────────────────────────────────

pub fn to_pence(pounds: f64) -> i64   { (pounds * 100.0).round() as i64 }
pub fn from_pence(pence: i64) -> f64  { pence as f64 / 100.0 }

// ─── CRUD ────────────────────────────────────────────────────────────────────

pub async fn load_year(
    db: &DatabaseConnection,
    tax_year: &str,
) -> Result<Vec<(i32, f64, f64, f64)>, sea_orm::DbErr> {
    let rows = MonthRecord::find()
        .filter(month_record::Column::TaxYear.eq(tax_year))
        .all(db)
        .await?;

    Ok(rows
        .into_iter()
        .map(|r| (
            r.month_index,
            from_pence(r.revenue_pence),
            from_pence(r.expenses_pence),
            from_pence(r.dividend_pence),
        ))
        .collect())
}

pub async fn save_month(
    db: &DatabaseConnection,
    tax_year: &str,
    month_index: i32,
    revenue: f64,
    expenses: f64,
    dividend: f64,
) -> Result<(), sea_orm::DbErr> {
    let existing = MonthRecord::find()
        .filter(month_record::Column::TaxYear.eq(tax_year))
        .filter(month_record::Column::MonthIndex.eq(month_index))
        .one(db)
        .await?;

    if let Some(row) = existing {
        let mut active: ActiveModel = row.into();
        active.revenue_pence   = Set(to_pence(revenue));
        active.expenses_pence  = Set(to_pence(expenses));
        active.dividend_pence  = Set(to_pence(dividend));
        active.update(db).await?;
    } else {
        ActiveModel {
            tax_year:       Set(tax_year.to_owned()),
            month_index:    Set(month_index),
            revenue_pence:  Set(to_pence(revenue)),
            expenses_pence: Set(to_pence(expenses)),
            dividend_pence: Set(to_pence(dividend)),
            ..Default::default()
        }
        .insert(db)
        .await?;
    }

    Ok(())
}
