use laravel::db;
use laravel::model::model;
use laravel::time::Timestamp;

use crate::models::{User, current_tenant_id};

/// One sensitive action. Rows are only ever appended: the app role may read its own tenant's rows and insert,
/// never update or delete. A `tenant_id` of `None` marks a platform action.
#[model]
pub struct AuditLog {
    pub id: u64,
    pub tenant_id: Option<u64>,
    pub actor_id: Option<u64>,
    pub action: String,
    pub subject_type: String,
    pub subject_id: u64,
    pub details: serde_json::Value,
    pub created_at: Timestamp,
}

impl AuditLog {
    /// Appends an entry for the active tenant, or a platform entry when there is none. Call it inside the
    /// transaction that makes the change, so the two succeed or fail together.
    ///
    /// This inserts without `RETURNING`: a platform row is invisible to the tenant's read policy, so reading it
    /// back in the same statement would be refused. The insert policy lets a scope write only its own tenant's
    /// rows, or platform rows.
    pub async fn record(
        actor: &User,
        action: &str,
        subject_type: &str,
        subject_id: u64,
        details: serde_json::Value,
    ) -> laravel::Result<()> {
        Self::append(
            current_tenant_id().map(|id| id as i64),
            Some(actor),
            action,
            subject_type,
            subject_id,
            details,
        )
        .await
    }

    /// Appends a platform entry even while a tenant is active. Use it when a tenant user changes a platform table,
    /// such as submitting a payment: the runtime role has no tenant setting outside `within_tenant`, so only a
    /// platform row (no `tenant_id`) passes the insert policy. Put the tenant's id in `details`.
    pub async fn record_for_platform(
        actor: &User,
        action: &str,
        subject_type: &str,
        subject_id: u64,
        details: serde_json::Value,
    ) -> laravel::Result<()> {
        Self::append(None, Some(actor), action, subject_type, subject_id, details).await
    }

    /// Appends a platform entry for something the system did on its own, such as a scheduled job. It has no actor.
    pub async fn record_by_system(
        action: &str,
        subject_type: &str,
        subject_id: u64,
        details: serde_json::Value,
    ) -> laravel::Result<()> {
        Self::append(None, None, action, subject_type, subject_id, details).await
    }

    /// Runs `read` with the platform scope on, which is what lets the Super Admin read platform entries (see the
    /// `audit_logs_platform_select` policy). The setting lasts for this transaction only.
    pub async fn within_platform_scope<T>(read: impl AsyncFnOnce() -> laravel::Result<T>) -> laravel::Result<T> {
        db::transaction(async |_| {
            db::query!("SELECT set_config('app.scope', 'platform', true)")
                .scalar::<String>()
                .await?;

            let result = read().await?;

            db::query!("SELECT set_config('app.scope', '', true)")
                .scalar::<String>()
                .await?;

            Ok(result)
        })
        .await
    }

    async fn append(
        tenant_id: Option<i64>,
        actor: Option<&User>,
        action: &str,
        subject_type: &str,
        subject_id: u64,
        details: serde_json::Value,
    ) -> laravel::Result<()> {
        let actor_id = actor.map(|actor| actor.id as i64);
        let subject_id = subject_id as i64;

        db::query!(
            "INSERT INTO audit_logs (tenant_id, actor_id, action, subject_type, subject_id, details)
            VALUES ({tenant_id}, {actor_id}, {action}, {subject_type}, {subject_id}, {details})"
        )
        .insert()
        .await?;

        Ok(())
    }
}
