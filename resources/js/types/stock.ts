export interface StockBalance {
    id: number;
    warehouse_id: number;
    product_id: number;
    quantity: string;
}

export interface StockProduct {
    id: number;
    sku: string;
    name: string;
    unit_id: number;
    min_stock: string;
}

export interface StockUnit {
    id: number;
    abbreviation: string;
}

export interface StockFilters {
    q: string | null;
    warehouse: number | null;
}
