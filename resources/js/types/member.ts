export interface Member {
    id: number;
    code: string;
    name: string;
    phone: string;
    email: string | null;
    address: string | null;
    joined_on: string;
    notes: string | null;
    is_active: boolean;
}
