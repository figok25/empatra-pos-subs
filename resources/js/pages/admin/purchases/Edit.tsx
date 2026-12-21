import FlashError from '../../../components/FlashError';
import PurchaseForm from '../../../components/PurchaseForm';
import AdminLayout from '../../../layouts/AdminLayout';
import type { Access } from '../../../types/access';
import type { NameOption } from '../../../types/expense';
import type { Purchase, PurchaseLineView, PurchaseProductMatch } from '../../../types/purchase';

interface Props {
    name: string;
    tenant: string;
    access: Access;
    purchase: Purchase;
    lines: PurchaseLineView[];
    suppliers: NameOption[];
    warehouses: NameOption[];
    matches: PurchaseProductMatch[];
}

export default function Edit({ name, tenant, access, purchase, lines, suppliers, warehouses, matches }: Props) {
    return (
        <AdminLayout tenant={tenant} name={name} access={access}>
            <h1 className="text-lg font-semibold">Ubah draf pembelian #{purchase.id}</h1>
            <FlashError />

            <PurchaseForm
                purchase={purchase}
                lines={lines}
                suppliers={suppliers}
                warehouses={warehouses}
                matches={matches}
            />
        </AdminLayout>
    );
}
