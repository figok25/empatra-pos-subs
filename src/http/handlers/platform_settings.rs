//! The platform's own settings, currently the bank account tenants transfer subscription payments to.

use laravel::auth::Authenticated;
use laravel::db;
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::validation::ValidatesRequest;
use serde_json::json;

use crate::models::{AreaPolicy, AuditLog, PlatformSetting, User};

#[laravel::input(fills = PlatformSetting)]
pub struct SaveSettings {
    #[validate(required.message(":Attribute wajib diisi."), max_length(100).message(":Attribute maksimal :max karakter."), label = "nama bank")]
    bank_name: String,
    #[validate(required.message(":Attribute wajib diisi."), max_length(40).message(":Attribute maksimal :max karakter."), label = "nomor rekening")]
    bank_account_number: String,
    #[validate(required.message(":Attribute wajib diisi."), max_length(150).message(":Attribute maksimal :max karakter."), label = "nama pemilik rekening")]
    bank_account_holder: String,
    #[validate(max_length(1000).message(":Attribute maksimal :max karakter."), label = "catatan pembayaran")]
    payment_notes: Option<String>,
}

impl ValidatesRequest for SaveSettings {
    async fn authorize(request: &Request) -> laravel::Result<bool> {
        request.can(AreaPolicy::platform, ()).await
    }
}

pub async fn edit(user: Authenticated<User>) -> laravel::Result<Page> {
    user.authorize(AreaPolicy::platform, ()).await?;

    let settings = PlatformSetting::current().await?;

    Ok(inertia::render(
        "platform/settings/Edit",
        props! { "name" => &user.name, "settings" => settings },
    ))
}

pub async fn update(actor: Authenticated<User>, Valid(form): Valid<SaveSettings>) -> laravel::Result<Redirect> {
    db::transaction(async |_| {
        let (setting, changed) = match PlatformSetting::current().await? {
            Some(mut setting) => {
                let before = fields(&setting);

                update!(setting { ..form }).await?;

                let changed = changed_fields(&before, &fields(&setting));
                (setting, changed)
            }
            None => {
                let setting = create!(PlatformSetting { ..form }).await?;
                let changed = changed_fields(&Default::default(), &fields(&setting));
                (setting, changed)
            }
        };

        if changed.is_empty() {
            return Ok(());
        }

        AuditLog::record(
            &actor,
            "platform_settings.updated",
            "platform_settings",
            setting.id,
            json!({ "changed": changed }),
        )
        .await
    })
    .await?;

    Ok(Redirect::to("/platform/settings").with("status", "Pengaturan berhasil disimpan."))
}

type Fields = [(&'static str, String); 4];

fn fields(setting: &PlatformSetting) -> Fields {
    [
        ("bank_name", setting.bank_name.clone()),
        ("bank_account_number", setting.bank_account_number.clone()),
        ("bank_account_holder", setting.bank_account_holder.clone()),
        ("payment_notes", setting.payment_notes.clone().unwrap_or_default()),
    ]
}

/// Names the fields that differ. The values stay out of the audit trail, which keeps it free of account numbers.
fn changed_fields(before: &Fields, after: &Fields) -> Vec<&'static str> {
    before
        .iter()
        .zip(after)
        .filter(|(old, new)| old.1 != new.1)
        .map(|(_, new)| new.0)
        .collect()
}
