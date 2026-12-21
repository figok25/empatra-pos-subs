import { Link } from '@inertiajs/react';
import Pagination from '../../../components/Pagination';
import StatusNotice from '../../../components/StatusNotice';
import AdminLayout from '../../../layouts/AdminLayout';
import { expenseStatusLabel, formatDay, paymentMethodLabel } from '../../../lib/labels';
import { listUrl } from '../../../lib/listUrl';
import { formatRupiah } from '../../../lib/money';
import type { Access } from '../../../types/access';
import type { Expense } from '../../../types/expense';
import type { PageOf } from '../../../types/list';

interface Props {
    name: string;
    tenant: string;
    access: Access;
    expenses: PageOf<Expense>;
    categories: Record<string, string>;
    outlets: Record<string, string>;
}

const PATH = '/admin/expenses';

export default function Index({ name, tenant, access, expenses, categories, outlets }: Props) {
    return (
        <AdminLayout tenant={tenant} name={name} access={access}>
            <StatusNotice />
            <div className="flex flex-wrap items-center justify-between gap-3">
                <div>
                    <h1 className="text-lg font-semibold">Pengeluaran</h1>
                    <p className="mt-1 text-sm text-zinc-600">
                        Biaya usaha seperti listrik, sewa, dan transportasi. Pengeluaran langsung berlaku dan tidak bisa
                        diubah.
                    </p>
                </div>
                <Link
                    href={`${PATH}/create`}
                    className="rounded-md bg-zinc-900 px-3 py-2 text-sm font-medium text-white"
                >
                    Pengeluaran baru
                </Link>
            </div>

            {expenses.data.length === 0 ? (
                <p className="mt-4 text-sm text-zinc-600">Belum ada pengeluaran.</p>
            ) : (
                <div className="mt-4 overflow-x-auto rounded-lg border border-zinc-200 bg-white">
                    <table className="w-full text-left text-sm">
                        <thead className="border-b border-zinc-200 text-zinc-500">
                            <tr>
                                <th className="px-3 py-2 font-medium">Nomor</th>
                                <th className="px-3 py-2 font-medium">Tanggal</th>
                                <th className="px-3 py-2 font-medium">Kategori</th>
                                <th className="px-3 py-2 font-medium">Keterangan</th>
                                <th className="px-3 py-2 font-medium">Outlet</th>
                                <th className="px-3 py-2 font-medium">Cara bayar</th>
                                <th className="px-3 py-2 text-right font-medium">Jumlah</th>
                                <th className="px-3 py-2 font-medium">Status</th>
                            </tr>
                        </thead>
                        <tbody>
                            {expenses.data.map((expense) => (
                                <tr key={expense.id} className="border-b border-zinc-100 last:border-0">
                                    <td className="px-3 py-2 whitespace-nowrap">
                                        <Link href={`${PATH}/${expense.id}`} className="font-medium underline">
                                            {expense.number}
                                        </Link>
                                    </td>
                                    <td className="px-3 py-2 whitespace-nowrap">{formatDay(expense.spent_on)}</td>
                                    <td className="px-3 py-2">{categories[expense.category_id] ?? '-'}</td>
                                    <td className="px-3 py-2">{expense.description}</td>
                                    <td className="px-3 py-2">
                                        {expense.outlet_id ? (outlets[expense.outlet_id] ?? '-') : 'Pusat'}
                                    </td>
                                    <td className="px-3 py-2">
                                        {paymentMethodLabel[expense.payment_method] ?? expense.payment_method}
                                    </td>
                                    <td className="px-3 py-2 text-right whitespace-nowrap">
                                        {formatRupiah(expense.amount)}
                                    </td>
                                    <td className="px-3 py-2">
                                        {expenseStatusLabel[expense.status] ?? expense.status}
                                    </td>
                                </tr>
                            ))}
                        </tbody>
                    </table>
                </div>
            )}

            <Pagination page={expenses} noun="pengeluaran" hrefFor={(page) => listUrl(PATH, {}, page)} />
        </AdminLayout>
    );
}
