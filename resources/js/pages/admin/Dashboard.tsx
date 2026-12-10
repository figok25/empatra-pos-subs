import AdminLayout from '../../layouts/AdminLayout';
import type { Access } from '../../types/access';

interface Props {
    name: string;
    tenant: string;
    access: Access;
}

export default function Dashboard({ name, tenant, access }: Props) {
    return (
        <AdminLayout tenant={tenant} name={name} access={access}>
            <h1 className="text-lg font-semibold">Dashboard</h1>
            <p className="mt-2 text-sm text-zinc-600">Ringkasan penjualan dan stok akan tampil di sini.</p>
        </AdminLayout>
    );
}
