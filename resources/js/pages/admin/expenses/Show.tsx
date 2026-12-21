import { Link } from '@inertiajs/react';
import StatusNotice from '../../../components/StatusNotice';
import AdminLayout from '../../../layouts/AdminLayout';
import { expenseStatusLabel, formatDay, paymentMethodLabel } from '../../../lib/labels';
import { formatRupiah } from '../../../lib/money';
import type { Access } from '../../../types/access';
import type { Expense } from '../../../types/expense';

interface Props {
    name: string;
    tenant: string;
    access: Access;
    expense: Expense;
    category: string | null;
    outlet: string | null;
    creator: string | null;
}

export default function Show({ name, tenant, access, expense, category, outlet, creator }: Props) {
    return (
        <AdminLayout tenant={tenant} name={name} access={access}>
            <StatusNotice />
            <h1 className="text-lg font-semibold">{expense.number}</h1>
            <dl className="mt-2 grid gap-x-6 gap-y-1 text-sm sm:grid-cols-2">
                <div>
                    <dt className="inline text-zinc-500">Tanggal: </dt>
                    <dd className="inline">{formatDay(expense.spent_on)}</dd>
                </div>
                <div>
                    <dt className="inline text-zinc-500">Status: </dt>
                    <dd className="inline">{expenseStatusLabel[expense.status] ?? expense.status}</dd>
                </div>
                <div>
                    <dt className="inline text-zinc-500">Kategori: </dt>
                    <dd className="inline">{category ?? '-'}</dd>
                </div>
                <div>
                    <dt className="inline text-zinc-500">Outlet: </dt>
                    <dd className="inline">{outlet ?? 'Pusat (semua outlet)'}</dd>
                </div>
                <div>
                    <dt className="inline text-zinc-500">Jumlah: </dt>
                    <dd className="inline font-medium">{formatRupiah(expense.amount)}</dd>
                </div>
                <div>
                    <dt className="inline text-zinc-500">Cara bayar: </dt>
                    <dd className="inline">{paymentMethodLabel[expense.payment_method] ?? expense.payment_method}</dd>
                </div>
                <div>
                    <dt className="inline text-zinc-500">Dibuat oleh: </dt>
                    <dd className="inline">{creator ?? '-'}</dd>
                </div>
                <div className="sm:col-span-2">
                    <dt className="inline text-zinc-500">Keterangan: </dt>
                    <dd className="inline">{expense.description}</dd>
                </div>
            </dl>

            <p className="mt-4 text-sm">
                <Link href="/admin/expenses" className="underline">
                    Kembali ke daftar
                </Link>
            </p>
        </AdminLayout>
    );
}
