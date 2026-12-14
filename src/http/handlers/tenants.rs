use laravel::auth::Authenticated;
use laravel::db;
use laravel::hash::Password;
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::validation::ValidatesRequest;
use serde_json::json;

use crate::actions;
use crate::models::{
    AreaPolicy, AuditLog, Invoice, Plan, PlatformPayment, Role, Subscription, SubscriptionStatus, Tenant, TenantAccess,
    TenantStatus, User,
};

#[laravel::input]
pub struct StoreTenant {
    #[validate(required.message(":Attribute wajib diisi."), max_length(255).message(":Attribute maksimal :max karakter."), label = "nama tenant")]
    name: String,
    #[transform(lowercase)]
    #[validate(bail, required.message(":Attribute wajib diisi."), min_length(3).message(":Attribute minimal :min karakter."), max_length(63).message(":Attribute maksimal :max karakter."), regex(r"\A[a-z0-9]+(-[a-z0-9]+)*\z").message("Format :attribute tidak valid."), unique(Tenant::slug).message(":Attribute sudah dipakai."), label = "slug tenant")]
    slug: String,
    #[validate(required.message(":Attribute wajib diisi."), max_length(255).message(":Attribute maksimal :max karakter."), label = "nama admin")]
    admin_name: String,
    #[transform(lowercase)]
    #[validate(bail, required.message(":Attribute wajib diisi."), email.message(":Attribute harus berupa alamat email yang valid."), max_length(255).message(":Attribute maksimal :max karakter."), unique(User::email).message(":Attribute sudah dipakai."), label = "email admin")]
    admin_email: String,
    #[validate(required.message(":Attribute wajib diisi."), password.message(":Attribute minimal 8 karakter."), confirmed.message("Konfirmasi :attribute tidak cocok."), label = "kata sandi admin")]
    admin_password: Password,
    #[validate(regex(r"\A\+?[0-9][0-9 \-]{5,18}\z").message("Format :attribute tidak valid."), label = "telepon pemilik")]
    owner_phone: Option<String>,
    #[serde(default)]
    start_trial: bool,
    #[validate(required_if_accepted(start_trial).message(":Attribute wajib diisi bila trial dipilih."), exists(Plan::id, filter = Plan::is_active.eq(true)).message(":Attribute yang dipilih tidak valid."), invalid = ":Attribute tidak valid.", label = "paket trial")]
    trial_plan_id: Option<u64>,
    #[validate(required_if_accepted(start_trial).message(":Attribute wajib diisi bila trial dipilih."), min_value(1).message(":Attribute minimal :min."), max_value(90).message(":Attribute maksimal :max."), invalid = ":Attribute tidak valid.", label = "lama trial")]
    trial_days: Option<i32>,
}

impl ValidatesRequest for StoreTenant {
    /// Runs before validation, so a non-Super Admin never learns which slugs and emails are taken.
    async fn authorize(request: &Request) -> laravel::Result<bool> {
        request.can(AreaPolicy::platform, ()).await
    }
}

pub async fn create(user: Authenticated<User>) -> laravel::Result<Page> {
    user.authorize(AreaPolicy::platform, ()).await?;

    let plans = Plan::query()
        .filter(Plan::is_active.eq(true))
        .order_by(Plan::price.asc())
        .get()
        .await?;

    Ok(inertia::render(
        "platform/tenants/Create",
        props! { "name" => &user.name, "plans" => plans },
    ))
}

/// Creates a tenant and its first admin, and starts its trial when asked, in one transaction.
pub async fn store(actor: Authenticated<User>, Valid(form): Valid<StoreTenant>) -> laravel::Result<Redirect> {
    db::transaction(async |_| {
        let tenant = create!(Tenant {
            name: &form.name,
            slug: &form.slug,
            status: TenantStatus::Active,
            owner_phone: &form.owner_phone,
        })
        .await?;

        let admin = create!(User {
            name: &form.admin_name,
            email: &form.admin_email,
            password: &form.admin_password,
            role: Role::TenantAdmin,
            tenant_id: tenant.id,
        })
        .await?;

        AuditLog::record(
            &actor,
            "tenant.created",
            "tenant",
            tenant.id,
            json!({ "name": tenant.name, "slug": tenant.slug, "admin_id": admin.id }),
        )
        .await?;

        if let (true, Some(plan_id), Some(days)) = (form.start_trial, form.trial_plan_id, form.trial_days) {
            let plan = Plan::find_or_fail(plan_id).await?;

            actions::start_trial(&actor, &tenant, &plan, days, 0).await?;
        }

        Ok(())
    })
    .await?;

    Ok(Redirect::to("/platform").with("status", "Tenant berhasil dibuat."))
}

