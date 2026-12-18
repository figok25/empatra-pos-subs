export interface Cashier {
    id: number;
    name: string;
    email: string;
    deactivated_at: string | null;
}

export interface OutletChoice {
    id: number;
    code: string;
    name: string;
}

export interface AssignedOutlet extends OutletChoice {
    is_active: boolean;
}
