import SalePanel from '../../components/cashier/SalePanel';
import CashierLayout from '../../layouts/CashierLayout';
import type { OutletChoice } from '../../types/cashier';

interface Props {
    name: string;
    tenant: string;
    role: string;
    tenantId: number;
    /** The active outlets this user may sell at. */
    outlets: OutletChoice[];
    /** How many outlets are assigned, switched on or off; tells "none yet" from "all switched off". */
    assigned: number;
}

export default function Home({ name, tenant, role, tenantId, outlets, assigned }: Props) {
    return (
        <CashierLayout tenant={tenant} name={name} role={role}>
            <h1 className="text-lg font-semibold">Kasir</h1>

            {outlets.length === 0 && (
                <p className="mt-3 text-sm text-zinc-600">
                    {assigned === 0
                        ? 'Belum ditugaskan ke outlet. Hubungi admin usaha Anda.'
                        : 'Semua outlet Anda sedang tidak aktif. Hubungi admin usaha Anda.'}
                </p>
            )}

            <SalePanel tenantId={tenantId} outlets={outlets} />
        </CashierLayout>
    );
}
