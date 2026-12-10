export interface Subscription {
    id: number;
    tenant_id: number;
    plan_id: number;
    status: 'trialing' | 'active' | 'expired' | 'canceled';
    plan_name: string;
    price: string;
    starts_at: string;
    ends_at: string;
}
