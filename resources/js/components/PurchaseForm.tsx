import { Link, router, useForm } from '@inertiajs/react';
import { useEffect, useState } from 'react';
import type { FormEvent } from 'react';
import { formatRupiah } from '../lib/money';
import type { NameOption } from '../types/expense';
import type { Purchase, PurchaseLineView, PurchaseProductMatch } from '../types/purchase';

interface Props {
    /** The draft being edited; empty when a new one is made. */
    purchase?: Purchase;
    lines?: PurchaseLineView[];
    suppliers: NameOption[];
    warehouses: NameOption[];
    matches: PurchaseProductMatch[];
}

interface Line {
    product_id: number;
    quantity: string;
    unit_price: string;
}

const PATH = '/admin/purchases';
const inputClass = 'w-full rounded-md border border-zinc-300 px-3 py-2 text-sm';
const todayInJakarta = () => new Date().toLocaleDateString('en-CA', { timeZone: 'Asia/Jakarta' });

/** A blank box means "not filled in"; the server then answers that the field is required. */
const toNumber = (value: string) => (value.trim() === '' ? null : Number(value.trim().replace(',', '.')));

/** What a line comes to, for the form only; the server works the saved figure out again. */
const lineTotal = (line: Line) => {
    const quantity = toNumber(line.quantity);
    const price = toNumber(line.unit_price);

    return quantity !== null && price !== null && quantity > 0 && price > 0
        ? Math.round(quantity * price * 100) / 100
        : 0;
};

