use laravel::model::model;
use laravel::time::Timestamp;

/// A user works at an outlet (blueprint 4.2: a cashier sees only the outlets assigned to them). Tenant table: read
/// and write it only inside `within_tenant`. Rows are removed when an assignment is taken back, and kept when the
/// outlet is deactivated.
#[model]
pub struct UserOutlet {
    pub id: u64,
    pub tenant_id: u64,
    pub user_id: u64,
    pub outlet_id: u64,
    #[default]
    pub created_at: Timestamp,
}
