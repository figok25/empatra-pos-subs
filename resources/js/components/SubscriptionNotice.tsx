import { Link } from '@inertiajs/react';
import type { Access } from '../types/access';

const date = (value: string) => new Date(value).toLocaleDateString('id-ID');

export default function SubscriptionNotice({ access }: { access: Access }) {
    let text: string;
    let tone: string;

    if (access.state === 'active' && access.trialing) {
        text = `Masa trial berakhir pada ${date(access.ends_at)}.`;
        tone = 'bg-blue-50 text-blue-800';
    } else if (access.state === 'grace') {
        text = `Langganan sudah berakhir. Masa tenggang sampai ${date(access.until)}; setelah itu transaksi kasir dihentikan.`;
        tone = 'bg-amber-50 text-amber-800';
    } else if (access.state === 'lapsed') {
        text = 'Langganan sudah berakhir. Transaksi kasir dihentikan.';
        tone = 'bg-red-50 text-red-800';
    } else {
        return null;
    }

    return (
        <p role="status" className={`mb-4 rounded-md px-3 py-2 text-sm ${tone}`}>
            {text}{' '}
            <Link href="/admin/billing/invoices/create" className="font-medium underline">
                Perpanjang atau pilih paket
            </Link>
        </p>
    );
}
