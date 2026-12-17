import CategoryForm from '../../../components/CategoryForm';
import AdminLayout from '../../../layouts/AdminLayout';
import type { Access } from '../../../types/access';
import type { Category } from '../../../types/category';

interface Props {
    name: string;
    tenant: string;
    access: Access;
    category: Category;
}

export default function Edit({ name, tenant, access, category }: Props) {
    return (
        <AdminLayout tenant={tenant} name={name} access={access}>
            <h1 className="text-lg font-semibold">Ubah kategori {category.name}</h1>

            <CategoryForm category={category} submitLabel="Simpan perubahan" />
        </AdminLayout>
    );
}
