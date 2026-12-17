use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

use crate::models::Tenant;

/// A group of products (blueprint 4.2 B). Tenant table: read and write it only inside `within_tenant`. Categories
/// are flat, and a category is deactivated, never deleted.
#[model]
pub struct Category {
    pub id: u64,
    pub tenant_id: u64,
    pub name: String,
    pub code: Option<String>,
    #[default]
    pub is_active: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub tenant: BelongsTo<Tenant>,
}

/// What the admin fills in for a category.
pub struct CategoryDetails {
    pub name: String,
    pub code: Option<String>,
}

#[factory(Category)]
pub struct CategoryFactory;

impl CategoryFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Category> {
        create!(Category {
            tenant: Tenant::factory(),
            name: fake.unique().slug(),
            is_active: true,
        })
    }

    pub fn inactive(self) -> Self {
        self.state(|category, _| category.is_active(false))
    }
}
