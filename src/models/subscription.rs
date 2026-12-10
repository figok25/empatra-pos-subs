use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::numeric::Decimal;
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::{Plan, Tenant};

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum SubscriptionStatus {
    Trialing,
    Active,
    Expired,
    Canceled,
}

impl SubscriptionStatus {
    /// A tenant has at most one open subscription at a time; the database enforces it.
    pub fn is_open(self) -> bool {
        matches!(self, Self::Trialing | Self::Active)
    }
}

/// One subscription period of a tenant. It keeps the plan's name, price, limits, and features as they were when
/// it started (blueprint 5.4).
#[model]
pub struct Subscription {
    pub id: u64,
    pub tenant_id: u64,
    pub plan_id: u64,
    pub status: SubscriptionStatus,
    pub plan_name: String,
    pub price: Decimal,
    pub max_outlets: Option<i32>,
    pub max_users: Option<i32>,
    pub max_products: Option<i32>,
    pub has_members: bool,
    pub has_export: bool,
    pub has_accounting_reports: bool,
    pub starts_at: Timestamp,
    pub ends_at: Timestamp,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub tenant: BelongsTo<Tenant>,
    #[belongs_to]
    pub plan: BelongsTo<Plan>,
}

#[factory(Subscription)]
pub struct SubscriptionFactory;

impl SubscriptionFactory {
    fn definition(_fake: &mut Faker) -> impl IntoCreate<Subscription> {
        create!(Subscription {
            tenant: Tenant::factory(),
            plan: Plan::factory(),
            status: SubscriptionStatus::Trialing,
            plan_name: "Starter",
            price: Decimal::from(99000),
            max_outlets: 1,
            max_users: 2,
            max_products: 500,
            has_members: false,
            has_export: false,
            has_accounting_reports: false,
            starts_at: laravel::now(),
            ends_at: laravel::now().plus(14.days()),
        })
    }

    pub fn active(self) -> Self {
        self.state(|subscription, _| subscription.status(SubscriptionStatus::Active))
    }

    pub fn expired(self) -> Self {
        self.state(|subscription, _| subscription.status(SubscriptionStatus::Expired))
    }
}
