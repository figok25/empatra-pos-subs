export type Access =
    | { state: 'active'; plan_name: string; ends_at: string; trialing: boolean }
    | { state: 'grace'; plan_name: string; until: string }
    | { state: 'lapsed'; plan_name: string | null }
    | { state: 'suspended' };
