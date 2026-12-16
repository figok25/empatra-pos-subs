export interface Warehouse {
    id: number;
    code: string;
    name: string;
    address: string | null;
    is_active: boolean;
}

/** A warehouse as offered in a choice list. */
export interface WarehouseOption {
    id: number;
    code: string;
    name: string;
}
