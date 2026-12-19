import { Link } from '@inertiajs/react';
import Pagination from '../../../components/Pagination';
import StatusNotice from '../../../components/StatusNotice';
import AdminLayout from '../../../layouts/AdminLayout';
import { formatDateTime, stockReasonLabel } from '../../../lib/labels';
import { listUrl } from '../../../lib/listUrl';
import type { Access } from '../../../types/access';
import type { PageOf } from '../../../types/list';
import type { StockAdjustment } from '../../../types/stockAdjustment';
import type { WarehouseOption } from '../../../types/warehouse';

interface Props {
    name: string;
    tenant: string;
    access: Access;
    adjustments: PageOf<StockAdjustment>;
    warehouses: Pick<WarehouseOption, 'id' | 'name'>[];
    item_counts: Record<string, number>;
    creators: Record<string, string>;
}

const PATH = '/admin/stock-adjustments';

export default function Index({ name, tenant, access, adjustments, warehouses, item_counts, creators }: Props) {
    const warehouseOf = new Map(warehouses.map((warehouse) => [warehouse.id, warehouse]));

    return (
        <AdminLayout tenant={tenant} name={name} access={access}>
            <StatusNotice />
            <div className="flex flex-wrap items-center justify-between gap-3">
                <div>
                    <h1 className="text-lg font-semibold">Penyesuaian stok</h1>
                    <p className="mt-1 text-sm text-zinc-600">
                        Stok awal, hasil hitung, barang rusak atau hilang. Penyesuaian langsung berlaku dan tidak bisa
                        diubah.
                    </p>
                </div>
                <Link
                    href={`${PATH}/create`}
                    className="rounded-md bg-zinc-900 px-3 py-2 text-sm font-medium text-white"
                >
                    Penyesuaian baru
                </Link>
            </div>

            {adjustments.data.length === 0 ? (
                <p className="mt-4 text-sm text-zinc-600">Belum ada penyesuaian.</p>
            ) : (
                <div className="mt-4 overflow-x-auto rounded-lg border border-zinc-200 bg-white">
                    <table className="w-full text-left text-sm">
                        <thead className="border-b border-zinc-200 text-zinc-500">
                            <tr>
                                <th className="px-3 py-2 font-medium">Nomor</th>
                                <th className="px-3 py-2 font-medium">Waktu</th>
                                <th className="px-3 py-2 font-medium">Gudang</th>
                                <th className="px-3 py-2 font-medium">Alasan</th>
                                <th className="px-3 py-2 text-right font-medium">Produk</th>
                                <th className="px-3 py-2 font-medium">Dibuat oleh</th>
                            </tr>
                        </thead>
                        <tbody>
                            {adjustments.data.map((adjustment) => (
                                <tr key={adjustment.id} className="border-b border-zinc-100 last:border-0">
                                    <td className="px-3 py-2 whitespace-nowrap">
                                        <Link href={`${PATH}/${adjustment.id}`} className="font-medium underline">
                                            {adjustment.number}
                                        </Link>
                                    </td>
                                    <td className="px-3 py-2 whitespace-nowrap">
                                        {formatDateTime(adjustment.created_at)}
                                    </td>
                                    <td className="px-3 py-2">
                                        {warehouseOf.get(adjustment.warehouse_id)?.name ?? '-'}
                                    </td>
                                    <td className="px-3 py-2">
                                        {stockReasonLabel[adjustment.reason] ?? adjustment.reason}
                                    </td>
                                    <td className="px-3 py-2 text-right">{item_counts[adjustment.id] ?? 0}</td>
                                    <td className="px-3 py-2">
                                        {adjustment.created_by_id ? (creators[adjustment.created_by_id] ?? '-') : '-'}
                                    </td>
                                </tr>
                            ))}
                        </tbody>
                    </table>
                </div>
            )}

            <Pagination page={adjustments} noun="penyesuaian" hrefFor={(page) => listUrl(PATH, {}, page)} />
        </AdminLayout>
    );
}