export default function PurchaseForm({ purchase, lines = [], suppliers, warehouses, matches }: Props) {
    const form = useForm<{
        supplier_id: string;
        warehouse_id: string;
        purchased_on: string;
        due_on: string;
        note: string;
        items: Line[];
    }>({
        supplier_id: purchase ? String(purchase.supplier_id) : '',
        warehouse_id: purchase
            ? String(purchase.warehouse_id)
            : warehouses.length === 1
              ? String(warehouses[0].id)
              : '',
        purchased_on: purchase?.purchased_on ?? todayInJakarta(),
        due_on: purchase?.due_on ?? '',
        note: purchase?.note ?? '',
        items: lines.map((line) => ({
            product_id: line.product_id,
            quantity: String(Number(line.quantity)),
            unit_price: String(Number(line.unit_price)),
        })),
    });
    const [search, setSearch] = useState('');
    // What the form shows about a product it holds; only the id, the quantity and the price are sent.
    const [picked, setPicked] = useState<
        Record<number, { name: string | null; sku: string | null; unit: string | null }>
    >(Object.fromEntries(lines.map((line) => [line.product_id, { name: line.name, sku: line.sku, unit: line.unit }])));

    const lookupPath = purchase ? `${PATH}/${purchase.id}/edit` : `${PATH}/create`;

    // Look products up on the server as the person types. Only the matches come back, and the form keeps its state.
    useEffect(() => {
        const timer = setTimeout(() => {
            router.get(
                lookupPath,
                { q: search.trim() },
                { only: ['matches'], preserveState: true, preserveScroll: true, replace: true },
            );
        }, 300);

        return () => clearTimeout(timer);
    }, [search, lookupPath]);

    function add(product: PurchaseProductMatch) {
        if (form.data.items.some((line) => line.product_id === product.id)) {
            return;
        }
        setPicked((current) => ({ ...current, [product.id]: product }));
        form.setData('items', [
            ...form.data.items,
            { product_id: product.id, quantity: '', unit_price: String(Number(product.buy_price)) },
        ]);
    }

    function change(index: number, field: 'quantity' | 'unit_price', value: string) {
        form.setData(
            'items',
            form.data.items.map((line, position) => (position === index ? { ...line, [field]: value } : line)),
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
            supplier_id: data.supplier_id === '' ? null : Number(data.supplier_id),
            warehouse_id: data.warehouse_id === '' ? null : Number(data.warehouse_id),
            purchased_on: data.purchased_on === '' ? null : data.purchased_on,
            due_on: data.due_on === '' ? null : data.due_on,
            note: data.note.trim() === '' ? null : data.note,
            items: data.items.map((line) => ({
                ...line,
                quantity: toNumber(line.quantity),
                unit_price: toNumber(line.unit_price),
            })),
        }));

        if (purchase) {
            form.put(`${PATH}/${purchase.id}`);
        } else {
            form.post(PATH);
        }
    }

    const total = form.data.items.reduce((sum, line) => sum + lineTotal(line), 0);

    return (
        <form
            onSubmit={submit}
            noValidate
            className="mt-4 w-full max-w-3xl space-y-4 rounded-lg bg-white p-6 shadow-sm"
        >
            <div className="grid gap-4 sm:grid-cols-2">
                <div className="space-y-1">
                    <label htmlFor="supplier_id" className="text-sm font-medium">
                        Supplier
                    </label>
                    <select
                        id="supplier_id"
                        value={form.data.supplier_id}
                        onChange={(event) => form.setData('supplier_id', event.target.value)}
                        className={inputClass}
                    >
                        <option value="">Pilih supplier</option>
                        {suppliers.map((supplier) => (
                            <option key={supplier.id} value={supplier.id}>
                                {supplier.name}
                            </option>
                        ))}
                    </select>
                    {form.errors.supplier_id && <p className="text-sm text-red-600">{form.errors.supplier_id}</p>}
                </div>

                <div className="space-y-1">
                    <label htmlFor="warehouse_id" className="text-sm font-medium">
                        Gudang penerima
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
                    <label htmlFor="purchased_on" className="text-sm font-medium">
                        Tanggal pembelian
                    </label>
                    <input
                        id="purchased_on"
                        type="date"
                        max={todayInJakarta()}
                        value={form.data.purchased_on}
                        onChange={(event) => form.setData('purchased_on', event.target.value)}
                        className={inputClass}
                    />
                    {form.errors.purchased_on && <p className="text-sm text-red-600">{form.errors.purchased_on}</p>}
                </div>

                <div className="space-y-1">
                    <label htmlFor="due_on" className="text-sm font-medium">
                        Jatuh tempo
                    </label>
                    <input
                        id="due_on"
                        type="date"
                        value={form.data.due_on}
                        onChange={(event) => form.setData('due_on', event.target.value)}
                        className={inputClass}
                    />
                    <p className="text-xs text-zinc-500">Opsional.</p>
                    {form.errors.due_on && <p className="text-sm text-red-600">{form.errors.due_on}</p>}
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
                <p className="text-sm font-medium">Produk yang dibeli</p>
                {form.data.items.length === 0 ? (
                    <p className="text-sm text-zinc-500">Belum ada produk. Cari dan pilih produk di atas.</p>
                ) : (
                    <ul className="space-y-3">
                        {form.data.items.map((line, index) => {
                            const product = picked[line.product_id];
                            const quantityError = form.errors[`items.${index}.quantity` as keyof typeof form.errors];
                            const priceError = form.errors[`items.${index}.unit_price` as keyof typeof form.errors];

                            return (
                                <li key={line.product_id} className="space-y-1">
                                    <div className="flex flex-wrap items-center gap-3">
                                        <span className="min-w-40 flex-1 text-sm">
                                            {product?.name}
                                            <span className="ml-2 text-zinc-500">{product?.sku}</span>
                                        </span>
                                        <input
                                            aria-label={`Jumlah ${product?.name ?? ''}`}
                                            value={line.quantity}
                                            onChange={(event) => change(index, 'quantity', event.target.value)}
                                            inputMode="decimal"
                                            placeholder="Jumlah"
                                            className="w-24 rounded-md border border-zinc-300 px-3 py-2 text-sm"
                                        />
                                        <span className="w-10 text-sm text-zinc-500">{product?.unit}</span>
                                        <input
                                            aria-label={`Harga beli ${product?.name ?? ''}`}
                                            value={line.unit_price}
                                            onChange={(event) => change(index, 'unit_price', event.target.value)}
                                            inputMode="decimal"
                                            placeholder="Harga beli"
                                            className="w-32 rounded-md border border-zinc-300 px-3 py-2 text-sm"
                                        />
                                        <span className="w-28 text-right text-sm">
                                            {formatRupiah(String(lineTotal(line)))}
                                        </span>
                                        <button
                                            type="button"
                                            onClick={() => remove(index)}
                                            className="text-sm underline"
                                        >
                                            Hapus
                                        </button>
                                    </div>
                                    {quantityError && <p className="text-sm text-red-600">{quantityError}</p>}
                                    {priceError && <p className="text-sm text-red-600">{priceError}</p>}
                                </li>
                            );
                        })}
                    </ul>
                )}
                <p className="text-xs text-zinc-500">
                    Tulis angka saja, tanpa titik ribuan (contoh harga: 15000). Harga beli adalah harga satuan.
                </p>
                {form.errors.items && <p className="text-sm text-red-600">{form.errors.items}</p>}
                <p className="text-right text-sm font-medium">Total (perkiraan): {formatRupiah(String(total))}</p>
            </div>

            <p className="text-xs text-zinc-500">
                Draf belum menambah stok dan belum punya nomor. Stok bertambah setelah barang diterima.
            </p>

            <div className="flex items-center gap-4">
                <button
                    type="submit"
                    disabled={form.processing}
                    className="rounded-md bg-zinc-900 px-4 py-2 text-sm font-medium text-white disabled:opacity-50"
                >
                    Simpan draf
                </button>
                <Link href={purchase ? `${PATH}/${purchase.id}` : PATH} className="text-sm underline">
                    Batal
                </Link>
            </div>
        </form>
    );
}
