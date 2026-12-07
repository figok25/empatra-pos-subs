//! Phase 0 spike: proves that transactions, savepoint rollback, row locks and
//! CHECK constraints work the way the stock rules in the blueprint need.
//!
//! The probe tables are created inside each test's own transaction. PostgreSQL
//! DDL is transactional, so they disappear when the test ends and no
//! migration is needed.

use laravel::db::{self, col};
use laravel::testing::prelude::*;

async fn create_probe_tables() -> laravel::Result<()> {
    db::query!(
        "CREATE TABLE probe_stocks (
            id BIGSERIAL PRIMARY KEY,
            sku TEXT NOT NULL UNIQUE,
            qty BIGINT NOT NULL CHECK (qty >= 0)
        )"
    )
    .statement()
    .await?;

    db::query!(
        "CREATE TABLE probe_stock_movements (
            id BIGSERIAL PRIMARY KEY,
            sku TEXT NOT NULL,
            delta BIGINT NOT NULL
        )"
    )
    .statement()
    .await?;

    Ok(())
}

async fn stock_with(sku: &str, qty: i64) -> laravel::Result<()> {
    db::query!("INSERT INTO probe_stocks (sku, qty) VALUES ({sku}, {qty})")
        .insert()
        .await?;

    Ok(())
}

async fn qty_of(sku: &str) -> laravel::Result<i64> {
    db::query!("SELECT qty FROM probe_stocks WHERE sku = {sku}")
        .scalar::<i64>()
        .await?
        .ok_or_else(|| laravel::Error::msg("probe stock row is missing"))
}

async fn movement_count() -> laravel::Result<i64> {
    Ok(db::query!("SELECT COUNT(*) FROM probe_stock_movements")
        .scalar::<i64>()
        .await?
        .unwrap_or(0))
}

/// The pattern future sale and purchase code will follow: lock the row, check
/// the rule, then change stock and write the movement in one transaction.
async fn sell(sku: &str, qty: i64) -> laravel::Result<()> {
    db::transaction(async |_| {
        let available = db::table("probe_stocks")
            .filter(col("sku").eq(sku.to_string()))
            .lock_for_update()
            .value::<i64>("qty")
            .await?
            .ok_or_else(|| laravel::abort(404))?;

        if available < qty {
            return Err(laravel::abort_with(409, "insufficient stock"));
        }

        db::table("probe_stocks")
            .filter(col("sku").eq(sku.to_string()))
            .decrement("qty", qty)
            .await?;

        let delta = -qty;

        db::query!("INSERT INTO probe_stock_movements (sku, delta) VALUES ({sku}, {delta})")
            .insert()
            .await?;

        Ok(())
    })
    .await
}

#[laravel::test]
async fn a_sale_deducts_stock_and_records_a_movement(_app: Application) -> laravel::Result<()> {
    create_probe_tables().await?;
    stock_with("SKU-A", 5).await?;

    sell("SKU-A", 3).await?;

    assert_eq!(qty_of("SKU-A").await?, 2);
    assert_eq!(movement_count().await?, 1);

    Ok(())
}

#[laravel::test]
async fn a_sale_larger_than_stock_is_rejected_without_side_effects(_app: Application) -> laravel::Result<()> {
    create_probe_tables().await?;
    stock_with("SKU-A", 5).await?;

    assert!(sell("SKU-A", 10).await.is_err());

    assert_eq!(qty_of("SKU-A").await?, 5);
    assert_eq!(movement_count().await?, 0);

    Ok(())
}

#[laravel::test]
async fn a_failure_after_the_stock_change_rolls_everything_back(_app: Application) -> laravel::Result<()> {
    create_probe_tables().await?;
    stock_with("SKU-A", 5).await?;

    let result: laravel::Result<()> = db::transaction(async |_| {
        db::table("probe_stocks")
            .filter(col("sku").eq("SKU-A".to_string()))
            .decrement("qty", 3_i64)
            .await?;

        db::query!("INSERT INTO probe_stock_movements (sku, delta) VALUES ('SKU-A', -3)")
            .insert()
            .await?;

        Err(laravel::Error::msg("simulated failure after the writes"))
    })
    .await;

    assert!(result.is_err());
    assert_eq!(qty_of("SKU-A").await?, 5);
    assert_eq!(movement_count().await?, 0);

    Ok(())
}

#[laravel::test]
async fn the_database_refuses_negative_stock_even_without_app_checks(_app: Application) -> laravel::Result<()> {
    create_probe_tables().await?;
    stock_with("SKU-A", 5).await?;

    let result: laravel::Result<()> = db::transaction(async |_| {
        db::table("probe_stocks")
            .filter(col("sku").eq("SKU-A".to_string()))
            .decrement("qty", 10_i64)
            .await?;

        Ok(())
    })
    .await;

    assert!(result.is_err());
    assert_eq!(qty_of("SKU-A").await?, 5);

    Ok(())
}
