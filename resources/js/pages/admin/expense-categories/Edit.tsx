import ExpenseCategoryForm from '../../../components/ExpenseCategoryForm';
import AdminLayout from '../../../layouts/AdminLayout';
import type { Access } from '../../../types/access';
import type { ExpenseCategory } from '../../../types/expense';

interface Props {
    name: string;
    tenant: string;
    access: Access;
    category: ExpenseCategory;
}

export default function Edit({ name, tenant, access, category }: Props) {
    return (
        <AdminLayout tenant={tenant} name={name} access={access}>
            <h1 className="text-lg font-semibold">Ubah kategori {category.name}</h1>

            <ExpenseCategoryForm category={category} submitLabel="Simpan perubahan" />
        </AdminLayout>
    );
}
