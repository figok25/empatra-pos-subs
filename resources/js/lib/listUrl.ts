/**
 * Our own page links. The paginator's links drop the filters and carry the server's full address, so every list
 * builds its addresses here from the filters it already knows.
 */
export function listUrl(path: string, filters: Record<string, string | null | undefined>, page = 1) {
    const query = new URLSearchParams();

    for (const [key, value] of Object.entries(filters)) {
        if (value) {
            query.set(key, value);
        }
    }

    if (page > 1) {
        query.set('page', String(page));
    }

    const text = query.toString();

    return text === '' ? path : `${path}?${text}`;
}
