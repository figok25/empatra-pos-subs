import { Link, router } from '@inertiajs/react';
import { useState } from 'react';
import type { FormEvent } from 'react';
import { listUrl } from '../lib/listUrl';
import type { ListFilters } from '../types/list';

interface Props {
    path: string;
    filters: ListFilters;
    placeholder: string;
}

/** The search box and the active/inactive filter that every master list shares. */
export default function ListSearch({ path, filters, placeholder }: Props) {
    const [q, setQ] = useState(filters.q ?? '');
    const [status, setStatus] = useState(filters.status ?? '');

    function search(event: FormEvent) {
        event.preventDefault();

        router.get(listUrl(path, { q: q.trim(), status }));
    }

    return (
        <form onSubmit={search} className="mt-4 flex flex-wrap items-end gap-3 text-sm">
            <div className="space-y-1">
                <label htmlFor="q" className="font-medium">
                    Cari
                </label>
                <input
                    id="q"
                    value={q}
                    onChange={(event) => setQ(event.target.value)}
                    placeholder={placeholder}
                    className="rounded-md border border-zinc-300 px-3 py-2"
                />
            </div>
            <div className="space-y-1">
                <label htmlFor="status" className="font-medium">
                    Status
                </label>
                <select
                    id="status"
                    value={status}
                    onChange={(event) => setStatus(event.target.value)}
                    className="rounded-md border border-zinc-300 px-3 py-2"
                >
                    <option value="">Semua</option>
                    <option value="aktif">Aktif</option>
                    <option value="nonaktif">Tidak aktif</option>
                </select>
            </div>
            <button type="submit" className="rounded-md bg-zinc-900 px-3 py-2 font-medium text-white">
                Cari
            </button>
            <Link href={path} className="py-2 text-zinc-600 underline">
                Atur ulang
            </Link>
        </form>
    );
}
