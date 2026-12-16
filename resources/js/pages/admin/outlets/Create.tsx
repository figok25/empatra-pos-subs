import OutletForm from '../../../components/OutletForm';
import AdminLayout from '../../../layouts/AdminLayout';
import type { Access } from '../../../types/access';
import type { WarehouseOption } from '../../../types/warehouse';

interface Props {
    name: string;
    tenant: string;
    access: Access;
    warehouses: WarehouseOption[];
}

export default function Create({ name, tenant, access, warehouses }: Props) {
    return (
        <AdminLayout tenant={tenant} name={name} access={access}>
            <h1 className="text-lg font-semibold">Tambah outlet</h1>

            <OutletForm warehouses={warehouses} submitLabel="Simpan outlet" />
        </AdminLayout>
    );
}
