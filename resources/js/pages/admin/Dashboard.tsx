import AdminLayout from '../../layouts/AdminLayout';

interface Props {
    name: string;
    tenant: string;
}

export default function Dashboard({ name, tenant }: Props) {
    return (
        <AdminLayout tenant={tenant} name={name}>
            <h1 className="text-lg font-semibold">Dashboard</h1>
            <p className="mt-2 text-sm text-zinc-600">Ringkasan penjualan dan stok akan tampil di sini.</p>
        </AdminLayout>
    );
}
