import { Link, router } from '@inertiajs/react';
import FlashError from '../../../components/FlashError';
import PurchasePaymentForm from '../../../components/PurchasePaymentForm';
import StatusNotice from '../../../components/StatusNotice';
import AdminLayout from '../../../layouts/AdminLayout';
import { formatDay, paymentMethodLabel, purchasePaymentStatusLabel, purchaseStatusLabel } from '../../../lib/labels';
import { formatRupiah } from '../../../lib/money';
import type { Access } from '../../../types/access';
import type { PaymentSummary, Purchase, PurchaseLineView, PurchasePaymentView } from '../../../types/purchase';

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
    payments: PurchasePaymentView[];
    /** Only a received purchase has one. */
    payment: PaymentSummary | null;
}

const PATH = '/admin/purchases';

export default function Show({
    name,
    tenant,
    access,
    purchase,
    lines,
    supplier,
    warehouse,
    creator,
    receiver,
    payments,
    payment,
}: Props) {
    const draft = purchase.status === 'draft';

    function receive() {
        if (window.confirm('Terima barang dan tambahkan ke stok? Pembelian tidak bisa diubah setelah itu.')) {
            router.post(`${PATH}/${purchase.id}/receive`);
        }
    }

    function cancelPayment(id: number) {
        const reason = window.prompt('Alasan membatalkan pembayaran ini:');

        if (reason && reason.trim() !== '') {
            router.post(`${PATH}/${purchase.id}/payments/${id}/cancel`, { reason }, { preserveScroll: true });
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

            {payment && (
                <section className="mt-6">
                    <h2 className="text-base font-semibold">Pembayaran</h2>
                    <dl className="mt-2 grid max-w-xl gap-x-6 gap-y-1 text-sm sm:grid-cols-2">
                        <div>
                            <dt className="inline text-zinc-500">Status: </dt>
                            <dd className="inline font-medium">{purchasePaymentStatusLabel[payment.status]}</dd>
                        </div>
                        <div>
                            <dt className="inline text-zinc-500">Dibayar: </dt>
                            <dd className="inline">{formatRupiah(payment.paid)}</dd>
                        </div>
                        <div>
                            <dt className="inline text-zinc-500">Sisa tagihan: </dt>
                            <dd className="inline font-medium">{formatRupiah(payment.remaining)}</dd>
                        </div>
                        {payment.overdue && (
                            <div>
                                <dd className="inline rounded bg-red-50 px-2 py-0.5 text-red-800">Lewat jatuh tempo</dd>
                            </div>
                        )}
                    </dl>

                    {payments.length > 0 && (
                        <div className="mt-3 overflow-x-auto rounded-lg border border-zinc-200 bg-white">
                            <table className="w-full text-left text-sm">
                                <thead className="border-b border-zinc-200 text-zinc-500">
                                    <tr>
                                        <th className="px-3 py-2 font-medium">Tanggal</th>
                                        <th className="px-3 py-2 font-medium">Cara bayar</th>
                                        <th className="px-3 py-2 font-medium">Catatan</th>
                                        <th className="px-3 py-2 text-right font-medium">Jumlah</th>
                                        <th className="px-3 py-2 font-medium">Status</th>
                                    </tr>
                                </thead>
                                <tbody>
                                    {payments.map((item) => (
                                        <tr key={item.id} className="border-b border-zinc-100 last:border-0">
                                            <td className="px-3 py-2 whitespace-nowrap">{formatDay(item.paid_on)}</td>
                                            <td className="px-3 py-2">
                                                {paymentMethodLabel[item.payment_method] ?? item.payment_method}
                                            </td>
                                            <td className="px-3 py-2">{item.note ?? '-'}</td>
                                            <td className="px-3 py-2 text-right whitespace-nowrap">
                                                {formatRupiah(item.amount)}
                                            </td>
                                            <td className="px-3 py-2">
                                                {item.status === 'active' ? (
                                                    <button
                                                        type="button"
                                                        onClick={() => cancelPayment(item.id)}
                                                        className="text-red-700 underline"
                                                    >
                                                        Batalkan
                                                    </button>
                                                ) : (
                                                    <span className="text-zinc-500">
                                                        Dibatalkan: {item.cancel_reason}
                                                    </span>
                                                )}
                                            </td>
                                        </tr>
                                    ))}
                                </tbody>
                            </table>
                        </div>
                    )}

                    {Number(payment.remaining) > 0 ? (
                        <PurchasePaymentForm
                            purchaseId={purchase.id}
                            remaining={payment.remaining}
                            purchasedOn={purchase.purchased_on}
                        />
                    ) : (
                        <p className="mt-3 text-sm text-zinc-600">Tagihan sudah lunas.</p>
                    )}
                </section>
            )}

            <p className="mt-4 text-sm">
                <Link href={PATH} className="underline">
                    Kembali ke daftar
                </Link>
            </p>
        </AdminLayout>
    );
}
