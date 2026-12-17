import { Link, router } from '@inertiajs/react';
import ListSearch from '../../../components/ListSearch';
import Pagination from '../../../components/Pagination';
import StatusNotice from '../../../components/StatusNotice';
import AdminLayout from '../../../layouts/AdminLayout';
import { listUrl } from '../../../lib/listUrl';
import { formatRupiah } from '../../../lib/money';
import type { Access } from '../../../types/access';
import type { ListFilters, PageOf } from '../../../types/list';
import type { CategoryOption, Product, UnitOption } from '../../../types/product';

interface Props {
    name: string;
    tenant: string;
    access: Access;
    products: PageOf<Product>;
    /** The categories and units of the products on this page. */
    categories: CategoryOption[];
    units: UnitOption[];
    usage: { active: number; max: number | null };
    filters: ListFilters;
}

const PATH = '/admin/products';

export default function Index({ name, tenant, access, products, categories, units, usage, filters }: Props) {
    const full = usage.max !== null && usage.active >= usage.max;

    function toggle(product: Product) {
        const action = product.is_active ? 'Nonaktifkan' : 'Aktifkan';

        if (window.confirm(`${action} produk ${product.name}?`)) {
            if (product.is_active) {
                router.delete(`${PATH}/${product.id}/activation`);
            } else {
                router.post(`${PATH}/${product.id}/activation`);
            }
        }
    }

    return (
        <AdminLayout tenant={tenant} name={name} access={access}>
            <div className="flex flex-wrap items-center justify-between gap-3">
                <div>
                    <h1 className="text-lg font-semibold">Produk</h1>
                    <p className="mt-1 text-sm text-zinc-600">
                        Produk aktif: {usage.active}
                        {usage.max !== null ? ` dari ${usage.max}` : ' (tanpa batas)'}.
                        {full && (
                            <>
                                {' '}
                                <Link href="/admin/billing/invoices/create" className="underline">
                                    Perpanjang atau pilih paket
                                </Link>{' '}
                                untuk menambah produk.
                            </>
                        )}
                    </p>
                </div>
                <Link
                    href={`${PATH}/create`}
                    className="rounded-md bg-zinc-900 px-3 py-2 text-sm font-medium text-white"
                >
                    Tambah produk
                </Link>
            </div>

            <ListSearch path={PATH} filters={filters} placeholder="Nama, kode, atau barcode" />

            <div className="mt-4">
                <StatusNotice />
            </div>

            {products.data.length === 0 ? (
                <p className="mt-2 text-sm text-zinc-600">
                    {filters.q || filters.status
                        ? 'Tidak ada produk yang cocok.'
                        : 'Belum ada produk. Tambahkan produk pertama.'}
                </p>
            ) : (
                <div className="mt-2 overflow-x-auto rounded-lg border border-zinc-200 bg-white">
                    <table className="w-full text-left text-sm">
                        <thead className="border-b border-zinc-200 text-zinc-500">
                            <tr>
                                <th className="px-3 py-2 font-medium">Kode</th>
                                <th className="px-3 py-2 font-medium">Nama</th>
                                <th className="px-3 py-2 font-medium">Kategori</th>
                                <th className="px-3 py-2 font-medium">Satuan</th>
                                <th className="px-3 py-2 text-right font-medium">Harga jual</th>
                                <th className="px-3 py-2 font-medium">Status</th>
                                <th className="px-3 py-2" />
                            </tr>
                        </thead>
                        <tbody>
                            {products.data.map((product) => (
                                <tr key={product.id} className="border-b border-zinc-100 last:border-0">
                                    <td className="px-3 py-2 whitespace-nowrap">{product.sku}</td>
                                    <td className="px-3 py-2">
                                        {product.name}
                                        {product.barcode && (
                                            <span className="block text-xs text-zinc-500">{product.barcode}</span>
                                        )}
                                    </td>
                                    <td className="px-3 py-2">
                                        {categories.find((category) => category.id === product.category_id)?.name ??
                                            '-'}
                                    </td>
                                    <td className="px-3 py-2">
                                        {units.find((unit) => unit.id === product.unit_id)?.abbreviation ?? '-'}
                                    </td>
                                    <td className="px-3 py-2 text-right whitespace-nowrap">
                                        {formatRupiah(product.sell_price)}
                                    </td>
                                    <td className="px-3 py-2">{product.is_active ? 'Aktif' : 'Tidak aktif'}</td>
                                    <td className="px-3 py-2 text-right whitespace-nowrap">
                                        <Link href={`${PATH}/${product.id}/edit`} className="underline">
                                            Ubah
                                        </Link>
                                        <button
                                            type="button"
                                            onClick={() => toggle(product)}
                                            className="ml-3 underline"
                                        >
                                            {product.is_active ? 'Nonaktifkan' : 'Aktifkan'}
                                        </button>
                                    </td>
                                </tr>
                            ))}
                        </tbody>
                    </table>
                </div>
            )}

            <Pagination
                page={products}
                noun="produk"
                hrefFor={(page) => listUrl(PATH, { q: filters.q, status: filters.status }, page)}
            />
        </AdminLayout>
    );
}
