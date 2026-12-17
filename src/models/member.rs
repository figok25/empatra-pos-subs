use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;
use laravel::time::civil::Date;

use crate::models::Tenant;

/// A customer the tenant knows by name (blueprint 4.2 D). Tenant table: read and write it only inside
/// `within_tenant`. A member is deactivated, never deleted. `code` is unique within the tenant; `phone` is not.
#[model]
pub struct Member {
    pub id: u64,
    pub tenant_id: u64,
    pub code: String,
    pub name: String,
    pub phone: String,
    pub email: Option<String>,
    pub address: Option<String>,
    pub joined_on: Date,
    pub notes: Option<String>,
    #[default]
    pub is_active: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub tenant: BelongsTo<Tenant>,
}

/// What the admin fills in for a member. Without a `code` the next one is handed out (`MBR-000001`).
pub struct MemberDetails {
    pub code: Option<String>,
    pub name: String,
    pub phone: String,
    pub email: Option<String>,
    pub address: Option<String>,
    pub joined_on: Date,
    pub notes: Option<String>,
}

#[factory(Member)]
pub struct MemberFactory;

impl MemberFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Member> {
        create!(Member {
            tenant: Tenant::factory(),
            code: fake.unique().slug().to_uppercase(),
            name: fake.name(),
            phone: "081234567890",
            joined_on: laravel::time::today(),
            is_active: true,
        })
    }

    pub fn inactive(self) -> Self {
        self.state(|member, _| member.is_active(false))
    }
}
