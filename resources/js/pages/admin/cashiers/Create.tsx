import CashierForm from '../../../components/CashierForm';
import AdminLayout from '../../../layouts/AdminLayout';
import type { Access } from '../../../types/access';
import type { OutletChoice } from '../../../types/cashier';

interface Props {
    name: string;
    tenant: string;
    access: Access;
    outlets: OutletChoice[];
}

export default function Create({ name, tenant, access, outlets }: Props) {
    return (
        <AdminLayout tenant={tenant} name={name} access={access}>
            <h1 className="text-lg font-semibold">Tambah kasir</h1>

            <CashierForm outlets={outlets} submitLabel="Simpan kasir" />
        </AdminLayout>
    );
}
