use laravel::model::{Faker, IntoCreate, create, factory, model};
use laravel::numeric::Decimal;
use laravel::time::Timestamp;

/// A subscription plan that the Super Admin configures (blueprint 5.4). A plan is archived with `is_active`
/// rather than deleted, because subscriptions refer to it. `price` is per month in rupiah. A limit of `None`
/// means unlimited.
#[model]
pub struct Plan {
    pub id: u64,
    pub name: String,
    pub slug: String,
    pub price: Decimal,
    pub max_outlets: Option<i32>,
    pub max_users: Option<i32>,
    pub max_products: Option<i32>,
    #[default]
    pub has_members: bool,
    #[default]
    pub has_export: bool,
    #[default]
    pub has_accounting_reports: bool,
    #[default]
    pub is_active: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[factory(Plan)]
pub struct PlanFactory;

impl PlanFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Plan> {
        create!(Plan {
            name: fake.company(),
            slug: fake.unique().slug(),
            price: Decimal::from(99000),
            max_outlets: 1,
            max_users: 2,
            max_products: 500,
            has_members: false,
            has_export: false,
            has_accounting_reports: false,
            is_active: true,
        })
    }

    pub fn unlimited(self) -> Self {
        self.state(|plan, _| {
            plan.max_outlets(None::<i32>)
                .max_users(None::<i32>)
                .max_products(None::<i32>)
        })
    }

    pub fn archived(self) -> Self {
        self.state(|plan, _| plan.is_active(false))
    }
}
