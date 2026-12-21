import { useForm } from '@inertiajs/react';
import type { FormEvent } from 'react';
import { paymentMethodLabel } from '../lib/labels';
import { formatRupiah } from '../lib/money';

interface Props {
    purchaseId: number;
    /** What is still owed, as text such as "150000.00". */
    remaining: string;
    /** The purchase date; a payment cannot be dated before it. */
    purchasedOn: string;
}

const inputClass = 'w-full rounded-md border border-zinc-300 px-3 py-2 text-sm';
const todayInJakarta = () => new Date().toLocaleDateString('en-CA', { timeZone: 'Asia/Jakarta' });

export default function PurchasePaymentForm({ purchaseId, remaining, purchasedOn }: Props) {
    const form = useForm({
        amount: '',
        paid_on: todayInJakarta(),
        payment_method: 'cash',
        note: '',
    });

    function submit(event: FormEvent) {
        event.preventDefault();

        form.transform((data) => ({
            ...data,
            amount: data.amount.trim() === '' ? null : Number(data.amount.trim().replace(',', '.')),
            note: data.note.trim() === '' ? null : data.note,
        }));
        form.post(`/admin/purchases/${purchaseId}/payments`, {
            preserveScroll: true,
            onSuccess: () => form.reset('amount', 'note'),
        });
    }

    return (
        <form
            onSubmit={submit}
            noValidate
            className="mt-3 grid max-w-xl gap-3 rounded-lg bg-white p-4 shadow-sm sm:grid-cols-2"
        >
            <div className="space-y-1">
                <label htmlFor="pay_amount" className="text-sm font-medium">
                    Jumlah (Rp)
                </label>
                <input
                    id="pay_amount"
                    inputMode="decimal"
                    value={form.data.amount}
                    onChange={(event) => form.setData('amount', event.target.value)}
                    autoComplete="off"
                    className={inputClass}
                />
                <p className="text-xs text-zinc-500">
                    Sisa tagihan {formatRupiah(remaining)}. Tulis angka saja, tanpa titik ribuan.
                    {Number(form.data.amount) > 0 && <> Terbaca: {formatRupiah(String(Number(form.data.amount)))}</>}
                </p>
                {form.errors.amount && <p className="text-sm text-red-600">{form.errors.amount}</p>}
            </div>

            <div className="space-y-1">
                <label htmlFor="pay_date" className="text-sm font-medium">
                    Tanggal bayar
                </label>
                <input
                    id="pay_date"
                    type="date"
                    min={purchasedOn}
                    max={todayInJakarta()}
                    value={form.data.paid_on}
                    onChange={(event) => form.setData('paid_on', event.target.value)}
                    className={inputClass}
                />
                {form.errors.paid_on && <p className="text-sm text-red-600">{form.errors.paid_on}</p>}
            </div>

            <div className="space-y-1">
                <label htmlFor="pay_method" className="text-sm font-medium">
                    Cara bayar
                </label>
                <select
                    id="pay_method"
                    value={form.data.payment_method}
                    onChange={(event) => form.setData('payment_method', event.target.value)}
                    className={inputClass}
                >
                    {Object.entries(paymentMethodLabel).map(([value, label]) => (
                        <option key={value} value={value}>
                            {label}
                        </option>
                    ))}
                </select>
                {form.errors.payment_method && <p className="text-sm text-red-600">{form.errors.payment_method}</p>}
            </div>

            <div className="space-y-1">
                <label htmlFor="pay_note" className="text-sm font-medium">
                    Catatan
                </label>
                <input
                    id="pay_note"
                    value={form.data.note}
                    onChange={(event) => form.setData('note', event.target.value)}
                    autoComplete="off"
                    className={inputClass}
                />
                {form.errors.note && <p className="text-sm text-red-600">{form.errors.note}</p>}
            </div>

            <div className="sm:col-span-2">
                <button
                    type="submit"
                    disabled={form.processing}
                    className="rounded-md bg-zinc-900 px-3 py-2 text-sm font-medium text-white disabled:opacity-50"
                >
                    Catat pembayaran
                </button>
            </div>
        </form>
    );
}
