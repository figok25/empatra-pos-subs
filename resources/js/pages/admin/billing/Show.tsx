import { Link, router, useForm } from '@inertiajs/react';
import type { FormEvent } from 'react';
import AdminLayout from '../../../layouts/AdminLayout';
import { formatDate, invoiceStatusLabel, paymentStatusLabel, periodLabel } from '../../../lib/labels';
import { formatRupiah } from '../../../lib/money';
import type { Access } from '../../../types/access';
import type { Invoice } from '../../../types/invoice';
import type { Payment } from '../../../types/payment';

interface Props {
    name: string;
    tenant: string;
    status?: string | null;
    access: Access;
    invoice: Invoice;
    payments: Payment[];
    canPay: boolean;
    canCancel: boolean;
}

export default function Show({ name, tenant, status, access, invoice, payments, canPay, canCancel }: Props) {
    const form = useForm<{ proof: File | null; note: string }>({ proof: null, note: '' });

    function submit(event: FormEvent) {
        event.preventDefault();
        form.post(`/admin/billing/${invoice.id}/payments`, { forceFormData: true });
    }

    function cancel() {
        if (window.confirm(`Batalkan invoice ${invoice.number}?`)) {
            router.delete(`/admin/billing/${invoice.id}`);
        }
    }

    return (
        <AdminLayout tenant={tenant} name={name} access={access}>
            {status && (
                <p role="status" className="mb-4 rounded-md bg-green-50 px-3 py-2 text-sm text-green-800">
                    {status}
                </p>
            )}

            <Link href="/admin/billing" className="text-sm text-zinc-600 underline">
                Semua tagihan
            </Link>
            <h1 className="mt-2 text-lg font-semibold">Invoice {invoice.number}</h1>

            <dl className="mt-4 grid max-w-md grid-cols-2 gap-2 rounded-lg bg-white p-4 text-sm shadow-sm">
                <dt className="text-zinc-500">Paket</dt>
                <dd>
                    {invoice.plan_name}, {periodLabel[invoice.period]}
                </dd>
                <dt className="text-zinc-500">Nominal</dt>
                <dd className="font-semibold">{formatRupiah(invoice.amount)}</dd>
                <dt className="text-zinc-500">Jatuh tempo</dt>
                <dd>{formatDate(invoice.due_at)}</dd>
                <dt className="text-zinc-500">Status</dt>
                <dd>{invoiceStatusLabel[invoice.status]}</dd>
            </dl>

            <section className="mt-6 max-w-md space-y-1 rounded-lg bg-white p-4 text-sm shadow-sm">
                <h2 className="font-semibold">Transfer ke</h2>
                <p>{invoice.bank_name}</p>
                <p className="font-mono">{invoice.bank_account_number}</p>
                <p>a.n. {invoice.bank_account_holder}</p>
                {invoice.payment_notes && <p className="pt-2 text-zinc-600">{invoice.payment_notes}</p>}
            </section>

            {payments.length > 0 && (
                <section className="mt-6 max-w-md space-y-2">
                    <h2 className="text-sm font-semibold">Bukti pembayaran</h2>
                    {payments.map((payment) => (
                        <div key={payment.id} className="rounded-lg bg-white p-3 text-sm shadow-sm">
                            <div className="flex items-center justify-between gap-3">
                                <span className="font-medium">{paymentStatusLabel[payment.status]}</span>
                                <span className="text-zinc-500">{formatDate(payment.submitted_at)}</span>
                            </div>
                            {payment.note && <p className="mt-1 text-zinc-600">{payment.note}</p>}
                            {payment.status === 'rejected' && payment.rejection_reason && (
                                <p className="mt-1 text-red-700">Alasan penolakan: {payment.rejection_reason}</p>
                            )}
                            <a
                                href={`/admin/billing/payments/${payment.id}/proof`}
                                target="_blank"
                                rel="noreferrer"
                                className="mt-1 inline-block text-zinc-700 underline"
                            >
                                {payment.proof_name}
                            </a>
                        </div>
                    ))}
                </section>
            )}

            {canCancel && (
                <button
                    type="button"
                    onClick={cancel}
                    className="mt-6 rounded-md border border-red-300 px-3 py-2 text-sm font-medium text-red-700"
                >
                    Batalkan invoice
                </button>
            )}

            {canPay && (
                <form onSubmit={submit} className="mt-6 w-full max-w-md space-y-4 rounded-lg bg-white p-6 shadow-sm">
                    <h2 className="text-sm font-semibold">Kirim bukti transfer</h2>

                    <div className="space-y-1">
                        <label htmlFor="proof" className="text-sm font-medium">
                            Berkas bukti (JPEG, PNG, atau PDF, maksimal 2 MB)
                        </label>
                        <input
                            id="proof"
                            type="file"
                            accept="image/jpeg,image/png,application/pdf"
                            onChange={(event) => form.setData('proof', event.target.files?.[0] ?? null)}
                            className="w-full text-sm"
                        />
                        {form.errors.proof && <p className="text-sm text-red-600">{form.errors.proof}</p>}
                    </div>

                    <div className="space-y-1">
                        <label htmlFor="note" className="text-sm font-medium">
                            Keterangan (opsional)
                        </label>
                        <textarea
                            id="note"
                            rows={3}
                            value={form.data.note}
                            onChange={(event) => form.setData('note', event.target.value)}
                            placeholder="Contoh: transfer atas nama Budi, tanggal 12/12"
                            className="w-full rounded-md border border-zinc-300 px-3 py-2 text-sm"
                        />
                        {form.errors.note && <p className="text-sm text-red-600">{form.errors.note}</p>}
                    </div>

                    <button
                        type="submit"
                        disabled={form.processing || form.data.proof === null}
                        className="rounded-md bg-zinc-900 px-3 py-2 text-sm font-medium text-white disabled:opacity-50"
                    >
                        Kirim bukti
                    </button>
                </form>
            )}
        </AdminLayout>
    );
}
