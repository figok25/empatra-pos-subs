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

/** A product found by the cashier's search, with the stock in the outlet's warehouse as the server counted it. */
export interface ProductHit {
    id: number;
    sku: string;
    barcode: string | null;
    name: string;
    unit: string | null;
    /** Rupiah as text, such as "10000.00". */
    price: string;
    /** The balance as text, such as "7.000". Information for the cashier; the server decides at the sale. */
    stock: string;
}

export interface MemberHit {
    id: number;
    code: string;
    name: string;
    phone: string;
}

export interface CartLine {
    product: ProductHit;
    /** What the cashier typed; it is checked before it is used. */
    quantity: string;
}

/** What the server answers when a sale is complete. */
export interface SaleDone {
    id: number;
    number: string;
    total: string;
    payment_method: string;
    tendered: string | null;
    change: string | null;
    /** True when this key had already made the sale (a resend), and nothing was taken from stock again. */
    replayed: boolean;
}
