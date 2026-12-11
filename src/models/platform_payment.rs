use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::{Invoice, Tenant};

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum PaymentStatus {
    Submitted,
    Verified,
    Rejected,
}

/// A tenant's proof of transfer for one invoice. The proof file is private: it is only ever served by a handler
/// that checks who is asking.
#[model]
pub struct PlatformPayment {
    pub id: u64,
    pub invoice_id: u64,
    pub tenant_id: u64,
    pub submitted_by: Option<u64>,
    pub status: PaymentStatus,
    pub note: Option<String>,
    pub proof_path: String,
    pub proof_name: String,
    pub proof_mime: String,
    pub proof_size: i32,
    pub submitted_at: Timestamp,
    pub reviewed_by: Option<u64>,
    pub reviewed_at: Option<Timestamp>,
    pub rejection_reason: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub invoice: BelongsTo<Invoice>,
    #[belongs_to]
    pub tenant: BelongsTo<Tenant>,
}

#[factory(PlatformPayment)]
pub struct PlatformPaymentFactory;

impl PlatformPaymentFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<PlatformPayment> {
        create!(PlatformPayment {
            invoice: Invoice::factory(),
            tenant: Tenant::factory(),
            status: PaymentStatus::Submitted,
            proof_path: format!("billing-proofs/0/{}.png", fake.unique().slug()),
            proof_name: "bukti.png",
            proof_mime: "image/png",
            proof_size: 1024,
            submitted_at: laravel::now(),
        })
    }

    pub fn verified(self) -> Self {
        self.state(|payment, _| payment.status(PaymentStatus::Verified))
    }

    pub fn rejected(self) -> Self {
        self.state(|payment, _| payment.status(PaymentStatus::Rejected))
    }
}
