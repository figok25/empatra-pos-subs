use std::collections::HashMap;

use laravel::db;
use laravel::errors::Status;
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde_json::json;

use crate::actions::lock::lock_tenant;
use crate::actions::plan_limits::{Limited, PlanLimits};
use crate::models::{AuditLog, Outlet, Role, User, UserOutlet, current_tenant_id, within_tenant};

#[derive(Debug, thiserror::Error, Status)]
pub enum CashierError {
    #[error("Email sudah dipakai.")]
    #[status(422)]
    EmailTaken,
    #[error("Outlet yang dipilih tidak ditemukan atau sudah tidak aktif.")]
    #[status(422)]
    OutletUnavailable,
}

/// What the admin fills in for a cashier.
pub struct CashierDetails {
    pub name: String,
    pub email: String,
    pub outlet_ids: Vec<u64>,
}

fn active_tenant() -> laravel::Result<u64> {
    current_tenant_id().ok_or_else(|| laravel::Error::msg("there is no active tenant"))
}

/// `users` is not a tenant table (the tenant role has no rights on it), so every query here names the tenant
/// itself. A user of another tenant, an admin and a super admin all look like "not found": an admin manages
/// cashiers only.
pub async fn find_cashier(tenant_id: u64, id: u64) -> laravel::Result<User> {
    User::query()
        .filter(User::id.eq(id) & User::tenant_id.eq(tenant_id) & User::role.eq(Role::Cashier))
        .first()
        .await?
        .or_abort(404)
}

/// Admins and cashiers of the tenant who may sign in; these are the users a plan counts.
async fn count_active_users(tenant_id: u64) -> laravel::Result<u64> {
    User::query()
        .filter(User::tenant_id.eq(tenant_id) & User::deactivated_at.is_null())
        .count()
        .await
}

/// Email is unique across the whole platform (it is the sign-in name), so the check ignores the tenant. The
/// unique index on `users.email` stays the last guard.
async fn ensure_email_free(email: &str, except: Option<u64>) -> laravel::Result<()> {
    let taken = User::query()
        .filter(User::email.eq(email))
        .filter(except.map(|id| User::id.ne(id)))
        .exists()
        .await?;

    if taken {
        return Err(CashierError::EmailTaken.into());
    }

    Ok(())
}

/// The outlets picked in the form. Each must be an active outlet of the tenant. Run it inside `within_tenant`
/// with the tenant lock held, so an outlet cannot be deactivated between this check and the write.
async fn usable_outlets(ids: &[u64]) -> laravel::Result<Vec<Outlet>> {
    let mut ids = ids.to_vec();
    ids.sort_unstable();
    ids.dedup();

    if ids.is_empty() {
        return Ok(Vec::new());
    }

    let outlets = Outlet::query()
        .filter(Outlet::id.is_in(ids.clone()) & Outlet::is_active.eq(true))
        .get()
        .await?;

    if outlets.len() != ids.len() {
        return Err(CashierError::OutletUnavailable.into());
    }

    Ok(outlets)
}

/// What a sync changed, as outlet codes, for the audit entry.
struct Assigned {
    added: Vec<String>,
    removed: Vec<String>,
}

/// Makes the user's assignments to ACTIVE outlets equal `wanted`. An assignment to an inactive outlet is left
/// alone (D79): it comes back to life when the outlet is activated again. Run inside `within_tenant`.
async fn sync_outlets(tenant_id: u64, user_id: u64, wanted: &[Outlet]) -> laravel::Result<Assigned> {
    let current = UserOutlet::query()
        .filter(UserOutlet::user_id.eq(user_id))
        .get()
        .await?;
    let active: HashMap<u64, String> = Outlet::query()
        .filter(Outlet::is_active.eq(true))
        .get()
        .await?
        .into_iter()
        .map(|outlet| (outlet.id, outlet.code))
        .collect();

    let kept = |outlet_id: u64| wanted.iter().any(|outlet| outlet.id == outlet_id);
    let held = |outlet_id: u64| current.iter().any(|row| row.outlet_id == outlet_id);

    let removed: Vec<u64> = current
        .iter()
        .map(|row| row.outlet_id)
        .filter(|id| active.contains_key(id) && !kept(*id))
        .collect();
    let added: Vec<&Outlet> = wanted.iter().filter(|outlet| !held(outlet.id)).collect();

    if !removed.is_empty() {
        UserOutlet::query()
            .filter(UserOutlet::user_id.eq(user_id) & UserOutlet::outlet_id.is_in(removed.clone()))
            .delete()
            .await?;
    }

    for outlet in &added {
        create!(UserOutlet {
            tenant_id,
            user_id,
            outlet_id: outlet.id,
        })
        .await?;
    }

    let mut removed_codes: Vec<String> = removed.iter().filter_map(|id| active.get(id).cloned()).collect();
    let mut added_codes: Vec<String> = added.iter().map(|outlet| outlet.code.clone()).collect();
    removed_codes.sort();
    added_codes.sort();

    Ok(Assigned {
        added: added_codes,
        removed: removed_codes,
    })
}

