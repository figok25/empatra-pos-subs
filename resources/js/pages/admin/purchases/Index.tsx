import { Link } from '@inertiajs/react';
import Pagination from '../../../components/Pagination';
import StatusNotice from '../../../components/StatusNotice';
import AdminLayout from '../../../layouts/AdminLayout';
import { formatDay, purchaseStatusLabel } from '../../../lib/labels';
import { listUrl } from '../../../lib/listUrl';
import { formatRupiah } from '../../../lib/money';
import type { Access } from '../../../types/access';
import type { PageOf } from '../../../types/list';
import type { Purchase } from '../../../types/purchase';

interface Props {
    name: string;
    tenant: string;
    access: Access;
    purchases: PageOf<Purchase>;
    suppliers: Record<string, string>;
    warehouses: Record<string, string>;
}

const PATH = '/admin/purchases';

export default function Index({ name, tenant, access, purchases, suppliers, warehouses }: Props) {
    return (
        <AdminLayout tenant={tenant} name={name} access={access}>
            <StatusNotice />
            <div className="flex flex-wrap items-center justify-between gap-3">
                <div>
                    <h1 className="text-lg font-semibold">Pembelian</h1>
                    <p className="mt-1 text-sm text-zinc-600">
                        Barang yang dibeli dari supplier. Stok bertambah saat barang diterima; sebelum itu pembelian
                        berupa draf yang masih bisa diubah atau dihapus.
                    </p>
                </div>
                <Link
                    href={`${PATH}/create`}
                    className="rounded-md bg-zinc-900 px-3 py-2 text-sm font-medium text-white"
                >
                    Pembelian baru
                </Link>
            </div>

            {purchases.data.length === 0 ? (
                <p className="mt-4 text-sm text-zinc-600">Belum ada pembelian.</p>
            ) : (
                <div className="mt-4 overflow-x-auto rounded-lg border border-zinc-200 bg-white">
                    <table className="w-full text-left text-sm">
                        <thead className="border-b border-zinc-200 text-zinc-500">
                            <tr>
                                <th className="px-3 py-2 font-medium">Nomor</th>
                                <th className="px-3 py-2 font-medium">Tanggal</th>
                                <th className="px-3 py-2 font-medium">Supplier</th>
                                <th className="px-3 py-2 font-medium">Gudang</th>
                                <th className="px-3 py-2 text-right font-medium">Total</th>
                                <th className="px-3 py-2 font-medium">Status</th>
                            </tr>
                        </thead>
                        <tbody>
                            {purchases.data.map((purchase) => (
                                <tr key={purchase.id} className="border-b border-zinc-100 last:border-0">
                                    <td className="px-3 py-2 whitespace-nowrap">
                                        <Link href={`${PATH}/${purchase.id}`} className="font-medium underline">
                                            {purchase.number ?? `Draf #${purchase.id}`}
                                        </Link>
                                    </td>
                                    <td className="px-3 py-2 whitespace-nowrap">{formatDay(purchase.purchased_on)}</td>
                                    <td className="px-3 py-2">{suppliers[purchase.supplier_id] ?? '-'}</td>
                                    <td className="px-3 py-2">{warehouses[purchase.warehouse_id] ?? '-'}</td>
                                    <td className="px-3 py-2 text-right whitespace-nowrap">
                                        {formatRupiah(purchase.total)}
                                    </td>
                                    <td className="px-3 py-2">
                                        {purchaseStatusLabel[purchase.status] ?? purchase.status}
                                    </td>
                                </tr>
                            ))}
                        </tbody>
                    </table>
                </div>
            )}

            <Pagination page={purchases} noun="pembelian" hrefFor={(page) => listUrl(PATH, {}, page)} />
        </AdminLayout>
    );
}
