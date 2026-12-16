use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::numeric::Decimal;
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::{Plan, Tenant, TenantStatus};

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

/// Days after a subscription ends during which the tenant keeps full access.
const GRACE_DAYS: i32 = 7;

/// What a tenant may do right now, worked out from its status and subscriptions. A tenant keeps its login and
/// its data when `Lapsed`, but its operational work (the cashier) stops (blueprint 5.3).
#[derive(Clone, Debug, Serialize)]
#[serde(tag = "state", rename_all = "snake_case")]
pub enum TenantAccess {
    Active {
        plan_name: String,
        ends_at: Timestamp,
        trialing: bool,
    },
    Grace {
        plan_name: String,
        until: Timestamp,
    },
    /// No subscription or its grace period is over. `plan_name` is `None` when the tenant never had one.
    Lapsed {
        plan_name: Option<String>,
    },
    Suspended,
}

impl TenantAccess {
    /// Reads the tenant's latest subscription by its dates, not its status, so access ends on time even before
    /// anything marks the subscription `expired`. A canceled subscription gives no grace.
    pub async fn of(tenant: &Tenant) -> laravel::Result<Self> {
        if tenant.status == TenantStatus::Suspended {
            return Ok(Self::Suspended);
        }

        let Some(subscription) = Subscription::latest_for(tenant.id).await? else {
            return Ok(Self::Lapsed { plan_name: None });
        };

        let grace_ends_at = subscription.ends_at.plus(GRACE_DAYS.days());

        Ok(if subscription.ends_at.is_future() {
            Self::Active {
                trialing: subscription.status == SubscriptionStatus::Trialing,
                plan_name: subscription.plan_name,
                ends_at: subscription.ends_at,
            }
        } else if grace_ends_at.is_future() {
            Self::Grace {
                plan_name: subscription.plan_name,
                until: grace_ends_at,
            }
        } else {
            Self::Lapsed {
                plan_name: Some(subscription.plan_name),
            }
        })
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

impl Subscription {
    /// The subscription that governs a tenant right now: the one that ends last, canceled ones aside. Access and
    /// plan limits both read it, so they can never disagree.
    pub async fn latest_for(tenant_id: u64) -> laravel::Result<Option<Self>> {
        Self::query()
            .filter(Self::tenant_id.eq(tenant_id) & Self::status.ne(SubscriptionStatus::Canceled))
            .latest(Self::ends_at)
            .first()
            .await
    }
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

    /// A period that ended `days` days ago, whatever its status says.
    pub fn ended_days_ago(self, days: i32) -> Self {
        self.state(move |subscription, _| {
            subscription
                .starts_at(laravel::now().minus((days + 14).days()))
                .ends_at(laravel::now().minus(days.days()))
        })
    }

    pub fn expired(self) -> Self {
        self.state(|subscription, _| subscription.status(SubscriptionStatus::Expired))
    }
}
