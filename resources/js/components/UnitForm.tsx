import { Link, useForm } from '@inertiajs/react';
import type { FormEvent } from 'react';
import type { Unit } from '../types/unit';

interface Props {
    /** Present when editing. */
    unit?: Unit;
    submitLabel: string;
}

const inputClass = 'w-full rounded-md border border-zinc-300 px-3 py-2 text-sm';

export default function UnitForm({ unit, submitLabel }: Props) {
    const form = useForm({
        name: unit?.name ?? '',
        abbreviation: unit?.abbreviation ?? '',
    });

    function submit(event: FormEvent) {
        event.preventDefault();

        if (unit) {
            form.put(`/admin/units/${unit.id}`);
        } else {
            form.post('/admin/units');
        }
    }

    return (
        <form onSubmit={submit} noValidate className="mt-4 w-full max-w-md space-y-4 rounded-lg bg-white p-6 shadow-sm">
            <div className="space-y-1">
                <label htmlFor="name" className="text-sm font-medium">
                    Nama satuan
                </label>
                <input
                    id="name"
                    value={form.data.name}
                    onChange={(event) => form.setData('name', event.target.value)}
                    autoComplete="off"
                    className={inputClass}
                />
                <p className="text-xs text-zinc-500">Contoh: Kilogram, Botol, Lusin.</p>
                {form.errors.name && <p className="text-sm text-red-600">{form.errors.name}</p>}
            </div>

            <div className="space-y-1">
                <label htmlFor="abbreviation" className="text-sm font-medium">
                    Singkatan
                </label>
                <input
                    id="abbreviation"
                    value={form.data.abbreviation}
                    onChange={(event) => form.setData('abbreviation', event.target.value)}
                    autoComplete="off"
                    className={inputClass}
                />
                <p className="text-xs text-zinc-500">Yang tampil di samping jumlah. Contoh: kg, btl, lsn.</p>
                {form.errors.abbreviation && <p className="text-sm text-red-600">{form.errors.abbreviation}</p>}
            </div>

            <div className="flex items-center gap-3">
                <button
                    type="submit"
                    disabled={form.processing}
                    className="rounded-md bg-zinc-900 px-3 py-2 text-sm font-medium text-white disabled:opacity-50"
                >
                    {submitLabel}
                </button>
                <Link href="/admin/units" className="text-sm text-zinc-600">
                    Batal
                </Link>
            </div>
        </form>
    );
}
