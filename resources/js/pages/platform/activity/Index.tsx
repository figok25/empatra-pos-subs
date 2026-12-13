import { Link, router } from '@inertiajs/react';
import { useState } from 'react';
import type { FormEvent } from 'react';
import PlatformLayout from '../../../layouts/PlatformLayout';
import type { AuditEntry } from '../../../types/audit';

interface Props {
    name: string;
    entries: { data: AuditEntry[]; current_page: number; last_page: number; total: number };
    actors: { id: number; name: string }[];
    tenants: { id: number; name: string }[];
    filters: { action: string | null; tenant_id: number | null };
}

/** Our own page links: the paginator's links drop the filters and carry the server's full address. */
function pageUrl(filters: Props['filters'], page: number) {
    const query = new URLSearchParams();

    if (filters.action) {
        query.set('action', filters.action);
    }

    if (filters.tenant_id) {
        query.set('tenant_id', String(filters.tenant_id));
    }

    if (page > 1) {
        query.set('page', String(page));
    }

    const text = query.toString();

    return text === '' ? '/platform/activity' : `/platform/activity?${text}`;
}

const formatDateTime = (value: string) =>
    new Date(value).toLocaleString('id-ID', { dateStyle: 'medium', timeStyle: 'short' });

export default function Index({ name, entries, actors, tenants, filters }: Props) {
    const actorName = (id: number | null) =>
        id === null ? 'Sistem' : (actors.find((actor) => actor.id === id)?.name ?? `User #${id}`);

    const [action, setAction] = useState(filters.action ?? '');
    const [tenantId, setTenantId] = useState(filters.tenant_id ? String(filters.tenant_id) : '');

    function filter(event: FormEvent) {
        event.preventDefault();

        router.get(pageUrl({ action: action.trim() || null, tenant_id: tenantId ? Number(tenantId) : null }, 1));
    }

    return (
        <PlatformLayout name={name}>
            <h1 className="text-lg font-semibold">Riwayat aktivitas platform</h1>
            <p className="mt-1 text-sm text-zinc-600">
                Aksi Super Admin, sistem, dan aksi tenant atas data platform (invoice, bukti transfer). Hanya baca.
            </p>

            <form onSubmit={filter} className="mt-4 flex flex-wrap items-end gap-3 text-sm">
                <div className="space-y-1">
                    <label htmlFor="action" className="font-medium">
                        Aksi diawali
                    </label>
                    <input
                        id="action"
                        value={action}
                        onChange={(event) => setAction(event.target.value)}
                        placeholder="invoice."
                        className="rounded-md border border-zinc-300 px-3 py-2"
                    />
                </div>
                <div className="space-y-1">
                    <label htmlFor="tenant_id" className="font-medium">
                        Tenant
                    </label>
                    <select
                        id="tenant_id"
                        value={tenantId}
                        onChange={(event) => setTenantId(event.target.value)}
                        className="rounded-md border border-zinc-300 px-3 py-2"
                    >
                        <option value="">Semua tenant</option>
                        {tenants.map((tenant) => (
                            <option key={tenant.id} value={tenant.id}>
                                {tenant.name}
                            </option>
                        ))}
                    </select>
                </div>
                <button type="submit" className="rounded-md bg-zinc-900 px-3 py-2 font-medium text-white">
                    Terapkan
                </button>
                <Link href="/platform/activity" className="py-2 text-zinc-600 underline">
                    Atur ulang
                </Link>
            </form>

            {entries.data.length === 0 ? (
                <p className="mt-6 text-sm text-zinc-600">Belum ada aktivitas.</p>
            ) : (
                <div className="mt-4 overflow-x-auto rounded-lg border border-zinc-200 bg-white">
                    <table className="w-full text-left text-sm">
                        <thead className="border-b border-zinc-200 text-zinc-500">
                            <tr>
                                <th className="px-3 py-2 font-medium">Waktu</th>
                                <th className="px-3 py-2 font-medium">Pelaku</th>
                                <th className="px-3 py-2 font-medium">Aksi</th>
                                <th className="px-3 py-2 font-medium">Subjek</th>
                                <th className="px-3 py-2 font-medium">Detail</th>
                            </tr>
                        </thead>
                        <tbody>
                            {entries.data.map((entry) => (
                                <tr key={entry.id} className="border-b border-zinc-100 align-top last:border-0">
                                    <td className="px-3 py-2 whitespace-nowrap">{formatDateTime(entry.created_at)}</td>
                                    <td className="px-3 py-2">{actorName(entry.actor_id)}</td>
                                    <td className="px-3 py-2 whitespace-nowrap">{entry.action}</td>
                                    <td className="px-3 py-2 whitespace-nowrap">
                                        {entry.subject_type} #{entry.subject_id}
                                    </td>
                                    <td className="px-3 py-2 font-mono text-xs break-all text-zinc-600">
                                        {JSON.stringify(entry.details)}
                                    </td>
                                </tr>
                            ))}
                        </tbody>
                    </table>
                </div>
            )}

            <div className="mt-4 flex items-center justify-between text-sm">
                <span className="text-zinc-600">
                    {entries.total} entri, halaman {entries.current_page} dari {Math.max(entries.last_page, 1)}
                </span>
                <span className="flex gap-3">
                    {entries.current_page > 1 && (
                        <Link href={pageUrl(filters, entries.current_page - 1)} className="underline">
                            Sebelumnya
                        </Link>
                    )}
                    {entries.current_page < entries.last_page && (
                        <Link href={pageUrl(filters, entries.current_page + 1)} className="underline">
                            Berikutnya
                        </Link>
                    )}
                </span>
            </div>
        </PlatformLayout>
    );
}
