//! The platform's own activity log: a read-only view of the audit trail's platform entries.

use laravel::auth::Authenticated;
use laravel::db::col;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use serde_json::json;

use crate::models::{AreaPolicy, AuditLog, Tenant, User};

#[laravel::query]
pub struct ActivityFilters {
    /// Matches the start of the action, so `invoice.` shows every invoice action.
    action: Option<String>,
    tenant_id: Option<u64>,
}

const PER_PAGE: u64 = 50;

pub async fn index(user: Authenticated<User>, Query(filters): Query<ActivityFilters>) -> laravel::Result<Page> {
    user.authorize(AreaPolicy::platform, ()).await?;

    let action = filters.action.filter(|action| !action.trim().is_empty());
    let entries = AuditLog::within_platform_scope(async || {
        AuditLog::query()
            .filter(AuditLog::tenant_id.is_null())
            .filter(action.as_deref().map(|action| AuditLog::action.starts_with(action)))
            .filter(filters.tenant_id.map(|id| {
                col("details->tenant_id").eq(id as i64)
                    | (AuditLog::subject_type.eq("tenant") & AuditLog::subject_id.eq(id))
            }))
            .order_by(AuditLog::id.desc())
            .paginate(PER_PAGE)
            .await
    })
    .await?;

    let actor_ids: Vec<u64> = entries.items().iter().filter_map(|entry| entry.actor_id).collect();
    let actors = User::query().filter(User::id.is_in(&actor_ids)).get().await?;
    let actors: Vec<_> = actors
        .iter()
        .map(|actor| json!({ "id": actor.id, "name": actor.name }))
        .collect();
    let tenants = Tenant::query().order_by(Tenant::name.asc()).get().await?;

    Ok(inertia::render(
        "platform/activity/Index",
        props! {
            "name" => &user.name,
            "entries" => entries,
            "actors" => actors,
            "tenants" => tenants,
            "filters" => json!({ "action": action, "tenant_id": filters.tenant_id }),
        },
    ))
}
