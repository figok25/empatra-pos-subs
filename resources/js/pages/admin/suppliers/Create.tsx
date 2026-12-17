import SupplierForm from '../../../components/SupplierForm';
import AdminLayout from '../../../layouts/AdminLayout';
import type { Access } from '../../../types/access';

interface Props {
    name: string;
    tenant: string;
    access: Access;
}

export default function Create({ name, tenant, access }: Props) {
    return (
        <AdminLayout tenant={tenant} name={name} access={access}>
            <h1 className="text-lg font-semibold">Tambah supplier</h1>

            <SupplierForm submitLabel="Simpan supplier" />
        </AdminLayout>
    );
}
