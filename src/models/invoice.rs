use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::numeric::Decimal;
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::{Plan, Tenant};

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum InvoiceStatus {
    Unpaid,
    Paid,
    Expired,
    Voided,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum BillingPeriod {
    Monthly,
    Yearly,
}

impl BillingPeriod {
    pub fn months(self) -> i32 {
        match self {
            Self::Monthly => 1,
            Self::Yearly => 12,
        }
    }
}

/// A subscription invoice issued by the Super Admin (blueprint 5.5). It keeps the plan name, amount, and bank
/// account as they were when it was issued.
#[model]
pub struct Invoice {
    pub id: u64,
    pub number: String,
    pub tenant_id: u64,
    pub plan_id: u64,
    pub status: InvoiceStatus,
    pub period: BillingPeriod,
    pub plan_name: String,
    pub amount: Decimal,
    pub bank_name: String,
    pub bank_account_number: String,
    pub bank_account_holder: String,
    pub payment_notes: Option<String>,
    pub issued_at: Timestamp,
    pub due_at: Timestamp,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub tenant: BelongsTo<Tenant>,
    #[belongs_to]
    pub plan: BelongsTo<Plan>,
}

#[factory(Invoice)]
pub struct InvoiceFactory;

impl InvoiceFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Invoice> {
        create!(Invoice {
            number: fake.unique().slug(),
            tenant: Tenant::factory(),
            plan: Plan::factory(),
            status: InvoiceStatus::Unpaid,
            period: BillingPeriod::Monthly,
            plan_name: "Starter",
            amount: Decimal::from(99000),
            bank_name: "Bank Contoh",
            bank_account_number: "1234567890",
            bank_account_holder: "CV Empatra DigiTech",
            issued_at: laravel::now(),
            due_at: laravel::now().plus(7.days()),
        })
    }

    pub fn paid(self) -> Self {
        self.state(|invoice, _| invoice.status(InvoiceStatus::Paid))
    }
}
