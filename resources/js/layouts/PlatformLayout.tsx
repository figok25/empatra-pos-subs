import type { ReactNode } from 'react';
import LogoutButton from '../components/LogoutButton';

interface Props {
    name: string;
    children: ReactNode;
}

export default function PlatformLayout({ name, children }: Props) {
    return (
        <div className="flex min-h-screen flex-col bg-zinc-50 text-zinc-800">
            <header className="flex items-center justify-between gap-4 border-b border-zinc-200 bg-white px-4 py-3">
                <div>
                    <div className="text-sm font-semibold">Empatra POS</div>
                    <div className="text-xs text-zinc-500">Platform</div>
                </div>
                <div className="flex items-center gap-3">
                    <span className="hidden text-sm sm:inline">{name}</span>
                    <LogoutButton />
                </div>
            </header>

            <main className="mx-auto w-full max-w-5xl flex-1 p-4 md:p-6">{children}</main>
        </div>
    );
}
