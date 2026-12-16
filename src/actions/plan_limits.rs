use laravel::errors::Status;

use crate::models::Subscription;

/// What a plan limits.
#[derive(Clone, Copy)]
pub enum Limited {
    Outlets,
    Users,
    Products,
}

impl Limited {
    fn label(self) -> &'static str {
        match self {
            Self::Outlets => "outlet",
            Self::Users => "user",
            Self::Products => "produk",
        }
    }
}

#[derive(Debug, thiserror::Error, Status)]
pub enum PlanLimitError {
    #[error("Usaha ini belum punya paket langganan. Pilih paket lebih dulu.")]
    #[status(409)]
    NoPlan,
    #[error(
        "Batas {what} paket {plan} sudah tercapai ({max}). Nonaktifkan yang tidak dipakai, atau perpanjang atau pilih paket."
    )]
    #[status(409)]
    Reached { what: &'static str, plan: String, max: i32 },
}

/// The limits and features of the plan a tenant is on, read from its subscription (blueprint 5.4: a subscription
/// keeps the plan's terms as they were when it started). A limit of `None` means unlimited.
pub struct PlanLimits {
    plan_name: String,
    max_outlets: Option<i32>,
    max_users: Option<i32>,
    max_products: Option<i32>,
}

impl PlanLimits {
    /// The limits of the tenant's current plan, or `None` when it has no subscription.
    pub async fn find(tenant_id: u64) -> laravel::Result<Option<Self>> {
        Ok(Subscription::latest_for(tenant_id).await?.map(|subscription| Self {
            plan_name: subscription.plan_name,
            max_outlets: subscription.max_outlets,
            max_users: subscription.max_users,
            max_products: subscription.max_products,
        }))
    }

    /// Like `find`, but a tenant without a plan is an error: nothing may be added without one.
    pub async fn of(tenant_id: u64) -> laravel::Result<Self> {
        Ok(Self::find(tenant_id).await?.ok_or(PlanLimitError::NoPlan)?)
    }

    pub fn max(&self, what: Limited) -> Option<i32> {
        match what {
            Limited::Outlets => self.max_outlets,
            Limited::Users => self.max_users,
            Limited::Products => self.max_products,
        }
    }

    /// Fails when `active` (the count of active rows) leaves no room for one more. A tenant that fell below
    /// its old plan keeps what it has, but cannot add or reactivate anything until it is under the limit.
    pub fn ensure_room(&self, what: Limited, active: u64) -> Result<(), PlanLimitError> {
        match self.max(what) {
            Some(max) if active >= max as u64 => Err(PlanLimitError::Reached {
                what: what.label(),
                plan: self.plan_name.clone(),
                max,
            }),
            _ => Ok(()),
        }
    }
}
