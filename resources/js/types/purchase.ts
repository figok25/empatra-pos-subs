export interface Purchase {
    id: number;
    number: string | null;
    supplier_id: number;
    warehouse_id: number;
    /** A calendar date, such as "2026-12-21". */
    purchased_on: string;
    due_on: string | null;
    note: string | null;
    /** Rupiah as text, such as "150000.00". */
    total: string;
    status: string;
    created_by_id: number | null;
    received_by_id: number | null;
    received_at: string | null;
}

/** A line as the pages show it: the product's details beside the quantity and price. */
export interface PurchaseLineView {
    product_id: number;
    sku: string | null;
    name: string | null;
    unit: string | null;
    quantity: string;
    unit_price: string;
    line_total: string;
}

export interface PurchaseProductMatch {
    id: number;
    sku: string;
    name: string;
    unit: string | null;
    buy_price: string;
}

/** What has been paid toward a received purchase, what is left, and whether it is overdue. */
export interface PaymentSummary {
    paid: string;
    remaining: string;
    status: 'unpaid' | 'partially_paid' | 'paid';
    overdue: boolean;
}

export interface PurchasePaymentView {
    id: number;
    amount: string;
    /** A calendar date, such as "2026-12-21". */
    paid_on: string;
    payment_method: string;
    note: string | null;
    status: string;
    cancel_reason: string | null;
}
