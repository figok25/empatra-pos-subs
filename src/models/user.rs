use laravel::auth::{Authenticatable, RememberToken, policy};
use laravel::hash::PasswordHash;
use laravel::model::{Faker, IntoCreate, create, factory, model};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::Tenant;

/// A super admin belongs to the platform and has no tenant. Every other role belongs to exactly one tenant;
/// the `users_role_tenant_check` constraint enforces both rules in the database.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum Role {
    SuperAdmin,
    TenantAdmin,
    Cashier,
}

#[model]
#[derive(Authenticatable)]
pub struct User {
    pub id: u64,
    pub name: String,
    pub email: String,
    pub role: Role,
    pub tenant_id: Option<u64>,
    pub email_verified_at: Option<Timestamp>,
    /// Set when an admin deactivates the user; empty for a user who may sign in.
    pub deactivated_at: Option<Timestamp>,
    #[serde(skip)]
    pub password: PasswordHash,
    #[serde(skip)]
    pub remember_token: Option<RememberToken>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

/// Which part of the application a user may enter. Hiding a menu is not protection, so every area route
/// still calls `authorize` with one of these abilities.
pub struct AreaPolicy;

#[policy]
impl AreaPolicy {
    pub fn platform(user: &User) -> bool {
        user.role == Role::SuperAdmin
    }

    pub fn admin_panel(user: &User) -> bool {
        user.role == Role::TenantAdmin
    }

    /// Admins may also sell (blueprint 3.4: sales is "Ya" for both Admin Tenant and Kasir).
    pub fn cashier_panel(user: &User) -> bool {
        matches!(user.role, Role::TenantAdmin | Role::Cashier)
    }
}

#[factory(User)]
pub struct UserFactory;

impl UserFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<User> {
        create!(User {
            name: fake.name(),
            email: fake.unique().email(),
            email_verified_at: laravel::now(),
            password: "password",
            role: Role::SuperAdmin,
        })
    }

    pub fn tenant_admin(self, tenant: &Tenant) -> Self {
        let tenant_id = tenant.id;
        self.state(move |user, _| user.role(Role::TenantAdmin).tenant_id(Some(tenant_id)))
    }

    pub fn cashier(self, tenant: &Tenant) -> Self {
        let tenant_id = tenant.id;
        self.state(move |user, _| user.role(Role::Cashier).tenant_id(Some(tenant_id)))
    }

    pub fn deactivated(self) -> Self {
        self.state(|user, _| user.deactivated_at(laravel::now()))
    }

    pub fn unverified(self) -> Self {
        self.state(|user, _| user.email_verified_at(None::<Timestamp>))
    }
}
