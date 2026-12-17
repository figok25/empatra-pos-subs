import ProductForm from '../../../components/ProductForm';
import AdminLayout from '../../../layouts/AdminLayout';
import { formatRupiah } from '../../../lib/money';
import type { Access } from '../../../types/access';
import type { CategoryOption, PriceChange, Product, UnitOption } from '../../../types/product';

interface Props {
    name: string;
    tenant: string;
    access: Access;
    product: Product;
    categories: CategoryOption[];
    units: UnitOption[];
    price_changes: PriceChange[];
}

const when = (value: string) => new Date(value).toLocaleString('id-ID', { dateStyle: 'medium', timeStyle: 'short' });

/** "Rp8.000 menjadi Rp9.000", or just the price for the first line. */
const change = (before: string | null, after: string) =>
    before === null ? formatRupiah(after) : `${formatRupiah(before)} menjadi ${formatRupiah(after)}`;

export default function Edit({ name, tenant, access, product, categories, units, price_changes }: Props) {
    return (
        <AdminLayout tenant={tenant} name={name} access={access}>
            <h1 className="text-lg font-semibold">Ubah produk {product.name}</h1>

            <ProductForm product={product} categories={categories} units={units} submitLabel="Simpan perubahan" />

            <h2 className="mt-8 text-base font-semibold">Riwayat harga</h2>
            <p className="mt-1 text-sm text-zinc-600">20 perubahan terakhir, yang terbaru di atas.</p>

            {price_changes.length === 0 ? (
                <p className="mt-2 text-sm text-zinc-600">Belum ada riwayat.</p>
            ) : (
                <div className="mt-2 overflow-x-auto rounded-lg border border-zinc-200 bg-white">
                    <table className="w-full text-left text-sm">
                        <thead className="border-b border-zinc-200 text-zinc-500">
                            <tr>
                                <th className="px-3 py-2 font-medium">Waktu</th>
                                <th className="px-3 py-2 font-medium">Harga beli</th>
                                <th className="px-3 py-2 font-medium">Harga jual</th>
                                <th className="px-3 py-2 font-medium">Oleh</th>
                            </tr>
                        </thead>
                        <tbody>
                            {price_changes.map((line) => (
                                <tr key={line.id} className="border-b border-zinc-100 last:border-0">
                                    <td className="px-3 py-2 whitespace-nowrap">{when(line.created_at)}</td>
                                    <td className="px-3 py-2">{change(line.old_buy_price, line.new_buy_price)}</td>
                                    <td className="px-3 py-2">{change(line.old_sell_price, line.new_sell_price)}</td>
                                    <td className="px-3 py-2">{line.changed_by ?? '-'}</td>
                                </tr>
                            ))}
                        </tbody>
                    </table>
                </div>
            )}
        </AdminLayout>
    );
}
