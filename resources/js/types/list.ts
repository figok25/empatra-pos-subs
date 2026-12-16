/** A page of a paginated list, as the server's paginator serializes it. */
export interface PageOf<T> {
    data: T[];
    current_page: number;
    last_page: number;
    total: number;
}

export interface ListFilters {
    q: string | null;
    status: string | null;
}
