import { Link } from '@inertiajs/react';
import AdminLayout from '../../../layouts/AdminLayout';
import { formatDate, invoiceStatusLabel, paymentStatusLabel, periodLabel } from '../../../lib/labels';
import { formatRupiah } from '../../../lib/money';
import type { Access } from '../../../types/access';
import type { Invoice } from '../../../types/invoice';
import type { Payment } from '../../../types/payment';

interface Props {
    name: string;
    tenant: string;
    access: Access;
    invoices: Invoice[];
    payments: Payment[];
}

export default function Index({ name, tenant, access, invoices, payments }: Props) {
    const latestPayment = (invoice: Invoice) => payments.find((payment) => payment.invoice_id === invoice.id);

    return (
        <AdminLayout tenant={tenant} name={name} access={access}>
            <h1 className="text-lg font-semibold">Tagihan</h1>

            {invoices.length === 0 ? (
                <p className="mt-4 text-sm text-zinc-600">Belum ada tagihan.</p>
            ) : (
                <div className="mt-4 overflow-x-auto rounded-lg border border-zinc-200 bg-white">
                    <table className="w-full text-left text-sm">
                        <thead className="border-b border-zinc-200 text-zinc-500">
                            <tr>
                                <th className="px-3 py-2 font-medium">Nomor</th>
                                <th className="px-3 py-2 font-medium">Paket</th>
                                <th className="px-3 py-2 font-medium">Nominal</th>
                                <th className="px-3 py-2 font-medium">Jatuh tempo</th>
                                <th className="px-3 py-2 font-medium">Status</th>
                                <th className="px-3 py-2 font-medium">Pembayaran</th>
                                <th className="px-3 py-2" />
                            </tr>
                        </thead>
                        <tbody>
                            {invoices.map((invoice) => {
                                const payment = latestPayment(invoice);

                                return (
                                    <tr key={invoice.id} className="border-b border-zinc-100 last:border-0">
                                        <td className="px-3 py-2 whitespace-nowrap">{invoice.number}</td>
                                        <td className="px-3 py-2">
                                            {invoice.plan_name}, {periodLabel[invoice.period]}
                                        </td>
                                        <td className="px-3 py-2 whitespace-nowrap">{formatRupiah(invoice.amount)}</td>
                                        <td className="px-3 py-2">{formatDate(invoice.due_at)}</td>
                                        <td className="px-3 py-2">{invoiceStatusLabel[invoice.status]}</td>
                                        <td className="px-3 py-2">
                                            {payment ? paymentStatusLabel[payment.status] : '-'}
                                        </td>
                                        <td className="px-3 py-2 text-right">
                                            <Link
                                                href={`/admin/billing/${invoice.id}`}
                                                className="text-zinc-700 underline"
                                            >
                                                Lihat
                                            </Link>
                                        </td>
                                    </tr>
                                );
                            })}
                        </tbody>
                    </table>
                </div>
            )}
        </AdminLayout>
    );
}
