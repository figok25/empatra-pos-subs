import { Link, useForm } from '@inertiajs/react';
import type { FormEvent } from 'react';
import type { Warehouse } from '../types/warehouse';

interface Props {
    /** Present when editing. */
    warehouse?: Warehouse;
    submitLabel: string;
}

const inputClass = 'w-full rounded-md border border-zinc-300 px-3 py-2 text-sm';

export default function WarehouseForm({ warehouse, submitLabel }: Props) {
    const form = useForm({
        code: warehouse?.code ?? '',
        name: warehouse?.name ?? '',
        address: warehouse?.address ?? '',
    });

    function submit(event: FormEvent) {
        event.preventDefault();

        if (warehouse) {
            form.put(`/admin/warehouses/${warehouse.id}`);
        } else {
            form.post('/admin/warehouses');
        }
    }

    return (
        <form onSubmit={submit} noValidate className="mt-4 w-full max-w-md space-y-4 rounded-lg bg-white p-6 shadow-sm">
            <div className="space-y-1">
                <label htmlFor="code" className="text-sm font-medium">
                    Kode gudang
                </label>
                <input
                    id="code"
                    value={form.data.code}
                    onChange={(event) => form.setData('code', event.target.value.toUpperCase())}
                    autoComplete="off"
                    className={inputClass}
                />
                <p className="text-xs text-zinc-500">Huruf besar, angka, tanda hubung. Contoh: UTAMA atau GD-01.</p>
                {form.errors.code && <p className="text-sm text-red-600">{form.errors.code}</p>}
            </div>

            <div className="space-y-1">
                <label htmlFor="name" className="text-sm font-medium">
                    Nama gudang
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
                <label htmlFor="address" className="text-sm font-medium">
                    Alamat
                </label>
                <textarea
                    id="address"
                    rows={3}
                    value={form.data.address}
                    onChange={(event) => form.setData('address', event.target.value)}
                    className={inputClass}
                />
                {form.errors.address && <p className="text-sm text-red-600">{form.errors.address}</p>}
            </div>

            <div className="flex items-center gap-3">
                <button
                    type="submit"
                    disabled={form.processing}
                    className="rounded-md bg-zinc-900 px-3 py-2 text-sm font-medium text-white disabled:opacity-50"
                >
                    {submitLabel}
                </button>
                <Link href="/admin/warehouses" className="text-sm text-zinc-600">
                    Batal
                </Link>
            </div>
        </form>
    );
}
