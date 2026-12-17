import SupplierForm from '../../../components/SupplierForm';
import AdminLayout from '../../../layouts/AdminLayout';
import type { Access } from '../../../types/access';
import type { Supplier } from '../../../types/supplier';

interface Props {
    name: string;
    tenant: string;
    access: Access;
    supplier: Supplier;
}

export default function Edit({ name, tenant, access, supplier }: Props) {
    return (
        <AdminLayout tenant={tenant} name={name} access={access}>
            <h1 className="text-lg font-semibold">Ubah supplier {supplier.name}</h1>

            <SupplierForm supplier={supplier} submitLabel="Simpan perubahan" />
        </AdminLayout>
    );
}
