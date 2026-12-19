export interface StockAdjustment {
    id: number;
    number: string;
    warehouse_id: number;
    reason: string;
    note: string | null;
    created_by_id: number | null;
    created_at: string;
}

export interface ProductMatch {
    id: number;
    sku: string;
    name: string;
    unit: string | null;
}

export interface AdjustmentItem {
    id: number;
    sku: string | null;
    name: string | null;
    unit: string | null;
    quantity_change: string;
}
