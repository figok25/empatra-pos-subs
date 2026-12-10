export interface Invoice {
    id: number;
    number: string;
    tenant_id: number;
    plan_id: number;
    status: 'unpaid' | 'paid' | 'expired' | 'voided';
    period: 'monthly' | 'yearly';
    plan_name: string;
    amount: string;
    issued_at: string;
    due_at: string;
}
