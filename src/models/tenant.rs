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
