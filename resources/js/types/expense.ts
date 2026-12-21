export interface ExpenseCategory {
    id: number;
    name: string;
    code: string | null;
    is_active: boolean;
}

export interface Expense {
    id: number;
    number: string;
    outlet_id: number | null;
    category_id: number;
    description: string;
    /** Rupiah as text, such as "150000.00". */
    amount: string;
    /** A calendar date, such as "2026-12-21". */
    spent_on: string;
    payment_method: string;
    status: string;
    created_by_id: number | null;
}

export interface NameOption {
    id: number;
    name: string;
}
