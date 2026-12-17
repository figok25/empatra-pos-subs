import ProductForm from '../../../components/ProductForm';
import AdminLayout from '../../../layouts/AdminLayout';
import type { Access } from '../../../types/access';
import type { CategoryOption, UnitOption } from '../../../types/product';

interface Props {
    name: string;
    tenant: string;
    access: Access;
    categories: CategoryOption[];
    units: UnitOption[];
}

export default function Create({ name, tenant, access, categories, units }: Props) {
    return (
        <AdminLayout tenant={tenant} name={name} access={access}>
            <h1 className="text-lg font-semibold">Tambah produk</h1>

            <ProductForm categories={categories} units={units} submitLabel="Simpan produk" />
        </AdminLayout>
    );
}
