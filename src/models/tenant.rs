use laravel::model::{Faker, IntoCreate, create, factory, model};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum TenantStatus {
    Active,
    Suspended,
}

#[model]
pub struct Tenant {
    pub id: u64,
    pub name: String,
    pub slug: String,
    pub status: TenantStatus,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

/// The context key that holds the active tenant's id. Queued jobs inherit it from the code that dispatched them.
const CONTEXT_KEY: &str = "tenant_id";

/// The active tenant for this request or job, or `None` for platform work. It is only ever set by
/// `resolve_tenant` from the signed-in user, never from anything the client sends.
pub fn current_tenant_id() -> Option<u64> {
    laravel::context::get(CONTEXT_KEY)
}

pub(crate) fn set_current_tenant_id(tenant_id: u64) {
    laravel::context::add(CONTEXT_KEY, tenant_id);
}

#[factory(Tenant)]
pub struct TenantFactory;

impl TenantFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Tenant> {
        create!(Tenant {
            name: fake.company(),
            slug: fake.unique().slug(),
            status: TenantStatus::Active,
        })
    }

    pub fn suspended(self) -> Self {
        self.state(|tenant, _| tenant.status(TenantStatus::Suspended))
    }
}
