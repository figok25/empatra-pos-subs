export interface Outlet {
    id: number;
    code: string;
    name: string;
    address: string | null;
    phone: string | null;
    manager_name: string | null;
    default_warehouse_id: number | null;
    receipt_footer: string | null;
    is_active: boolean;
}
