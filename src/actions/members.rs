use laravel::db;
use laravel::errors::Status;
use laravel::model::{create, update};
use laravel::prelude::*;
use serde_json::json;

use crate::actions::lock::lock_tenant;
use crate::actions::numbered_code::{Counter, next_code};
use crate::models::{AuditLog, Member, MemberDetails, User, current_tenant_id, within_tenant};

#[derive(Debug, thiserror::Error, Status)]
pub enum MemberError {
    #[error("Kode member sudah dipakai member lain.")]
    #[status(422)]
    CodeTaken,
}

fn active_tenant() -> laravel::Result<u64> {
    current_tenant_id().ok_or_else(|| laravel::Error::msg("there is no active tenant"))
}

async fn ensure_code_free(code: &str, except: Option<u64>) -> laravel::Result<()> {
    let taken = Member::query()
        .filter(Member::code.eq(code))
        .filter(except.map(|id| Member::id.ne(id)))
        .exists()
        .await?;

    if taken {
        return Err(MemberError::CodeTaken.into());
    }

    Ok(())
}

/// Adds a member for the active tenant. Without a code the next `MBR-000001` is handed out. Members have no
/// plan limit. The tenant row is locked, so two requests take turns and never get the same code.
pub async fn create_member(details: MemberDetails) -> laravel::Result<Member> {
    let tenant_id = active_tenant()?;

    db::transaction(async |_| {
        lock_tenant(tenant_id).await?;

        within_tenant(async || {
            let code = match &details.code {
                Some(code) => {
                    ensure_code_free(code, None).await?;
                    code.clone()
                }
                None => next_code(Counter::Member, tenant_id).await?,
            };

            create!(Member {
                tenant_id,
                code,
                name: details.name,
                phone: details.phone,
                email: details.email,
                address: details.address,
                joined_on: details.joined_on,
                notes: details.notes,
            })
            .await
        })
        .await
    })
    .await
}

/// Changes a member. A blank code keeps the one it has.
pub async fn update_member(id: u64, details: MemberDetails) -> laravel::Result<Member> {
    let tenant_id = active_tenant()?;

    db::transaction(async |_| {
        lock_tenant(tenant_id).await?;

        within_tenant(async || {
            let mut member = Member::find(id).await?.or_abort(404)?;
            let code = details.code.unwrap_or_else(|| member.code.clone());
            ensure_code_free(&code, Some(member.id)).await?;

            update!(member {
                code,
                name: details.name,
                phone: details.phone,
                email: details.email,
                address: details.address,
                joined_on: details.joined_on,
                notes: details.notes,
            })
            .await?;

            Ok(member)
        })
        .await
    })
    .await
}

/// Activates or deactivates a member. Doing what is already done changes nothing and writes no audit entry.
pub async fn set_member_active(actor: &User, id: u64, active: bool) -> laravel::Result<Member> {
    let tenant_id = active_tenant()?;

    db::transaction(async |_| {
        lock_tenant(tenant_id).await?;

        within_tenant(async || {
            let mut member = Member::find(id).await?.or_abort(404)?;
            if member.is_active == active {
                return Ok(member);
            }

            update!(member { is_active: active }).await?;

            let action = if active {
                "member.activated"
            } else {
                "member.deactivated"
            };
            AuditLog::record(
                actor,
                action,
                "member",
                member.id,
                json!({ "code": &member.code, "name": &member.name }),
            )
            .await?;

            Ok(member)
        })
        .await
    })
    .await
}
