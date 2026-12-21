import { Link, router } from '@inertiajs/react';
import FlashError from '../../../components/FlashError';
import StatusNotice from '../../../components/StatusNotice';
import AdminLayout from '../../../layouts/AdminLayout';
import { formatDay, purchaseStatusLabel } from '../../../lib/labels';
import { formatRupiah } from '../../../lib/money';
import type { Access } from '../../../types/access';
import type { Purchase, PurchaseLineView } from '../../../types/purchase';

interface Props {
    name: string;
    tenant: string;
    access: Access;
    purchase: Purchase;
    lines: PurchaseLineView[];
    supplier: string | null;
    warehouse: string | null;
    creator: string | null;
    receiver: string | null;
}

const PATH = '/admin/purchases';

export default function Show({ name, tenant, access, purchase, lines, supplier, warehouse, creator, receiver }: Props) {
    const draft = purchase.status === 'draft';

    function receive() {
        if (window.confirm('Terima barang dan tambahkan ke stok? Pembelian tidak bisa diubah setelah itu.')) {
            router.post(`${PATH}/${purchase.id}/receive`);
        }
    }

    function destroy() {
        if (window.confirm('Hapus draf pembelian ini?')) {
            router.delete(`${PATH}/${purchase.id}`);
        }
    }

    return (
        <AdminLayout tenant={tenant} name={name} access={access}>
            <StatusNotice />
            <FlashError />
            <h1 className="text-lg font-semibold">{purchase.number ?? `Draf pembelian #${purchase.id}`}</h1>
            <dl className="mt-2 grid gap-x-6 gap-y-1 text-sm sm:grid-cols-2">
                <div>
                    <dt className="inline text-zinc-500">Status: </dt>
                    <dd className="inline">{purchaseStatusLabel[purchase.status] ?? purchase.status}</dd>
                </div>
                <div>
                    <dt className="inline text-zinc-500">Tanggal pembelian: </dt>
                    <dd className="inline">{formatDay(purchase.purchased_on)}</dd>
                </div>
                <div>
                    <dt className="inline text-zinc-500">Supplier: </dt>
                    <dd className="inline">{supplier ?? '-'}</dd>
                </div>
                <div>
                    <dt className="inline text-zinc-500">Jatuh tempo: </dt>
                    <dd className="inline">{purchase.due_on ? formatDay(purchase.due_on) : '-'}</dd>
                </div>
                <div>
                    <dt className="inline text-zinc-500">Gudang penerima: </dt>
                    <dd className="inline">{warehouse ?? '-'}</dd>
                </div>
                <div>
                    <dt className="inline text-zinc-500">Dibuat oleh: </dt>
                    <dd className="inline">{creator ?? '-'}</dd>
                </div>
                {receiver && (
                    <div>
                        <dt className="inline text-zinc-500">Diterima oleh: </dt>
                        <dd className="inline">{receiver}</dd>
                    </div>
                )}
                {purchase.note && (
                    <div className="sm:col-span-2">
                        <dt className="inline text-zinc-500">Catatan: </dt>
                        <dd className="inline">{purchase.note}</dd>
                    </div>
                )}
            </dl>

            <div className="mt-4 overflow-x-auto rounded-lg border border-zinc-200 bg-white">
                <table className="w-full text-left text-sm">
                    <thead className="border-b border-zinc-200 text-zinc-500">
                        <tr>
                            <th className="px-3 py-2 font-medium">Produk</th>
                            <th className="px-3 py-2 text-right font-medium">Jumlah</th>
                            <th className="px-3 py-2 text-right font-medium">Harga beli</th>
                            <th className="px-3 py-2 text-right font-medium">Jumlah harga</th>
                        </tr>
                    </thead>
                    <tbody>
                        {lines.map((line) => (
                            <tr key={line.product_id} className="border-b border-zinc-100 last:border-0">
                                <td className="px-3 py-2">
                                    {line.name}
                                    <span className="ml-2 text-zinc-500">{line.sku}</span>
                                </td>
                                <td className="px-3 py-2 text-right whitespace-nowrap">
                                    {Number(line.quantity)} {line.unit}
                                </td>
                                <td className="px-3 py-2 text-right whitespace-nowrap">
                                    {formatRupiah(line.unit_price)}
                                </td>
                                <td className="px-3 py-2 text-right whitespace-nowrap">
                                    {formatRupiah(line.line_total)}
                                </td>
                            </tr>
                        ))}
                    </tbody>
                    <tfoot>
                        <tr className="border-t border-zinc-200 font-medium">
                            <td className="px-3 py-2" colSpan={3}>
                                Total
                            </td>
                            <td className="px-3 py-2 text-right whitespace-nowrap">{formatRupiah(purchase.total)}</td>
                        </tr>
                    </tfoot>
                </table>
            </div>

            {draft && (
                <div className="mt-4 flex flex-wrap items-center gap-3">
                    <button
                        type="button"
                        onClick={receive}
                        className="rounded-md bg-zinc-900 px-3 py-2 text-sm font-medium text-white"
                    >
                        Terima barang
                    </button>
                    <Link href={`${PATH}/${purchase.id}/edit`} className="text-sm underline">
                        Ubah draf
                    </Link>
                    <button type="button" onClick={destroy} className="text-sm text-red-700 underline">
                        Hapus draf
                    </button>
                </div>
            )}

            <p className="mt-4 text-sm">
                <Link href={PATH} className="underline">
                    Kembali ke daftar
                </Link>
            </p>
        </AdminLayout>
    );
}
