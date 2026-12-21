use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::numeric::Decimal;
use laravel::time::Timestamp;
use laravel::time::civil::Date;

use crate::models::Tenant;

/// A kind of expense (electricity, rent, ...). Tenant table: read and write it only inside `within_tenant`.
/// Categories are flat, and a category is deactivated, never deleted.
#[model]
pub struct ExpenseCategory {
    pub id: u64,
    pub tenant_id: u64,
    pub name: String,
    pub code: Option<String>,
    #[default]
    pub is_active: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub tenant: BelongsTo<Tenant>,
}

/// What the admin fills in for an expense category.
pub struct ExpenseCategoryDetails {
    pub name: String,
    pub code: Option<String>,
}

#[factory(ExpenseCategory)]
pub struct ExpenseCategoryFactory;

impl ExpenseCategoryFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<ExpenseCategory> {
        create!(ExpenseCategory {
            tenant: Tenant::factory(),
            name: fake.unique().slug(),
            is_active: true,
        })
    }

    pub fn inactive(self) -> Self {
        self.state(|category, _| category.is_active(false))
    }
}

/// A cost the business paid (blueprint 4.3 A). Tenant table. Final when saved, never edited: only `status`
/// changes, once, when the expense is voided.
#[model]
pub struct Expense {
    pub id: u64,
    pub tenant_id: u64,
    pub number: String,
    pub outlet_id: Option<u64>,
    pub category_id: u64,
    pub description: String,
    pub amount: Decimal,
    pub spent_on: Date,
    pub payment_method: String,
    #[default]
    pub status: String,
    pub created_by_id: Option<u64>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub tenant: BelongsTo<Tenant>,
}
