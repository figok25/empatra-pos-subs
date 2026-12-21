use laravel::db;

/// A text that must be unique within the tenant whatever its letter case ("Kg" and "kg" are the same).
/// The validation rule `unique` cannot do this check: it runs outside the tenant scope, where the production role
/// sees no rows. So the actions ask here, inside `within_tenant`, and the unique indexes stay the last guard.
#[derive(Clone, Copy)]
pub(crate) enum Unique {
    CategoryName,
    ExpenseCategoryName,
    UnitName,
    UnitAbbreviation,
}

/// Whether another row (not `except`) already has `value`. Run it inside `within_tenant`.
pub(crate) async fn taken(which: Unique, value: &str, except: Option<u64>) -> laravel::Result<bool> {
    let except = except.map_or(0, |id| id as i64);

    let found = match which {
        Unique::CategoryName => {
            db::query!("SELECT EXISTS (SELECT 1 FROM categories WHERE lower(name) = lower({value}) AND id <> {except})")
                .scalar::<bool>()
                .await?
        }
        Unique::ExpenseCategoryName => {
            db::query!(
                "SELECT EXISTS (SELECT 1 FROM expense_categories WHERE lower(name) = lower({value}) AND id <> {except})"
            )
            .scalar::<bool>()
            .await?
        }
        Unique::UnitName => {
            db::query!("SELECT EXISTS (SELECT 1 FROM units WHERE lower(name) = lower({value}) AND id <> {except})")
                .scalar::<bool>()
                .await?
        }
        Unique::UnitAbbreviation => {
            db::query!(
                "SELECT EXISTS (SELECT 1 FROM units WHERE lower(abbreviation) = lower({value}) AND id <> {except})"
            )
            .scalar::<bool>()
            .await?
        }
    };

    Ok(found.unwrap_or(false))
}
