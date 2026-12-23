import type { MemberHit, ProductHit, SaleDone } from '../types/cashier';

/** Why a request did not give an answer: the connection, the server, a refusal, or a login that ended. */
export class ApiError extends Error {
    constructor(
        message: string,
        readonly kind: 'network' | 'server' | 'refused' | 'session',
    ) {
        super(message);
    }
}

const xsrf = () => {
    const found = document.cookie.split('; ').find((part) => part.startsWith('XSRF-TOKEN='));

    return found ? decodeURIComponent(found.slice('XSRF-TOKEN='.length)) : null;
};

/** The first message a refused request gives: its own message, or the first validation message. */
function messageOf(body: unknown, fallback: string): string {
    if (body && typeof body === 'object') {
        const { message, errors } = body as { message?: unknown; errors?: unknown };

        if (errors && typeof errors === 'object') {
            const first = Object.values(errors as Record<string, unknown>)[0];
            const text = Array.isArray(first) ? first[0] : first;

            if (typeof text === 'string' && text !== '') {
                return text;
            }
        }
        if (typeof message === 'string' && message !== '') {
            return message;
        }
    }

    return fallback;
}

async function request<T>(url: string, init: RequestInit = {}, signal?: AbortSignal): Promise<T> {
    const headers: Record<string, string> = { Accept: 'application/json', 'X-Requested-With': 'XMLHttpRequest' };
    const token = xsrf();

    if (init.method && init.method !== 'GET' && token) {
        headers['X-XSRF-TOKEN'] = token;
    }
    if (init.body) {
        headers['Content-Type'] = 'application/json';
    }

    let response: Response;
    try {
        response = await fetch(url, { ...init, headers, credentials: 'same-origin', signal });
    } catch (error) {
        if (error instanceof DOMException && error.name === 'AbortError') {
            throw error;
        }
        throw new ApiError('Koneksi terputus. Periksa jaringan Anda.', 'network');
    }

    // A login that ended is answered with a redirect to the login page, which is HTML and not JSON.
    if (response.redirected || !(response.headers.get('content-type') ?? '').includes('json')) {
        throw new ApiError('Sesi Anda berakhir. Muat ulang halaman dan masuk lagi.', 'session');
    }
    const body: unknown = await response.json().catch(() => null);

    if (!response.ok) {
        if (response.status >= 500) {
            throw new ApiError('Server sedang bermasalah. Coba lagi sebentar lagi.', 'server');
        }

        throw new ApiError(messageOf(body, 'Permintaan ditolak.'), 'refused');
    }

    return body as T;
}

export const searchProducts = (outletId: number, text: string, signal?: AbortSignal) =>
    request<{ products: ProductHit[]; exact: number | null }>(
        `/kasir/products?outlet_id=${outletId}&q=${encodeURIComponent(text)}`,
        {},
        signal,
    );

export const searchMembers = (text: string, signal?: AbortSignal) =>
    request<{ members: MemberHit[] }>(`/kasir/members?q=${encodeURIComponent(text)}`, {}, signal);

export interface SaleRequest {
    outlet_id: number;
    member_id: number | null;
    idempotency_key: string;
    payment_method: string;
    tendered: string | null;
    items: { product_id: number; quantity: string }[];
}

export const postSale = (sale: SaleRequest) =>
    request<SaleDone>('/kasir/sales', { method: 'POST', body: JSON.stringify(sale) });
