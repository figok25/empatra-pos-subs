import { Link, usePage } from '@inertiajs/react';
import FlashError from '../components/FlashError';
import type { ReactNode } from 'react';
import LogoutButton from '../components/LogoutButton';

interface Props {
    name: string;
    children: ReactNode;
}

const menu = [
    { label: 'Tenant', href: '/platform' },
    { label: 'Paket', href: '/platform/plans' },
    { label: 'Invoice', href: '/platform/invoices' },
    { label: 'Pembayaran', href: '/platform/payments' },
    { label: 'Aktivitas', href: '/platform/activity' },
    { label: 'Pengaturan', href: '/platform/settings' },
];

export default function PlatformLayout({ name, children }: Props) {
    const { url } = usePage();

    return (
        <div className="flex min-h-screen flex-col bg-zinc-50 text-zinc-800">
            <header className="flex items-center justify-between gap-4 border-b border-zinc-200 bg-white px-4 py-3">
                <div>
                    <div className="text-sm font-semibold">Empatra POS</div>
                    <div className="text-xs text-zinc-500">Platform</div>
                </div>
                <nav className="flex flex-1 gap-1">
                    {menu.map((item) => (
                        <Link
                            key={item.href}
                            href={item.href}
                            className={`rounded-md px-3 py-2 text-sm ${
                                url === item.href || (item.href !== '/platform' && url.startsWith(item.href))
                                    ? 'bg-zinc-900 text-white'
                                    : 'hover:bg-zinc-100'
                            }`}
                        >
                            {item.label}
                        </Link>
                    ))}
                </nav>
                <div className="flex items-center gap-3">
                    <span className="hidden text-sm sm:inline">{name}</span>
                    <LogoutButton />
                </div>
            </header>

            <main className="mx-auto w-full max-w-5xl flex-1 p-4 md:p-6">
                <FlashError />
                {children}
            </main>
        </div>
    );
}
