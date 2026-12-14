import { Link, router, useForm } from '@inertiajs/react';
import type { FormEvent } from 'react';
import PlatformLayout from '../../../layouts/PlatformLayout';
import { formatDate, invoiceStatusLabel, paymentStatusLabel, periodLabel } from '../../../lib/labels';
import { formatRupiah } from '../../../lib/money';
import type { Invoice } from '../../../types/invoice';
import type { Payment } from '../../../types/payment';

interface Props {
    name: string;
    payment: Payment;
    invoice: Invoice;
    tenant: string;
    canApprove: boolean;
}

export default function Show({ name, payment, invoice, tenant, canApprove }: Props) {
    const form = useForm({
        reason: canApprove ? '' : `Invoice sudah ${invoiceStatusLabel[invoice.status].toLowerCase()}.`,
    });
    const waiting = payment.status === 'submitted';

    function approve() {
        if (window.confirm(`Setujui pembayaran ${invoice.number} dan perpanjang langganan ${tenant}?`)) {
            router.post(`/platform/payments/${payment.id}/approve`);
        }
    }

    function reject(event: FormEvent) {
        event.preventDefault();
        form.post(`/platform/payments/${payment.id}/reject`);
    }

    return (
        <PlatformLayout name={name}>
            <Link href="/platform/payments" className="text-sm text-zinc-600 underline">
                Semua pembayaran
            </Link>
            <h1 className="mt-2 text-lg font-semibold">Pembayaran {invoice.number}</h1>

            <dl className="mt-4 grid max-w-md grid-cols-2 gap-2 rounded-lg bg-white p-4 text-sm shadow-sm">
                <dt className="text-zinc-500">Tenant</dt>
                <dd>{tenant}</dd>
                <dt className="text-zinc-500">Paket</dt>
                <dd>
                    {invoice.plan_name}, {periodLabel[invoice.period]}
                </dd>
                <dt className="text-zinc-500">Nominal</dt>
                <dd className="font-semibold">{formatRupiah(invoice.amount)}</dd>
                <dt className="text-zinc-500">Status invoice</dt>
                <dd>{invoiceStatusLabel[invoice.status]}</dd>
                <dt className="text-zinc-500">Dikirim</dt>
                <dd>{formatDate(payment.submitted_at)}</dd>
                <dt className="text-zinc-500">Status bukti</dt>
                <dd>{paymentStatusLabel[payment.status]}</dd>
                {payment.note && (
                    <>
                        <dt className="text-zinc-500">Keterangan tenant</dt>
                        <dd>{payment.note}</dd>
                    </>
                )}
                {payment.rejection_reason && (
                    <>
                        <dt className="text-zinc-500">Alasan penolakan</dt>
                        <dd>{payment.rejection_reason}</dd>
                    </>
                )}
            </dl>

            <p className="mt-4 text-sm">
                <a
                    href={`/platform/payments/${payment.id}/proof`}
                    target="_blank"
                    rel="noreferrer"
                    className="text-zinc-700 underline"
                >
                    Buka bukti: {payment.proof_name}
                </a>
            </p>

            {waiting && !canApprove && (
                <p role="status" className="mt-6 max-w-md rounded-md bg-amber-50 px-3 py-2 text-sm text-amber-800">
                    Invoice ini sudah {invoiceStatusLabel[invoice.status].toLowerCase()}, jadi bukti ini tidak bisa
                    disetujui. Tolak bukti ini dengan alasan di bawah. Bila tenant sudah benar-benar transfer, hubungi
                    tenant dan terbitkan invoice baru.
                </p>
            )}

            {waiting && (
                <div className="mt-6 max-w-md space-y-4">
                    {canApprove && (
                        <button
                            type="button"
                            onClick={approve}
                            className="rounded-md bg-zinc-900 px-3 py-2 text-sm font-medium text-white"
                        >
                            Setujui pembayaran
                        </button>
                    )}

                    <form onSubmit={reject} className="space-y-2 rounded-lg bg-white p-4 shadow-sm">
                        <label htmlFor="reason" className="text-sm font-medium">
                            Alasan penolakan
                        </label>
                        <textarea
                            id="reason"
                            rows={3}
                            value={form.data.reason}
                            onChange={(event) => form.setData('reason', event.target.value)}
                            className="w-full rounded-md border border-zinc-300 px-3 py-2 text-sm"
                        />
                        {form.errors.reason && <p className="text-sm text-red-600">{form.errors.reason}</p>}
                        <button
                            type="submit"
                            disabled={form.processing || form.data.reason.trim() === ''}
                            className="rounded-md border border-zinc-300 px-3 py-2 text-sm font-medium disabled:opacity-50"
                        >
                            Tolak
                        </button>
                    </form>
                </div>
            )}
        </PlatformLayout>
    );
}
