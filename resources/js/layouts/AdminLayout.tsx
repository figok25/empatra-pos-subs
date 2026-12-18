import { Link, usePage } from '@inertiajs/react';
import FlashError from '../components/FlashError';
import type { ReactNode } from 'react';
import LogoutButton from '../components/LogoutButton';
import SubscriptionNotice from '../components/SubscriptionNotice';
import type { Access } from '../types/access';

interface Props {
    tenant: string;
    name: string;
    access?: Access;
    children: ReactNode;
}

const menu = [
    { label: 'Dashboard', href: '/admin' },
    { label: 'Kasir', href: '/kasir' },
    { label: 'Outlet', href: '/admin/outlets' },
    { label: 'Gudang', href: '/admin/warehouses' },
    { label: 'Kategori', href: '/admin/categories' },
    { label: 'Satuan', href: '/admin/units' },
    { label: 'Produk', href: '/admin/products' },
    { label: 'Supplier', href: '/admin/suppliers' },
    { label: 'Member', href: '/admin/members', feature: 'members' as const },
    { label: 'Akun kasir', href: '/admin/cashiers' },
    { label: 'Tagihan', href: '/admin/billing' },
];

export default function AdminLayout({ tenant, name, access, children }: Props) {
    const { url, props } = usePage<{ features?: { members: boolean } }>();
    const visible = menu.filter((item) => !item.feature || props.features?.[item.feature]);

    return (
        <div className="flex min-h-screen flex-col bg-zinc-50 text-zinc-800 md:flex-row">
            <aside className="border-b border-zinc-200 bg-white md:w-56 md:border-r md:border-b-0">
                <div className="px-4 py-3 text-base font-semibold">Empatra POS</div>
                <nav className="flex gap-1 overflow-x-auto px-2 pb-2 md:flex-col md:pb-0">
                    {visible.map((item) => (
                        <Link
                            key={item.href}
                            href={item.href}
                            className={`rounded-md px-3 py-2 text-sm whitespace-nowrap ${
                                url === item.href || (item.href !== '/admin' && url.startsWith(item.href))
                                    ? 'bg-zinc-900 text-white'
                                    : 'hover:bg-zinc-100'
                            }`}
                        >
                            {item.label}
                        </Link>
                    ))}
                </nav>
            </aside>

            <div className="flex min-w-0 flex-1 flex-col">
                <header className="flex items-center justify-between gap-4 border-b border-zinc-200 bg-white px-4 py-3">
                    <div className="min-w-0">
                        <div className="truncate text-sm font-semibold">{tenant}</div>
                        <div className="text-xs text-zinc-500">Admin Panel</div>
                    </div>
                    <div className="flex items-center gap-3">
                        <span className="hidden text-sm sm:inline">{name}</span>
                        <LogoutButton />
                    </div>
                </header>

                <main className="flex-1 p-4 md:p-6">
                    <FlashError />
                    {access && <SubscriptionNotice access={access} />}
                    {children}
                </main>
            </div>
        </div>
    );
}
