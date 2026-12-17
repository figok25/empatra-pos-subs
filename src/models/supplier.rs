use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

use crate::models::Tenant;

/// Who the tenant buys from (blueprint 4.2 E). Tenant table: read and write it only inside `within_tenant`. A
/// supplier is deactivated, never deleted. `code` is unique within the tenant.
#[model]
pub struct Supplier {
    pub id: u64,
    pub tenant_id: u64,
    pub code: String,
    pub name: String,
    pub contact_person: Option<String>,
    pub phone: Option<String>,
    pub email: Option<String>,
    pub address: Option<String>,
    pub notes: Option<String>,
    #[default]
    pub is_active: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub tenant: BelongsTo<Tenant>,
}

/// What the admin fills in for a supplier. Without a `code` the next one is handed out (`SUP-000001`).
pub struct SupplierDetails {
    pub code: Option<String>,
    pub name: String,
    pub contact_person: Option<String>,
    pub phone: Option<String>,
    pub email: Option<String>,
    pub address: Option<String>,
    pub notes: Option<String>,
}

#[factory(Supplier)]
pub struct SupplierFactory;

impl SupplierFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Supplier> {
        create!(Supplier {
            tenant: Tenant::factory(),
            code: fake.unique().slug().to_uppercase(),
            name: fake.company(),
            is_active: true,
        })
    }

    pub fn inactive(self) -> Self {
        self.state(|supplier, _| supplier.is_active(false))
    }
}
