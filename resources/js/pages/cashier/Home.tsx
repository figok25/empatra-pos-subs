import CashierLayout from '../../layouts/CashierLayout';
import type { OutletChoice } from '../../types/cashier';

interface Props {
    name: string;
    tenant: string;
    role: string;
    /** The active outlets this user may sell at. */
    outlets: OutletChoice[];
    /** How many outlets are assigned, switched on or off; tells "none yet" from "all switched off". */
    assigned: number;
}

export default function Home({ name, tenant, role, outlets, assigned }: Props) {
    return (
        <CashierLayout tenant={tenant} name={name} role={role}>
            <h1 className="text-lg font-semibold">Kasir</h1>

            <section className="mt-3">
                <h2 className="text-sm font-medium">Outlet Anda</h2>
                {outlets.length > 0 ? (
                    <ul className="mt-1 list-disc pl-5 text-sm">
                        {outlets.map((outlet) => (
                            <li key={outlet.id}>
                                {outlet.name} ({outlet.code})
                            </li>
                        ))}
                    </ul>
                ) : (
                    <p className="mt-1 text-sm text-zinc-600">
                        {assigned === 0
                            ? 'Belum ditugaskan ke outlet. Hubungi admin usaha Anda.'
                            : 'Semua outlet Anda sedang tidak aktif. Hubungi admin usaha Anda.'}
                    </p>
                )}
            </section>

            <p className="mt-4 text-sm text-zinc-600">Layar penjualan akan tampil di sini.</p>
        </CashierLayout>
    );
}
