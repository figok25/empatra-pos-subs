export interface ReceiptOutlet {
    name: string;
    address: string | null;
    phone: string | null;
    receipt_footer: string | null;
}

export interface ReceiptLine {
    name: string;
    unit: string;
    quantity: string;
    unit_price: string;
    line_total: string;
}

export interface ReceiptSale {
    number: string;
    status: string;
    total: string;
    created_at: string;
}

export interface ReceiptPayment {
    method: string;
    amount: string;
    tendered: string | null;
    change: string | null;
}