#[laravel::input]
pub struct SuspendTenant {
    #[validate(required.message(":Attribute wajib diisi."), max_length(500).message(":Attribute maksimal :max karakter."), label = "alasan")]
    reason: String,
}

impl ValidatesRequest for SuspendTenant {
    async fn authorize(request: &Request) -> laravel::Result<bool> {
        request.can(AreaPolicy::platform, ()).await
    }
}

pub async fn show(user: Authenticated<User>, tenant: Tenant) -> laravel::Result<Page> {
    user.authorize(AreaPolicy::platform, ()).await?;

    let access = TenantAccess::of(&tenant).await?;
    let subscriptions = Subscription::query()
        .filter(Subscription::tenant_id.eq(tenant.id))
        .latest(Subscription::starts_at)
        .get()
        .await?;
    let invoices = Invoice::query()
        .filter(Invoice::tenant_id.eq(tenant.id))
        .latest(Invoice::issued_at)
        .limit(20)
        .get()
        .await?;
    let plans = Plan::query()
        .filter(Plan::is_active.eq(true))
        .order_by(Plan::price.asc())
        .get()
        .await?;
    let has_open_subscription = subscriptions.iter().any(|subscription| subscription.status.is_open());
    let trial_running = subscriptions
        .iter()
        .any(|subscription| subscription.status == SubscriptionStatus::Trialing);
    let owner = User::query()
        .filter(User::tenant_id.eq(tenant.id) & User::role.eq(Role::TenantAdmin))
        .order_by(User::id.asc())
        .first()
        .await?
        .map(|owner| json!({ "name": owner.name, "email": owner.email }));
    let user_count = User::query().filter(User::tenant_id.eq(tenant.id)).count().await?;
    let payments = PlatformPayment::query()
        .filter(PlatformPayment::tenant_id.eq(tenant.id))
        .latest(PlatformPayment::submitted_at)
        .limit(20)
        .get()
        .await?;

    Ok(inertia::render(
        "platform/tenants/Show",
        props! {
            "name" => &user.name,
            "tenant" => &tenant,
            "access" => access,
            "subscriptions" => subscriptions,
            "invoices" => invoices,
            "plans" => plans,
            "canGrantTrial" => !has_open_subscription,
            "trialRunning" => trial_running,
            "owner" => owner,
            "userCount" => user_count,
            "payments" => payments,
        },
    ))
}

/// Blocks every user of the tenant at once, including sessions that are already open. The reason stays in the
/// audit trail; tenants only see a general message.
pub async fn suspend(
    actor: Authenticated<User>,
    mut tenant: Tenant,
    Valid(form): Valid<SuspendTenant>,
) -> laravel::Result<Redirect> {
    laravel::abort_unless(tenant.status == TenantStatus::Active, 409)?;

    db::transaction(async |_| {
        update!(tenant {
            status: TenantStatus::Suspended
        })
        .await?;

        AuditLog::record(
            &actor,
            "tenant.suspended",
            "tenant",
            tenant.id,
            json!({ "name": tenant.name, "reason": form.reason }),
        )
        .await
    })
    .await?;

    Ok(redirect_to_tenant(&tenant, "Tenant ditangguhkan."))
}

pub async fn reactivate(actor: Authenticated<User>, mut tenant: Tenant) -> laravel::Result<Redirect> {
    actor.authorize(AreaPolicy::platform, ()).await?;
    laravel::abort_unless(tenant.status == TenantStatus::Suspended, 409)?;

    db::transaction(async |_| {
        update!(tenant {
            status: TenantStatus::Active
        })
        .await?;

        AuditLog::record(
            &actor,
            "tenant.reactivated",
            "tenant",
            tenant.id,
            json!({ "name": tenant.name }),
        )
        .await
    })
    .await?;

    Ok(redirect_to_tenant(&tenant, "Tenant diaktifkan kembali."))
}

pub(super) fn redirect_to_tenant(tenant: &Tenant, status: &str) -> Redirect {
    Redirect::to(format!("/platform/tenants/{}", tenant.id)).with("status", status)
}
