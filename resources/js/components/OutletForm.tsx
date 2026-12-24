import { Link, useForm } from '@inertiajs/react';
import type { FormEvent } from 'react';
import type { Outlet } from '../types/outlet';
import type { WarehouseOption } from '../types/warehouse';

interface Props {
    /** Present when editing. */
    outlet?: Outlet;
    /** The active warehouses to choose a default from. */
    warehouses: WarehouseOption[];
    submitLabel: string;
}

const inputClass = 'w-full rounded-md border border-zinc-300 px-3 py-2 text-sm';

export default function OutletForm({ outlet, warehouses, submitLabel }: Props) {
    const form = useForm({
        code: outlet?.code ?? '',
        name: outlet?.name ?? '',
        address: outlet?.address ?? '',
        phone: outlet?.phone ?? '',
        manager_name: outlet?.manager_name ?? '',
        default_warehouse_id: outlet?.default_warehouse_id ? String(outlet.default_warehouse_id) : '',
        receipt_footer: outlet?.receipt_footer ?? '',
    });

    function submit(event: FormEvent) {
        event.preventDefault();

        form.transform((data) => ({
            ...data,
            default_warehouse_id: data.default_warehouse_id === '' ? null : Number(data.default_warehouse_id),
        }));

        if (outlet) {
            form.put(`/admin/outlets/${outlet.id}`);
        } else {
            form.post('/admin/outlets');
        }
    }

    return (
        <form onSubmit={submit} noValidate className="mt-4 w-full max-w-md space-y-4 rounded-lg bg-white p-6 shadow-sm">
            <div className="space-y-1">
                <label htmlFor="code" className="text-sm font-medium">
                    Kode outlet
                </label>
                <input
                    id="code"
                    value={form.data.code}
                    onChange={(event) => form.setData('code', event.target.value.toUpperCase())}
                    autoComplete="off"
                    className={inputClass}
                />
                <p className="text-xs text-zinc-500">Huruf besar, angka, tanda hubung. Contoh: PUSAT atau CAB-01.</p>
                {form.errors.code && <p className="text-sm text-red-600">{form.errors.code}</p>}
            </div>

            <div className="space-y-1">
                <label htmlFor="name" className="text-sm font-medium">
                    Nama outlet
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

            <div className="space-y-1">
                <label htmlFor="phone" className="text-sm font-medium">
                    Telepon
                </label>
                <input
                    id="phone"
                    value={form.data.phone}
                    onChange={(event) => form.setData('phone', event.target.value)}
                    autoComplete="off"
                    className={inputClass}
                />
                {form.errors.phone && <p className="text-sm text-red-600">{form.errors.phone}</p>}
            </div>

            <div className="space-y-1">
                <label htmlFor="manager_name" className="text-sm font-medium">
                    Penanggung jawab
                </label>
                <input
                    id="manager_name"
                    value={form.data.manager_name}
                    onChange={(event) => form.setData('manager_name', event.target.value)}
                    autoComplete="off"
                    className={inputClass}
                />
                {form.errors.manager_name && <p className="text-sm text-red-600">{form.errors.manager_name}</p>}
            </div>

            <div className="space-y-1">
                <label htmlFor="default_warehouse_id" className="text-sm font-medium">
                    Gudang default
                </label>
                <select
                    id="default_warehouse_id"
                    value={form.data.default_warehouse_id}
                    onChange={(event) => form.setData('default_warehouse_id', event.target.value)}
                    className={inputClass}
                >
                    <option value="">Belum dipilih</option>
                    {warehouses.map((warehouse) => (
                        <option key={warehouse.id} value={warehouse.id}>
                            {warehouse.name} ({warehouse.code})
                        </option>
                    ))}
                </select>
                <p className="text-xs text-zinc-500">Opsional. Hanya gudang yang aktif yang bisa dipilih.</p>
                {form.errors.default_warehouse_id && (
                    <p className="text-sm text-red-600">{form.errors.default_warehouse_id}</p>
                )}
            </div>

            <div className="space-y-1">
                <label htmlFor="receipt_footer" className="text-sm font-medium">
                    Teks di bawah struk
                </label>
                <input
                    id="receipt_footer"
                    value={form.data.receipt_footer}
                    onChange={(event) => form.setData('receipt_footer', event.target.value)}
                    maxLength={255}
                    autoComplete="off"
                    className={inputClass}
                />
                <p className="text-xs text-zinc-500">
                    Opsional, dicetak di bagian bawah struk, misalnya "Terima kasih, barang tidak dapat ditukar".
                </p>
                {form.errors.receipt_footer && <p className="text-sm text-red-600">{form.errors.receipt_footer}</p>}
            </div>

            <div className="flex items-center gap-3">
                <button
                    type="submit"
                    disabled={form.processing}
                    className="rounded-md bg-zinc-900 px-3 py-2 text-sm font-medium text-white disabled:opacity-50"
                >
                    {submitLabel}
                </button>
                <Link href="/admin/outlets" className="text-sm text-zinc-600">
                    Batal
                </Link>
            </div>
        </form>
    );
}
