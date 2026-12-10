export interface Invoice {
    id: number;
    number: string;
    tenant_id: number;
    plan_id: number;
    status: 'unpaid' | 'paid' | 'expired' | 'voided';
    period: 'monthly' | 'yearly';
    plan_name: string;
    amount: string;
    bank_name: string;
    bank_account_number: string;
    bank_account_holder: string;
    payment_notes: string | null;
    issued_at: string;
    due_at: string;
}
