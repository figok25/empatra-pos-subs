import { Link } from '@inertiajs/react';
import CashierForm from '../../../components/CashierForm';
import AdminLayout from '../../../layouts/AdminLayout';
import type { Access } from '../../../types/access';
import type { AssignedOutlet, Cashier, OutletChoice } from '../../../types/cashier';

interface Props {
    name: string;
    tenant: string;
    access: Access;
    cashier: Cashier;
    outlets: OutletChoice[];
    selected: number[];
    /** Assigned outlets that are switched off; they stay assigned and come back when the outlet is switched on. */
    paused: AssignedOutlet[];
}

export default function Edit({ name, tenant, access, cashier, outlets, selected, paused }: Props) {
    return (
        <AdminLayout tenant={tenant} name={name} access={access}>
            <h1 className="text-lg font-semibold">Ubah kasir {cashier.name}</h1>

            <CashierForm cashier={cashier} outlets={outlets} selected={selected} submitLabel="Simpan perubahan" />

            {paused.length > 0 && (
                <p className="mt-3 max-w-md text-sm text-zinc-600">
                    Outlet tidak aktif yang tetap tercatat untuk kasir ini:{' '}
                    {paused.map((outlet) => outlet.name).join(', ')}. Kasir bisa berjualan di sana lagi setelah
                    outletnya diaktifkan.
                </p>
            )}

            <p className="mt-3 text-sm">
                <Link href={`/admin/cashiers/${cashier.id}/password`} className="underline">
                    Ganti kata sandi kasir ini
                </Link>
            </p>
        </AdminLayout>
    );
}
