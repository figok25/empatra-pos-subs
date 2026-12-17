use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

use crate::models::Tenant;

/// A unit a product is counted in, such as "Kilogram" (`kg`). Tenant table: read and write it only inside
/// `within_tenant`. There is no conversion between units, and a unit is deactivated, never deleted.
#[model]
pub struct Unit {
    pub id: u64,
    pub tenant_id: u64,
    pub name: String,
    pub abbreviation: String,
    #[default]
    pub is_active: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub tenant: BelongsTo<Tenant>,
}

/// What the admin fills in for a unit.
pub struct UnitDetails {
    pub name: String,
    pub abbreviation: String,
}

#[factory(Unit)]
pub struct UnitFactory;

impl UnitFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Unit> {
        create!(Unit {
            tenant: Tenant::factory(),
            name: fake.unique().slug(),
            abbreviation: fake.unique().slug(),
            is_active: true,
        })
    }

    pub fn inactive(self) -> Self {
        self.state(|unit, _| unit.is_active(false))
    }
}
