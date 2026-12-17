import UnitForm from '../../../components/UnitForm';
import AdminLayout from '../../../layouts/AdminLayout';
import type { Access } from '../../../types/access';
import type { Unit } from '../../../types/unit';

interface Props {
    name: string;
    tenant: string;
    access: Access;
    unit: Unit;
}

export default function Edit({ name, tenant, access, unit }: Props) {
    return (
        <AdminLayout tenant={tenant} name={name} access={access}>
            <h1 className="text-lg font-semibold">Ubah satuan {unit.name}</h1>

            <UnitForm unit={unit} submitLabel="Simpan perubahan" />
        </AdminLayout>
    );
}
