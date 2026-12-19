import { Link, router, useForm } from '@inertiajs/react';
import { useEffect, useState } from 'react';
import type { FormEvent } from 'react';
import FlashError from '../../../components/FlashError';
import AdminLayout from '../../../layouts/AdminLayout';
import { stockReasonLabel } from '../../../lib/labels';
import type { Access } from '../../../types/access';
import type { ProductMatch } from '../../../types/stockAdjustment';
import type { WarehouseOption } from '../../../types/warehouse';

interface Props {
    name: string;
    tenant: string;
    access: Access;
    warehouses: Pick<WarehouseOption, 'id' | 'name'>[];
    matches: ProductMatch[];
}

interface Line {
    product_id: number;
    quantity_change: string;
}

const PATH = '/admin/stock-adjustments';
const inputClass = 'w-full rounded-md border border-zinc-300 px-3 py-2 text-sm';

/** A blank box means "not filled in"; the server then answers that the field is required. */
const toNumber = (value: string) => (value.trim() === '' ? null : Number(value.trim().replace(',', '.')));

export default function Create({ name, tenant, access, warehouses, matches }: Props) {
    const form = useForm<{ warehouse_id: string; reason: string; note: string; items: Line[] }>({
        warehouse_id: warehouses.length === 1 ? String(warehouses[0].id) : '',
        reason: '',
        note: '',
        items: [],
    });
    const [search, setSearch] = useState('');
    // What the form shows about a product it added; only the id and the quantity are sent.
    const [picked, setPicked] = useState<Record<number, ProductMatch>>({});

    // Look products up on the server as the person types. Only the matches come back, and the form keeps its state.
    useEffect(() => {
        const timer = setTimeout(() => {
            router.get(
                `${PATH}/create`,
                { q: search.trim() },
                { only: ['matches'], preserveState: true, preserveScroll: true, replace: true },
            );
        }, 300);

        return () => clearTimeout(timer);
    }, [search]);

    function add(product: ProductMatch) {
        if (form.data.items.some((line) => line.product_id === product.id)) {
            return;
        }
        setPicked((current) => ({ ...current, [product.id]: product }));
        form.setData('items', [...form.data.items, { product_id: product.id, quantity_change: '' }]);
    }

    function change(index: number, quantity_change: string) {
        form.setData(
            'items',
            form.data.items.map((line, position) => (position === index ? { ...line, quantity_change } : line)),
        );
    }

    function remove(index: number) {
        form.setData(
            'items',
            form.data.items.filter((_, position) => position !== index),
        );
    }

    function submit(event: FormEvent) {
        event.preventDefault();

        form.transform((data) => ({
            ...data,
            warehouse_id: data.warehouse_id === '' ? null : Number(data.warehouse_id),
            reason: data.reason === '' ? null : data.reason,
            note: data.note.trim() === '' ? null : data.note,
            items: data.items.map((line) => ({ ...line, quantity_change: toNumber(line.quantity_change) })),
        }));
        form.post(PATH);
    }

    return (
        <AdminLayout tenant={tenant} name={name} access={access}>
            <h1 className="text-lg font-semibold">Penyesuaian stok baru</h1>
            <FlashError />

            <form
                onSubmit={submit}
                noValidate
                className="mt-4 w-full max-w-2xl space-y-4 rounded-lg bg-white p-6 shadow-sm"
            >
                <div className="grid gap-4 sm:grid-cols-2">
                    <div className="space-y-1">
                        <label htmlFor="warehouse_id" className="text-sm font-medium">
                            Gudang
                        </label>
                        <select
                            id="warehouse_id"
                            value={form.data.warehouse_id}
                            onChange={(event) => form.setData('warehouse_id', event.target.value)}
                            className={inputClass}
                        >
                            <option value="">Pilih gudang</option>
                            {warehouses.map((warehouse) => (
                                <option key={warehouse.id} value={warehouse.id}>
                                    {warehouse.name}
                                </option>
                            ))}
                        </select>
                        {form.errors.warehouse_id && <p className="text-sm text-red-600">{form.errors.warehouse_id}</p>}
                    </div>

                    <div className="space-y-1">
                        <label htmlFor="reason" className="text-sm font-medium">
                            Alasan
                        </label>
                        <select
                            id="reason"
                            value={form.data.reason}
                            onChange={(event) => form.setData('reason', event.target.value)}
                            className={inputClass}
                        >
                            <option value="">Pilih alasan</option>
                            {Object.entries(stockReasonLabel).map(([value, label]) => (
                                <option key={value} value={value}>
                                    {label}
                                </option>
                            ))}
                        </select>
                        {form.errors.reason && <p className="text-sm text-red-600">{form.errors.reason}</p>}
                    </div>
                </div>

                <div className="space-y-1">
                    <label htmlFor="note" className="text-sm font-medium">
                        Catatan
                    </label>
                    <textarea
                        id="note"
                        value={form.data.note}
                        onChange={(event) => form.setData('note', event.target.value)}
                        rows={2}
                        className={inputClass}
                    />
                    <p className="text-xs text-zinc-500">Opsional, wajib bila alasannya Lainnya.</p>
                    {form.errors.note && <p className="text-sm text-red-600">{form.errors.note}</p>}
                </div>

                <div className="space-y-2">
                    <label htmlFor="search" className="text-sm font-medium">
                        Tambah produk
                    </label>
                    <input
                        id="search"
                        value={search}
                        onChange={(event) => setSearch(event.target.value)}
                        placeholder="Ketik nama, SKU, atau barcode"
                        autoComplete="off"
                        className={inputClass}
                    />
                    {search.trim() !== '' && (
                        <ul className="divide-y divide-zinc-100 rounded-md border border-zinc-200 text-sm">
                            {matches.length === 0 && (
                                <li className="px-3 py-2 text-zinc-500">Tidak ada produk aktif yang cocok.</li>
                            )}
                            {matches.map((product) => (
                                <li key={product.id}>
                                    <button
                                        type="button"
                                        onClick={() => add(product)}
                                        className="flex w-full justify-between gap-3 px-3 py-2 text-left hover:bg-zinc-50"
                                    >
                                        <span>{product.name}</span>
                                        <span className="text-zinc-500">{product.sku}</span>
                                    </button>
                                </li>
                            ))}
                        </ul>
                    )}
                </div>

                <div className="space-y-2">
                    <p className="text-sm font-medium">Produk yang disesuaikan</p>
                    {form.data.items.length === 0 ? (
                        <p className="text-sm text-zinc-500">Belum ada produk. Cari dan pilih produk di atas.</p>
                    ) : (
                        <ul className="space-y-2">
                            {form.data.items.map((line, index) => {
                                const product = picked[line.product_id];
                                const error = form.errors[`items.${index}.quantity_change` as keyof typeof form.errors];

                                return (
                                    <li key={line.product_id} className="space-y-1">
                                        <div className="flex items-center gap-3">
                                            <span className="min-w-0 flex-1 text-sm">
                                                {product?.name}
                                                <span className="ml-2 text-zinc-500">{product?.sku}</span>
                                            </span>
                                            <input
                                                aria-label={`Jumlah ${product?.name ?? ''}`}
                                                value={line.quantity_change}
                                                onChange={(event) => change(index, event.target.value)}
                                                inputMode="decimal"
                                                placeholder="+5 atau -2"
                                                className="w-28 rounded-md border border-zinc-300 px-3 py-2 text-sm"
                                            />
                                            <span className="w-10 text-sm text-zinc-500">{product?.unit}</span>
                                            <button
                                                type="button"
                                                onClick={() => remove(index)}
                                                className="text-sm underline"
                                            >
                                                Hapus
                                            </button>
                                        </div>
                                        {error && <p className="text-sm text-red-600">{error}</p>}
                                    </li>
                                );
                            })}
                        </ul>
                    )}
                    <p className="text-xs text-zinc-500">
                        Isi selisihnya: angka positif menambah stok, negatif (dengan tanda minus) mengurangi.
                    </p>
                    {form.errors.items && <p className="text-sm text-red-600">{form.errors.items}</p>}
                </div>

                <div className="flex items-center gap-4">
                    <button
                        type="submit"
                        disabled={form.processing}
                        className="rounded-md bg-zinc-900 px-4 py-2 text-sm font-medium text-white disabled:opacity-50"
                    >
                        Simpan penyesuaian
                    </button>
                    <Link href={PATH} className="text-sm underline">
                        Batal
                    </Link>
                </div>
            </form>
        </AdminLayout>
    );
}
