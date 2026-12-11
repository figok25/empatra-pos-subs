import { Link } from '@inertiajs/react';
import PlatformLayout from '../../../layouts/PlatformLayout';
import { formatDate, paymentStatusLabel } from '../../../lib/labels';
import { formatRupiah } from '../../../lib/money';
import type { Invoice } from '../../../types/invoice';
import type { Payment } from '../../../types/payment';

interface Props {
    name: string;
    status?: string | null;
    payments: (Payment & { tenant_id: number })[];
    invoices: Invoice[];
    tenants: { id: number; name: string }[];
}

export default function Index({ name, status, payments, invoices, tenants }: Props) {
    const waitingFirst = [...payments].sort(
        (a, b) => Number(b.status === 'submitted') - Number(a.status === 'submitted'),
    );

    return (
        <PlatformLayout name={name}>
            {status && (
                <p role="status" className="mb-4 rounded-md bg-green-50 px-3 py-2 text-sm text-green-800">
                    {status}
                </p>
            )}

            <h1 className="text-lg font-semibold">Pembayaran</h1>

            {payments.length === 0 ? (
                <p className="mt-4 text-sm text-zinc-600">Belum ada bukti pembayaran.</p>
            ) : (
                <div className="mt-4 overflow-x-auto rounded-lg border border-zinc-200 bg-white">
                    <table className="w-full text-left text-sm">
                        <thead className="border-b border-zinc-200 text-zinc-500">
                            <tr>
                                <th className="px-3 py-2 font-medium">Dikirim</th>
                                <th className="px-3 py-2 font-medium">Tenant</th>
                                <th className="px-3 py-2 font-medium">Invoice</th>
                                <th className="px-3 py-2 font-medium">Nominal</th>
                                <th className="px-3 py-2 font-medium">Status</th>
                                <th className="px-3 py-2" />
                            </tr>
                        </thead>
                        <tbody>
                            {waitingFirst.map((payment) => {
                                const invoice = invoices.find((item) => item.id === payment.invoice_id);

                                return (
                                    <tr key={payment.id} className="border-b border-zinc-100 last:border-0">
                                        <td className="px-3 py-2">{formatDate(payment.submitted_at)}</td>
                                        <td className="px-3 py-2">
                                            {tenants.find((tenant) => tenant.id === payment.tenant_id)?.name}
                                        </td>
                                        <td className="px-3 py-2 whitespace-nowrap">{invoice?.number}</td>
                                        <td className="px-3 py-2 whitespace-nowrap">
                                            {invoice && formatRupiah(invoice.amount)}
                                        </td>
                                        <td className="px-3 py-2">{paymentStatusLabel[payment.status]}</td>
                                        <td className="px-3 py-2 text-right">
                                            <Link
                                                href={`/platform/payments/${payment.id}`}
                                                className="text-zinc-700 underline"
                                            >
                                                {payment.status === 'submitted' ? 'Periksa' : 'Lihat'}
                                            </Link>
                                        </td>
                                    </tr>
                                );
                            })}
                        </tbody>
                    </table>
                </div>
            )}
        </PlatformLayout>
    );
}
