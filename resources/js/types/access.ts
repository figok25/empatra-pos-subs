export type Access =
    | { state: 'active'; ends_at: string; trialing: boolean }
    | { state: 'grace'; until: string }
    | { state: 'lapsed' }
    | { state: 'suspended' };
