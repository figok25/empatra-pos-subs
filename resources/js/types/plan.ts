export interface Plan {
    id: number;
    name: string;
    slug: string;
    price: string;
    max_outlets: number | null;
    max_users: number | null;
    max_products: number | null;
    has_members: boolean;
    has_export: boolean;
    has_accounting_reports: boolean;
    is_active: boolean;
    created_at: string;
    updated_at: string;
}
