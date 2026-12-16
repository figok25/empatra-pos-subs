use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

use crate::models::Tenant;

/// A place where the tenant keeps stock (blueprint 4.2). Tenant table: read and write it only inside
/// `within_tenant`. A warehouse is deactivated, never deleted. `code` is unique within the tenant.
#[model]
pub struct Warehouse {
    pub id: u64,
    pub tenant_id: u64,
    pub code: String,
    pub name: String,
    pub address: Option<String>,
    #[default]
    pub is_active: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub tenant: BelongsTo<Tenant>,
}

/// What the admin fills in for a warehouse.
pub struct WarehouseDetails {
    pub code: String,
    pub name: String,
    pub address: Option<String>,
}

#[factory(Warehouse)]
pub struct WarehouseFactory;

impl WarehouseFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Warehouse> {
        create!(Warehouse {
            tenant: Tenant::factory(),
            code: fake.unique().slug().to_uppercase(),
            name: fake.company(),
            is_active: true,
        })
    }

    pub fn inactive(self) -> Self {
        self.state(|warehouse, _| warehouse.is_active(false))
    }
}