/// Adds a cashier to the active tenant. The tenant row is locked first, so two requests at once take turns and
/// cannot slip past the plan's user limit. `users` is written outside `within_tenant`; the audit entry and the
/// assignments are written inside it, in the same transaction.
pub async fn create_cashier(actor: &User, details: CashierDetails, password: String) -> laravel::Result<User> {
    let tenant_id = active_tenant()?;

    db::transaction(async |_| {
        lock_tenant(tenant_id).await?;
        let limits = PlanLimits::of(tenant_id).await?;
        let active = count_active_users(tenant_id).await?;
        limits.ensure_room(Limited::Users, active)?;
        ensure_email_free(&details.email, None).await?;

        let user = create!(User {
            name: details.name.clone(),
            email: details.email.clone(),
            role: Role::Cashier,
            tenant_id,
            email_verified_at: laravel::now(),
            password: password.as_str(),
        })
        .await?;

        within_tenant(async || {
            let outlets = usable_outlets(&details.outlet_ids).await?;
            let assigned = sync_outlets(tenant_id, user.id, &outlets).await?;

            AuditLog::record(
                actor,
                "user.created",
                "user",
                user.id,
                json!({ "name": &user.name, "email": &user.email, "outlets": assigned.added }),
            )
            .await
        })
        .await?;

        Ok(user)
    })
    .await
}

/// Changes a cashier's name, email and outlets. Only the outlet changes are audited.
pub async fn update_cashier(actor: &User, id: u64, details: CashierDetails) -> laravel::Result<User> {
    let tenant_id = active_tenant()?;

    db::transaction(async |_| {
        lock_tenant(tenant_id).await?;
        let mut user = find_cashier(tenant_id, id).await?;
        ensure_email_free(&details.email, Some(user.id)).await?;

        update!(user {
            name: details.name.clone(),
            email: details.email.clone(),
        })
        .await?;

        within_tenant(async || {
            let outlets = usable_outlets(&details.outlet_ids).await?;
            let assigned = sync_outlets(tenant_id, user.id, &outlets).await?;

            if !assigned.added.is_empty() || !assigned.removed.is_empty() {
                AuditLog::record(
                    actor,
                    "user.outlets_assigned",
                    "user",
                    user.id,
                    json!({ "name": &user.name, "added": assigned.added, "removed": assigned.removed }),
                )
                .await?;
            }

            Ok(())
        })
        .await?;

        Ok(user)
    })
    .await
}

/// Activates or deactivates a cashier. Activating counts against the plan's user limit like adding one does.
/// Doing what is already done changes nothing and writes no audit entry. A deactivated user is sent out of the
/// session they have open by `resolve_tenant`.
pub async fn set_cashier_active(actor: &User, id: u64, active: bool) -> laravel::Result<User> {
    let tenant_id = active_tenant()?;

    db::transaction(async |_| {
        lock_tenant(tenant_id).await?;
        let limits = if active {
            Some(PlanLimits::of(tenant_id).await?)
        } else {
            None
        };

        let mut user = find_cashier(tenant_id, id).await?;
        if user.deactivated_at.is_none() == active {
            return Ok(user);
        }

        if let Some(limits) = &limits {
            let count = count_active_users(tenant_id).await?;
            limits.ensure_room(Limited::Users, count)?;
        }

        if active {
            update!(user {
                deactivated_at: None::<Timestamp>
            })
            .await?;
        } else {
            update!(user {
                deactivated_at: laravel::now()
            })
            .await?;
        }

        within_tenant(async || {
            let action = if active { "user.activated" } else { "user.deactivated" };

            AuditLog::record(
                actor,
                action,
                "user",
                user.id,
                json!({ "name": &user.name, "email": &user.email }),
            )
            .await
        })
        .await?;

        Ok(user)
    })
    .await
}

/// Sets a new password for a cashier. The session keeps a fingerprint of the password hash, so a new hash ends
/// every session and "remember me" cookie of that cashier. The password is never written to the audit entry.
pub async fn reset_cashier_password(actor: &User, id: u64, password: String) -> laravel::Result<User> {
    let tenant_id = active_tenant()?;

    db::transaction(async |_| {
        lock_tenant(tenant_id).await?;
        let mut user = find_cashier(tenant_id, id).await?;

        update!(user {
            password: password.as_str()
        })
        .await?;

        within_tenant(async || {
            AuditLog::record(
                actor,
                "user.password_reset",
                "user",
                user.id,
                json!({ "name": &user.name, "email": &user.email }),
            )
            .await
        })
        .await?;

        Ok(user)
    })
    .await
}

/// The cashiers of the active tenant for a list or a form, with the codes of the outlets each one is assigned to.
pub async fn assigned_outlets(user_ids: Vec<u64>) -> laravel::Result<HashMap<u64, Vec<Outlet>>> {
    within_tenant(async || {
        let rows = UserOutlet::query()
            .filter(UserOutlet::user_id.is_in(user_ids))
            .get()
            .await?;
        let ids: Vec<u64> = rows.iter().map(|row| row.outlet_id).collect();
        let outlets = Outlet::query().filter(Outlet::id.is_in(ids)).get().await?;

        let mut grouped: HashMap<u64, Vec<Outlet>> = HashMap::new();
        for row in rows {
            if let Some(outlet) = outlets.iter().find(|outlet| outlet.id == row.outlet_id) {
                grouped.entry(row.user_id).or_default().push(outlet.clone());
            }
        }
        for list in grouped.values_mut() {
            list.sort_by(|a, b| a.name.cmp(&b.name).then(a.id.cmp(&b.id)));
        }

        Ok(grouped)
    })
    .await
}
