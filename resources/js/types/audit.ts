export interface AuditEntry {
    id: number;
    actor_id: number | null;
    action: string;
    subject_type: string;
    subject_id: number;
    details: Record<string, unknown>;
    created_at: string;
}
