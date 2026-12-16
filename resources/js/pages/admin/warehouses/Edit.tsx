import WarehouseForm from '../../../components/WarehouseForm';
import AdminLayout from '../../../layouts/AdminLayout';
import type { Access } from '../../../types/access';
import type { Warehouse } from '../../../types/warehouse';

interface Props {
    name: string;
    tenant: string;
    access: Access;
    warehouse: Warehouse;
}

export default function Edit({ name, tenant, access, warehouse }: Props) {
    return (
        <AdminLayout tenant={tenant} name={name} access={access}>
            <h1 className="text-lg font-semibold">Ubah gudang {warehouse.name}</h1>

            <WarehouseForm warehouse={warehouse} submitLabel="Simpan perubahan" />
        </AdminLayout>
    );
}
