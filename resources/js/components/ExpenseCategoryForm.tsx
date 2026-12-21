import { Link, useForm } from '@inertiajs/react';
import type { FormEvent } from 'react';
import type { ExpenseCategory } from '../types/expense';

interface Props {
    /** Present when editing. */
    category?: ExpenseCategory;
    submitLabel: string;
}

const inputClass = 'w-full rounded-md border border-zinc-300 px-3 py-2 text-sm';

export default function ExpenseCategoryForm({ category, submitLabel }: Props) {
    const form = useForm({
        name: category?.name ?? '',
        code: category?.code ?? '',
    });

    function submit(event: FormEvent) {
        event.preventDefault();

        if (category) {
            form.put(`/admin/expense-categories/${category.id}`);
        } else {
            form.post('/admin/expense-categories');
        }
    }

    return (
        <form onSubmit={submit} noValidate className="mt-4 w-full max-w-md space-y-4 rounded-lg bg-white p-6 shadow-sm">
            <div className="space-y-1">
                <label htmlFor="name" className="text-sm font-medium">
                    Nama kategori
                </label>
                <input
                    id="name"
                    value={form.data.name}
                    onChange={(event) => form.setData('name', event.target.value)}
                    autoComplete="off"
                    className={inputClass}
                />
                {form.errors.name && <p className="text-sm text-red-600">{form.errors.name}</p>}
            </div>

            <div className="space-y-1">
                <label htmlFor="code" className="text-sm font-medium">
                    Kode kategori
                </label>
                <input
                    id="code"
                    value={form.data.code}
                    onChange={(event) => form.setData('code', event.target.value.toUpperCase())}
                    autoComplete="off"
                    className={inputClass}
                />
                <p className="text-xs text-zinc-500">
                    Opsional. Huruf besar, angka, tanda hubung. Contoh: LSTRK atau SEWA-01.
                </p>
                {form.errors.code && <p className="text-sm text-red-600">{form.errors.code}</p>}
            </div>

            <div className="flex items-center gap-3">
                <button
                    type="submit"
                    disabled={form.processing}
                    className="rounded-md bg-zinc-900 px-3 py-2 text-sm font-medium text-white disabled:opacity-50"
                >
                    {submitLabel}
                </button>
                <Link href="/admin/expense-categories" className="text-sm text-zinc-600">
                    Batal
                </Link>
            </div>
        </form>
    );
}
