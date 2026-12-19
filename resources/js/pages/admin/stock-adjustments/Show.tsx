import { Link } from '@inertiajs/react';
import StatusNotice from '../../../components/StatusNotice';
import AdminLayout from '../../../layouts/AdminLayout';
import { formatDateTime, formatQuantity, stockReasonLabel } from '../../../lib/labels';
import type { Access } from '../../../types/access';
import type { AdjustmentItem, StockAdjustment } from '../../../types/stockAdjustment';

interface Props {
    name: string;
    tenant: string;
    access: Access;
    adjustment: StockAdjustment;
    warehouse: { id: number; name: string } | null;
    creator: string | null;
    items: AdjustmentItem[];
}

export default function Show({ name, tenant, access, adjustment, warehouse, creator, items }: Props) {
    return (
        <AdminLayout tenant={tenant} name={name} access={access}>
            <StatusNotice />
            <div>
                <h1 className="text-lg font-semibold">{adjustment.number}</h1>
                <dl className="mt-2 grid gap-x-6 gap-y-1 text-sm sm:grid-cols-2">
                    <div>
                        <dt className="inline text-zinc-500">Waktu: </dt>
                        <dd className="inline">{formatDateTime(adjustment.created_at)}</dd>
                    </div>
                    <div>
                        <dt className="inline text-zinc-500">Gudang: </dt>
                        <dd className="inline">{warehouse?.name ?? '-'}</dd>
                    </div>
                    <div>
                        <dt className="inline text-zinc-500">Alasan: </dt>
                        <dd className="inline">{stockReasonLabel[adjustment.reason] ?? adjustment.reason}</dd>
                    </div>
                    <div>
                        <dt className="inline text-zinc-500">Dibuat oleh: </dt>
                        <dd className="inline">{creator ?? '-'}</dd>
                    </div>
                    {adjustment.note && (
                        <div className="sm:col-span-2">
                            <dt className="inline text-zinc-500">Catatan: </dt>
                            <dd className="inline">{adjustment.note}</dd>
                        </div>
                    )}
                </dl>
            </div>

            <div className="mt-4 overflow-x-auto rounded-lg border border-zinc-200 bg-white">
                <table className="w-full text-left text-sm">
                    <thead className="border-b border-zinc-200 text-zinc-500">
                        <tr>
                            <th className="px-3 py-2 font-medium">SKU</th>
                            <th className="px-3 py-2 font-medium">Produk</th>
                            <th className="px-3 py-2 text-right font-medium">Perubahan</th>
                        </tr>
                    </thead>
                    <tbody>
                        {items.map((item) => (
                            <tr key={item.id} className="border-b border-zinc-100 last:border-0">
                                <td className="px-3 py-2 whitespace-nowrap">{item.sku ?? '-'}</td>
                                <td className="px-3 py-2">{item.name ?? '-'}</td>
                                <td
                                    className={`px-3 py-2 text-right whitespace-nowrap ${
                                        Number(item.quantity_change) < 0 ? 'text-red-700' : 'text-green-700'
                                    }`}
                                >
                                    {Number(item.quantity_change) > 0 ? '+' : ''}
                                    {formatQuantity(item.quantity_change)} {item.unit}
                                </td>
                            </tr>
                        ))}
                    </tbody>
                </table>
            </div>

            <p className="mt-4 text-sm">
                <Link href="/admin/stock-adjustments" className="underline">
                    Kembali ke daftar
                </Link>
            </p>
        </AdminLayout>
    );
}
