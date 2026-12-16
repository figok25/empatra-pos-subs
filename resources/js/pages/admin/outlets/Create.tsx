import OutletForm from '../../../components/OutletForm';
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
            <h1 className="text-lg font-semibold">Tambah outlet</h1>

            <OutletForm submitLabel="Simpan outlet" />
        </AdminLayout>
    );
}
