import { Link, usePage } from '@inertiajs/react';
import { useState } from 'react';
import FlashError from '../components/FlashError';
import type { ReactNode } from 'react';
import LogoutButton from '../components/LogoutButton';
import SubscriptionNotice from '../components/SubscriptionNotice';
import type { Access } from '../types/access';
import { dashboard, isActive, menuGroups, type MenuItem } from './adminMenu';

interface Props {
    tenant: string;
    name: string;
    access?: Access;
    children: ReactNode;
}

export default function AdminLayout({ tenant, name, access, children }: Props) {
    const { url, props } = usePage<{ features?: { members: boolean } }>();
    const shown = (item: MenuItem) => !item.feature || props.features?.[item.feature];
    const groups = menuGroups
        .map((group) => ({ ...group, items: group.items.filter(shown) }))
        .filter((group) => group.items.length > 0);

    // On a narrow screen a group folds; the one holding the current page starts open. From `md` up every group
    // is always shown.
    const [open, setOpen] = useState<Set<string>>(
        () =>
            new Set(
                groups.filter((group) => group.items.some((item) => isActive(url, item))).map((group) => group.label),
            ),
    );
    const toggle = (label: string) =>
        setOpen((current) => {
            const next = new Set(current);
            if (!next.delete(label)) next.add(label);
            return next;
        });

    const link = (item: MenuItem) => (
        <Link
            key={item.href}
            href={item.href}
            className={`rounded-md px-3 py-2 text-sm whitespace-nowrap ${
                isActive(url, item) ? 'bg-zinc-900 text-white' : 'hover:bg-zinc-100'
            }`}
        >
            {item.label}
        </Link>
    );

    return (
        <div className="flex min-h-screen flex-col bg-zinc-50 text-zinc-800 md:flex-row">
            <aside className="border-b border-zinc-200 bg-white md:w-56 md:border-r md:border-b-0">
                <div className="px-4 py-3 text-base font-semibold">Empatra POS</div>
                <nav className="flex flex-col gap-1 px-2 pb-2">
                    {link(dashboard)}
                    {groups.map((group) => (
                        <div key={group.label} className="flex flex-col gap-1">
                            <button
                                type="button"
                                onClick={() => toggle(group.label)}
                                aria-expanded={open.has(group.label)}
                                className="flex items-center justify-between px-3 pt-2 text-xs font-semibold tracking-wide text-zinc-500 uppercase md:cursor-default"
                            >
                                {group.label}
                                <span aria-hidden className="md:hidden">
                                    {open.has(group.label) ? '−' : '+'}
                                </span>
                            </button>
                            <div className={`${open.has(group.label) ? 'flex' : 'hidden'} flex-col gap-1 md:flex`}>
                                {group.items.map(link)}
                            </div>
                        </div>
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
