import CashierLayout from '../../layouts/CashierLayout';

interface Props {
    name: string;
    tenant: string;
    role: string;
}

export default function Home({ name, tenant, role }: Props) {
    return (
        <CashierLayout tenant={tenant} name={name} role={role}>
            <h1 className="text-lg font-semibold">Kasir</h1>
            <p className="mt-2 text-sm text-zinc-600">Layar penjualan akan tampil di sini.</p>
        </CashierLayout>
    );
}
