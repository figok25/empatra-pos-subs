import { Link, useForm } from '@inertiajs/react';
import type { FormEvent } from 'react';
import type { CategoryOption, Product, UnitOption } from '../types/product';

interface Props {
    /** Present when editing. */
    product?: Product;
    /** The categories to choose from: the active ones and the product's own. */
    categories: CategoryOption[];
    units: UnitOption[];
    submitLabel: string;
}

const inputClass = 'w-full rounded-md border border-zinc-300 px-3 py-2 text-sm';

/** A blank box means "not filled in"; the server then answers that the field is required. */
const toNumber = (value: string) => (value.trim() === '' ? null : Number(value.trim().replace(',', '.')));

/** "8000.00" as the server sends it becomes "8000" in the box. */
const asText = (value: string | undefined) => (value === undefined ? '' : String(Number(value)));

export default function ProductForm({ product, categories, units, submitLabel }: Props) {
    const form = useForm({
        sku: product?.sku ?? '',
        barcode: product?.barcode ?? '',
        name: product?.name ?? '',
        description: product?.description ?? '',
        category_id: product?.category_id ? String(product.category_id) : '',
        unit_id: product ? String(product.unit_id) : '',
        buy_price: asText(product?.buy_price),
        sell_price: asText(product?.sell_price),
        min_stock: product ? asText(product.min_stock) : '0',
    });

    function submit(event: FormEvent) {
        event.preventDefault();

        form.transform((data) => ({
            ...data,
            category_id: data.category_id === '' ? null : Number(data.category_id),
            unit_id: data.unit_id === '' ? null : Number(data.unit_id),
            buy_price: toNumber(data.buy_price),
            sell_price: toNumber(data.sell_price),
            min_stock: toNumber(data.min_stock),
        }));

        if (product) {
            form.put(`/admin/products/${product.id}`);
        } else {
            form.post('/admin/products');
        }
    }

    return (
        <form onSubmit={submit} noValidate className="mt-4 w-full max-w-xl space-y-4 rounded-lg bg-white p-6 shadow-sm">
            <div className="grid gap-4 sm:grid-cols-2">
                <div className="space-y-1">
                    <label htmlFor="sku" className="text-sm font-medium">
                        Kode produk
                    </label>
                    <input
                        id="sku"
                        value={form.data.sku}
                        onChange={(event) => form.setData('sku', event.target.value.toUpperCase())}
                        autoComplete="off"
                        className={inputClass}
                    />
                    <p className="text-xs text-zinc-500">Huruf besar dan angka, tidak boleh sama dengan produk lain.</p>
                    {form.errors.sku && <p className="text-sm text-red-600">{form.errors.sku}</p>}
                </div>

                <div className="space-y-1">
                    <label htmlFor="barcode" className="text-sm font-medium">
                        Barcode
                    </label>
                    <input
                        id="barcode"
                        value={form.data.barcode}
                        onChange={(event) => form.setData('barcode', event.target.value)}
                        autoComplete="off"
                        className={inputClass}
                    />
                    <p className="text-xs text-zinc-500">Opsional. Tidak boleh sama dengan produk lain.</p>
                    {form.errors.barcode && <p className="text-sm text-red-600">{form.errors.barcode}</p>}
                </div>
            </div>

            <div className="space-y-1">
                <label htmlFor="name" className="text-sm font-medium">
                    Nama produk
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
                <label htmlFor="description" className="text-sm font-medium">
                    Deskripsi
                </label>
                <textarea
                    id="description"
                    rows={3}
                    value={form.data.description}
                    onChange={(event) => form.setData('description', event.target.value)}
                    className={inputClass}
                />
                {form.errors.description && <p className="text-sm text-red-600">{form.errors.description}</p>}
            </div>

            <div className="grid gap-4 sm:grid-cols-2">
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
                        <option value="">Tanpa kategori</option>
                        {categories.map((category) => (
                            <option key={category.id} value={category.id}>
                                {category.name}
                            </option>
                        ))}
                    </select>
                    {form.errors.category_id && <p className="text-sm text-red-600">{form.errors.category_id}</p>}
                </div>

                <div className="space-y-1">
                    <label htmlFor="unit_id" className="text-sm font-medium">
                        Satuan
                    </label>
                    <select
                        id="unit_id"
                        value={form.data.unit_id}
                        onChange={(event) => form.setData('unit_id', event.target.value)}
                        className={inputClass}
                    >
                        <option value="">Pilih satuan</option>
                        {units.map((unit) => (
                            <option key={unit.id} value={unit.id}>
                                {unit.name} ({unit.abbreviation})
                            </option>
                        ))}
                    </select>
                    {units.length === 0 && (
                        <p className="text-xs text-zinc-500">
                            Belum ada satuan.{' '}
                            <Link href="/admin/units/create" className="underline">
                                Tambah satuan
                            </Link>{' '}
                            lebih dulu.
                        </p>
                    )}
                    {form.errors.unit_id && <p className="text-sm text-red-600">{form.errors.unit_id}</p>}
                </div>
            </div>

            <div className="grid gap-4 sm:grid-cols-3">
                <div className="space-y-1">
                    <label htmlFor="buy_price" className="text-sm font-medium">
                        Harga beli
                    </label>
                    <input
                        id="buy_price"
                        inputMode="decimal"
                        value={form.data.buy_price}
                        onChange={(event) => form.setData('buy_price', event.target.value)}
                        autoComplete="off"
                        className={inputClass}
                    />
                    {form.errors.buy_price && <p className="text-sm text-red-600">{form.errors.buy_price}</p>}
                </div>

                <div className="space-y-1">
                    <label htmlFor="sell_price" className="text-sm font-medium">
                        Harga jual
                    </label>
                    <input
                        id="sell_price"
                        inputMode="decimal"
                        value={form.data.sell_price}
                        onChange={(event) => form.setData('sell_price', event.target.value)}
                        autoComplete="off"
                        className={inputClass}
                    />
                    {form.errors.sell_price && <p className="text-sm text-red-600">{form.errors.sell_price}</p>}
                </div>

                <div className="space-y-1">
                    <label htmlFor="min_stock" className="text-sm font-medium">
                        Stok minimum
                    </label>
                    <input
                        id="min_stock"
                        inputMode="decimal"
                        value={form.data.min_stock}
                        onChange={(event) => form.setData('min_stock', event.target.value)}
                        autoComplete="off"
                        className={inputClass}
                    />
                    {form.errors.min_stock && <p className="text-sm text-red-600">{form.errors.min_stock}</p>}
                </div>
            </div>
            <p className="text-xs text-zinc-500">
                Tulis angka saja, tanpa titik ribuan. Contoh: 12500. Stok minimum boleh berkoma, misalnya 2,5.
            </p>

            <div className="flex items-center gap-3">
                <button
                    type="submit"
                    disabled={form.processing}
                    className="rounded-md bg-zinc-900 px-3 py-2 text-sm font-medium text-white disabled:opacity-50"
                >
                    {submitLabel}
                </button>
                <Link href="/admin/products" className="text-sm text-zinc-600">
                    Batal
                </Link>
            </div>
        </form>
    );
}
