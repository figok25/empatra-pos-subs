import { router } from '@inertiajs/react';
import { useState } from 'react';
import type { FormEvent } from 'react';
import Pagination from '../../../components/Pagination';
import AdminLayout from '../../../layouts/AdminLayout';
import { listUrl } from '../../../lib/listUrl';
import type { Access } from '../../../types/access';
import type { PageOf } from '../../../types/list';
import type { StockBalance, StockFilters, StockProduct, StockUnit } from '../../../types/stock';
import type { WarehouseOption } from '../../../types/warehouse';

interface Props {
    name: string;
    tenant: string;
    access: Access;
    stocks: PageOf<StockBalance>;
    products: StockProduct[];
    units: StockUnit[];
    warehouses: WarehouseOption[];
    filters: StockFilters;
}

const PATH = '/admin/stocks';

/** A quantity with the three decimals of the database trimmed: 12.000 reads as 12 and 2.500 as 2,5. */
function quantity(value: string): string {
    return Number(value).toLocaleString('id-ID', { maximumFractionDigits: 3 });
}

export default function Index({ name, tenant, access, stocks, products, units, warehouses, filters }: Props) {
    const [q, setQ] = useState(filters.q ?? '');
    const [warehouse, setWarehouse] = useState(filters.warehouse ? String(filters.warehouse) : '');

    const productOf = new Map(products.map((product) => [product.id, product]));
    const unitOf = new Map(units.map((unit) => [unit.id, unit]));
    const warehouseOf = new Map(warehouses.map((option) => [option.id, option]));

    function search(event: FormEvent) {
        event.preventDefault();

        router.get(listUrl(PATH, { q: q.trim(), warehouse }));
    }

    return (
        <AdminLayout tenant={tenant} name={name} access={access}>
            <div>
                <h1 className="text-lg font-semibold">Stok</h1>
                <p className="mt-1 text-sm text-zinc-600">
                    Saldo stok per gudang. Stok berubah lewat dokumen, bukan diubah di sini.
                </p>
            </div>

            <form onSubmit={search} className="mt-4 flex flex-wrap items-end gap-3 text-sm">
                <div className="space-y-1">
                    <label htmlFor="q" className="font-medium">
                        Cari
                    </label>
                    <input
                        id="q"
                        value={q}
                        onChange={(event) => setQ(event.target.value)}
                        placeholder="Nama, SKU, atau barcode"
                        className="rounded-md border border-zinc-300 px-3 py-2"
                    />
                </div>
                <div className="space-y-1">
                    <label htmlFor="warehouse" className="font-medium">
                        Gudang
                    </label>
                    <select
                        id="warehouse"
                        value={warehouse}
                        onChange={(event) => setWarehouse(event.target.value)}
                        className="rounded-md border border-zinc-300 px-3 py-2"
                    >
                        <option value="">Semua gudang</option>
                        {warehouses.map((option) => (
                            <option key={option.id} value={option.id}>
                                {option.name}
                            </option>
                        ))}
                    </select>
                </div>
                <button type="submit" className="rounded-md bg-zinc-900 px-3 py-2 font-medium text-white">
                    Cari
                </button>
            </form>

            {stocks.data.length === 0 ? (
                <p className="mt-4 text-sm text-zinc-600">
                    {filters.q || filters.warehouse
                        ? 'Tidak ada stok yang cocok.'
                        : 'Belum ada stok. Saldo muncul setelah stok masuk lewat penyesuaian atau pembelian.'}
                </p>
            ) : (
                <div className="mt-4 overflow-x-auto rounded-lg border border-zinc-200 bg-white">
                    <table className="w-full text-left text-sm">
                        <thead className="border-b border-zinc-200 text-zinc-500">
                            <tr>
                                <th className="px-3 py-2 font-medium">SKU</th>
                                <th className="px-3 py-2 font-medium">Produk</th>
                                <th className="px-3 py-2 font-medium">Gudang</th>
                                <th className="px-3 py-2 text-right font-medium">Stok</th>
                                <th className="px-3 py-2 text-right font-medium">Minimum</th>
                                <th className="px-3 py-2" />
                            </tr>
                        </thead>
                        <tbody>
                            {stocks.data.map((stock) => {
                                const product = productOf.get(stock.product_id);
                                const unit = product ? unitOf.get(product.unit_id) : undefined;
                                const minimum = product ? Number(product.min_stock) : 0;
                                const low = minimum > 0 && Number(stock.quantity) < minimum;

                                return (
                                    <tr key={stock.id} className="border-b border-zinc-100 last:border-0">
                                        <td className="px-3 py-2 whitespace-nowrap">{product?.sku ?? '-'}</td>
                                        <td className="px-3 py-2">{product?.name ?? '-'}</td>
                                        <td className="px-3 py-2">
                                            {warehouseOf.get(stock.warehouse_id)?.name ?? '-'}
                                        </td>
                                        <td className="px-3 py-2 text-right whitespace-nowrap">
                                            {quantity(stock.quantity)} {unit?.abbreviation}
                                        </td>
                                        <td className="px-3 py-2 text-right whitespace-nowrap">
                                            {minimum > 0 ? quantity(product!.min_stock) : '-'}
                                        </td>
                                        <td className="px-3 py-2 whitespace-nowrap">
                                            {low && <span className="text-red-700">Di bawah minimum</span>}
                                        </td>
                                    </tr>
                                );
                            })}
                        </tbody>
                    </table>
                </div>
            )}

            <Pagination
                page={stocks}
                noun="stok"
                hrefFor={(page) =>
                    listUrl(
                        PATH,
                        { q: filters.q, warehouse: filters.warehouse ? String(filters.warehouse) : null },
                        page,
                    )
                }
            />
        </AdminLayout>
    );
}
