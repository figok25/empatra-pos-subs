import OutletForm from '../../../components/OutletForm';
import AdminLayout from '../../../layouts/AdminLayout';
import type { Access } from '../../../types/access';
import type { Outlet } from '../../../types/outlet';

interface Props {
    name: string;
    tenant: string;
    access: Access;
    outlet: Outlet;
}

export default function Edit({ name, tenant, access, outlet }: Props) {
    return (
        <AdminLayout tenant={tenant} name={name} access={access}>
            <h1 className="text-lg font-semibold">Ubah outlet {outlet.name}</h1>

            <OutletForm outlet={outlet} submitLabel="Simpan perubahan" />
        </AdminLayout>
    );
}
