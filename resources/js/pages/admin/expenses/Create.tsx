import ExpenseForm from '../../../components/ExpenseForm';
import AdminLayout from '../../../layouts/AdminLayout';
import type { Access } from '../../../types/access';
import type { NameOption } from '../../../types/expense';

interface Props {
    name: string;
    tenant: string;
    access: Access;
    categories: NameOption[];
    outlets: NameOption[];
}

export default function Create({ name, tenant, access, categories, outlets }: Props) {
    return (
        <AdminLayout tenant={tenant} name={name} access={access}>
            <h1 className="text-lg font-semibold">Pengeluaran baru</h1>

            <ExpenseForm categories={categories} outlets={outlets} />
        </AdminLayout>
    );
}
