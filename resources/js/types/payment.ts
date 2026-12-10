export interface Payment {
    id: number;
    invoice_id: number;
    status: 'submitted' | 'verified' | 'rejected';
    note: string | null;
    proof_name: string;
    submitted_at: string;
}
