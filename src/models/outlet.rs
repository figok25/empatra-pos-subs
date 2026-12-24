use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

use crate::models::Tenant;

/// A place where the tenant sells (blueprint 4.2 A). Tenant table: read and write it only inside
/// `within_tenant`. An outlet is deactivated, never deleted. `code` is unique within the tenant.
#[model]
pub struct Outlet {
    pub id: u64,
    pub tenant_id: u64,
    pub code: String,
    pub name: String,
    pub address: Option<String>,
    pub phone: Option<String>,
    pub manager_name: Option<String>,
    pub default_warehouse_id: Option<u64>,
    pub receipt_footer: Option<String>,
    #[default]
    pub is_active: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub tenant: BelongsTo<Tenant>,
}

/// What the admin fills in for an outlet.
pub struct OutletDetails {
    pub code: String,
    pub name: String,
    pub address: Option<String>,
    pub phone: Option<String>,
    pub manager_name: Option<String>,
    pub default_warehouse_id: Option<u64>,
    pub receipt_footer: Option<String>,
}

#[factory(Outlet)]
pub struct OutletFactory;

impl OutletFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Outlet> {
        create!(Outlet {
            tenant: Tenant::factory(),
            code: fake.unique().slug().to_uppercase(),
            name: fake.company(),
            is_active: true,
        })
    }

    pub fn inactive(self) -> Self {
        self.state(|outlet, _| outlet.is_active(false))
    }
}
