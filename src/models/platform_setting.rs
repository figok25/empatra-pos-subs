use laravel::model::{Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

/// The platform's single settings row. The migration's unique index allows only one.
#[model]
pub struct PlatformSetting {
    pub id: u64,
    pub bank_name: String,
    pub bank_account_number: String,
    pub bank_account_holder: String,
    pub payment_notes: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl PlatformSetting {
    pub async fn current() -> laravel::Result<Option<Self>> {
        Self::query().first().await
    }
}

#[factory(PlatformSetting)]
pub struct PlatformSettingFactory;

impl PlatformSettingFactory {
    fn definition(_fake: &mut Faker) -> impl IntoCreate<PlatformSetting> {
        create!(PlatformSetting {
            bank_name: "Bank Contoh",
            bank_account_number: "1234567890",
            bank_account_holder: "CV Empatra DigiTech",
        })
    }
}
