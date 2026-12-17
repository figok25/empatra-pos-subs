export interface Product {
    id: number;
    sku: string;
    barcode: string | null;
    name: string;
    description: string | null;
    category_id: number | null;
    unit_id: number;
    buy_price: string;
    sell_price: string;
    min_stock: string;
    is_active: boolean;
}

export interface CategoryOption {
    id: number;
    name: string;
}

export interface UnitOption {
    id: number;
    name: string;
    abbreviation: string;
}

/** One line of a product's price trail; the old prices of the first line are empty. */
export interface PriceChange {
    id: number;
    old_buy_price: string | null;
    new_buy_price: string;
    old_sell_price: string | null;
    new_sell_price: string;
    changed_by: string | null;
    created_at: string;
}
