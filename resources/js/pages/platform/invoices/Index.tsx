import { Link, router } from '@inertiajs/react';
import { formatRupiah } from '../../../lib/money';
import PlatformLayout from '../../../layouts/PlatformLayout';
import type { Invoice } from '../../../types/invoice';

interface Props {
    name: string;
    status?: string | null;
    invoices: Invoice[];
    tenants: { id: number; name: string }[];
}

const statusLabel = { unpaid: 'Belum dibayar', paid: 'Lunas', expired: 'Kedaluwarsa', voided: 'Dibatalkan' };
const periodLabel = { monthly: 'Bulanan', yearly: 'Tahunan' };
const date = (value: string) => new Date(value).toLocaleDateString('id-ID');

export default function Index({ name, status, invoices, tenants }: Props) {
    function voidInvoice(invoice: Invoice) {
        if (window.confirm(`Batalkan invoice ${invoice.number}?`)) {
            router.post(`/platform/invoices/${invoice.id}/void`);
        }
    }

    return (
        <PlatformLayout name={name}>
            {status && (
                <p role="status" className="mb-4 rounded-md bg-green-50 px-3 py-2 text-sm text-green-800">
                    {status}
                </p>
            )}

            <div className="flex items-center justify-between gap-4">
                <h1 className="text-lg font-semibold">Invoice</h1>
                <Link
                    href="/platform/invoices/create"
                    className="rounded-md bg-zinc-900 px-3 py-2 text-sm font-medium text-white"
                >
                    Buat invoice
                </Link>
            </div>

            {invoices.length === 0 ? (
                <p className="mt-4 text-sm text-zinc-600">Belum ada invoice.</p>
            ) : (
                <div className="mt-4 overflow-x-auto rounded-lg border border-zinc-200 bg-white">
                    <table className="w-full text-left text-sm">
                        <thead className="border-b border-zinc-200 text-zinc-500">
                            <tr>
                                <th className="px-3 py-2 font-medium">Nomor</th>
                                <th className="px-3 py-2 font-medium">Tenant</th>
                                <th className="px-3 py-2 font-medium">Paket</th>
                                <th className="px-3 py-2 font-medium">Nominal</th>
                                <th className="px-3 py-2 font-medium">Jatuh tempo</th>
                                <th className="px-3 py-2 font-medium">Status</th>
                                <th className="px-3 py-2" />
                            </tr>
                        </thead>
                        <tbody>
                            {invoices.map((invoice) => (
                                <tr key={invoice.id} className="border-b border-zinc-100 last:border-0">
                                    <td className="px-3 py-2 whitespace-nowrap">{invoice.number}</td>
                                    <td className="px-3 py-2">
                                        {tenants.find((tenant) => tenant.id === invoice.tenant_id)?.name}
                                    </td>
                                    <td className="px-3 py-2">
                                        {invoice.plan_name}, {periodLabel[invoice.period]}
                                    </td>
                                    <td className="px-3 py-2 whitespace-nowrap">{formatRupiah(invoice.amount)}</td>
                                    <td className="px-3 py-2">{date(invoice.due_at)}</td>
                                    <td className="px-3 py-2">{statusLabel[invoice.status]}</td>
                                    <td className="px-3 py-2 text-right">
                                        {invoice.status === 'unpaid' && (
                                            <button
                                                type="button"
                                                onClick={() => voidInvoice(invoice)}
                                                className="text-zinc-700 underline"
                                            >
                                                Batalkan
                                            </button>
                                        )}
                                    </td>
                                </tr>
                            ))}
                        </tbody>
                    </table>
                </div>
            )}
        </PlatformLayout>
    );
}
