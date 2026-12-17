use laravel::db;

use crate::models::{Member, Supplier};

/// A kind of code the application hands out: `MBR-000001`, `SUP-000001`. Each tenant counts its own.
#[derive(Clone, Copy)]
pub(crate) enum Counter {
    Member,
    Supplier,
}

impl Counter {
    fn name(self) -> &'static str {
        match self {
            Self::Member => "member",
            Self::Supplier => "supplier",
        }
    }

    fn prefix(self) -> &'static str {
        match self {
            Self::Member => "MBR",
            Self::Supplier => "SUP",
        }
    }

    async fn in_use(self, code: &str) -> laravel::Result<bool> {
        match self {
            Self::Member => Member::query().filter(Member::code.eq(code)).exists().await,
            Self::Supplier => Supplier::query().filter(Supplier::code.eq(code)).exists().await,
        }
    }
}

/// The next free code for the tenant. Run it inside `within_tenant` while the tenant row is locked: the lock is
/// what makes two requests take turns, so they never get the same number. A number whose code an admin already
/// typed in by hand is skipped.
pub(crate) async fn next_code(counter: Counter, tenant_id: u64) -> laravel::Result<String> {
    let tenant_id = tenant_id as i64;
    let name = counter.name();

    loop {
        let number = db::query!(
            "INSERT INTO tenant_counters (tenant_id, name, last_value) VALUES ({tenant_id}, {name}, 1)
             ON CONFLICT (tenant_id, name) DO UPDATE SET last_value = tenant_counters.last_value + 1, updated_at = now()
             RETURNING last_value"
        )
        .scalar::<i64>()
        .await?
        .unwrap_or(1);

        let code = format!("{}-{number:06}", counter.prefix());
        if !counter.in_use(&code).await? {
            return Ok(code);
        }
    }
}
