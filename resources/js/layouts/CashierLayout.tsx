import { Link } from '@inertiajs/react';
import FlashError from '../components/FlashError';
import type { ReactNode } from 'react';
import LogoutButton from '../components/LogoutButton';

interface Props {
    tenant: string;
    name: string;
    role: string;
    children: ReactNode;
}

export default function CashierLayout({ tenant, name, role, children }: Props) {
    return (
        <div className="flex min-h-screen flex-col bg-zinc-50 text-zinc-800">
            <header className="flex items-center justify-between gap-4 border-b border-zinc-200 bg-white px-4 py-3">
                <div className="min-w-0">
                    <div className="truncate text-sm font-semibold">{tenant}</div>
                    <div className="text-xs text-zinc-500">Kasir: {name}</div>
                </div>
                <div className="flex items-center gap-3">
                    {role === 'tenant_admin' && (
                        <Link href="/admin" className="rounded-md px-3 py-2 text-sm hover:bg-zinc-100">
                            Panel Admin
                        </Link>
                    )}
                    <LogoutButton />
                </div>
            </header>

            <main className="mx-auto w-full max-w-screen-2xl flex-1 p-4">
                <FlashError />
                {children}
            </main>
        </div>
    );
}
