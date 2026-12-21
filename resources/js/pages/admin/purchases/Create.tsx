import FlashError from '../../../components/FlashError';
import PurchaseForm from '../../../components/PurchaseForm';
import AdminLayout from '../../../layouts/AdminLayout';
import type { Access } from '../../../types/access';
import type { NameOption } from '../../../types/expense';
import type { PurchaseProductMatch } from '../../../types/purchase';

interface Props {
    name: string;
    tenant: string;
    access: Access;
    suppliers: NameOption[];
    warehouses: NameOption[];
    matches: PurchaseProductMatch[];
}

export default function Create({ name, tenant, access, suppliers, warehouses, matches }: Props) {
    return (
        <AdminLayout tenant={tenant} name={name} access={access}>
            <h1 className="text-lg font-semibold">Pembelian baru</h1>
            <FlashError />

            <PurchaseForm suppliers={suppliers} warehouses={warehouses} matches={matches} />
        </AdminLayout>
    );
}
