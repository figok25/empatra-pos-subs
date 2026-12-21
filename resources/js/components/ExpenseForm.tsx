import { Link, useForm } from '@inertiajs/react';
import type { FormEvent } from 'react';
import { paymentMethodLabel } from '../lib/labels';
import { formatRupiah } from '../lib/money';
import type { NameOption } from '../types/expense';

interface Props {
    /** The active categories to choose from. */
    categories: NameOption[];
    /** The active outlets to choose from; an expense may also belong to no outlet. */
    outlets: NameOption[];
}

const inputClass = 'w-full rounded-md border border-zinc-300 px-3 py-2 text-sm';
const todayInJakarta = () => new Date().toLocaleDateString('en-CA', { timeZone: 'Asia/Jakarta' });

export default function ExpenseForm({ categories, outlets }: Props) {
    const form = useForm({
        spent_on: todayInJakarta(),
        category_id: '',
        outlet_id: '',
        description: '',
        amount: '',
        payment_method: 'cash',
    });

    function submit(event: FormEvent) {
        event.preventDefault();

        form.transform((data) => ({
            ...data,
            category_id: data.category_id === '' ? null : Number(data.category_id),
            outlet_id: data.outlet_id === '' ? null : Number(data.outlet_id),
        }));
        form.post('/admin/expenses');
    }

    return (
        <form onSubmit={submit} noValidate className="mt-4 w-full max-w-md space-y-4 rounded-lg bg-white p-6 shadow-sm">
            <div className="space-y-1">
                <label htmlFor="spent_on" className="text-sm font-medium">
                    Tanggal
                </label>
                <input
                    id="spent_on"
                    type="date"
                    max={todayInJakarta()}
                    value={form.data.spent_on}
                    onChange={(event) => form.setData('spent_on', event.target.value)}
                    className={inputClass}
                />
                {form.errors.spent_on && <p className="text-sm text-red-600">{form.errors.spent_on}</p>}
            </div>

            <div className="space-y-1">
                <label htmlFor="category_id" className="text-sm font-medium">
                    Kategori
                </label>
                <select
                    id="category_id"
                    value={form.data.category_id}
                    onChange={(event) => form.setData('category_id', event.target.value)}
                    className={inputClass}
                >
                    <option value="">Pilih kategori</option>
                    {categories.map((category) => (
                        <option key={category.id} value={category.id}>
                            {category.name}
                        </option>
                    ))}
                </select>
                {categories.length === 0 && (
                    <p className="text-xs text-zinc-500">
                        Belum ada kategori aktif.{' '}
                        <Link href="/admin/expense-categories/create" className="underline">
                            Tambah kategori pengeluaran
                        </Link>
                        .
                    </p>
                )}
                {form.errors.category_id && <p className="text-sm text-red-600">{form.errors.category_id}</p>}
            </div>

            <div className="space-y-1">
                <label htmlFor="outlet_id" className="text-sm font-medium">
                    Outlet
                </label>
                <select
                    id="outlet_id"
                    value={form.data.outlet_id}
                    onChange={(event) => form.setData('outlet_id', event.target.value)}
                    className={inputClass}
                >
                    <option value="">Pusat (semua outlet)</option>
                    {outlets.map((outlet) => (
                        <option key={outlet.id} value={outlet.id}>
                            {outlet.name}
                        </option>
                    ))}
                </select>
                {form.errors.outlet_id && <p className="text-sm text-red-600">{form.errors.outlet_id}</p>}
            </div>

            <div className="space-y-1">
                <label htmlFor="description" className="text-sm font-medium">
                    Keterangan
                </label>
                <input
                    id="description"
                    value={form.data.description}
                    onChange={(event) => form.setData('description', event.target.value)}
                    autoComplete="off"
                    className={inputClass}
                />
                {form.errors.description && <p className="text-sm text-red-600">{form.errors.description}</p>}
            </div>

            <div className="space-y-1">
                <label htmlFor="amount" className="text-sm font-medium">
                    Jumlah (Rp)
                </label>
                <input
                    id="amount"
                    inputMode="decimal"
                    value={form.data.amount}
                    onChange={(event) => form.setData('amount', event.target.value)}
                    autoComplete="off"
                    className={inputClass}
                />
                <p className="text-xs text-zinc-500">
                    Tulis angka saja, tanpa titik ribuan. Contoh: 150000.
                    {Number(form.data.amount) > 0 && <> Terbaca: {formatRupiah(form.data.amount)}</>}
                </p>
                {form.errors.amount && <p className="text-sm text-red-600">{form.errors.amount}</p>}
            </div>

            <div className="space-y-1">
                <label htmlFor="payment_method" className="text-sm font-medium">
                    Cara bayar
                </label>
                <select
                    id="payment_method"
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

            <p className="text-xs text-zinc-500">
                Pengeluaran langsung berlaku dan tidak bisa diubah. Bila ada kesalahan, batalkan lalu catat ulang.
            </p>

            <div className="flex items-center gap-3">
                <button
                    type="submit"
                    disabled={form.processing}
                    className="rounded-md bg-zinc-900 px-3 py-2 text-sm font-medium text-white disabled:opacity-50"
                >
                    Simpan pengeluaran
                </button>
                <Link href="/admin/expenses" className="text-sm text-zinc-600">
                    Batal
                </Link>
            </div>
        </form>
    );
}
