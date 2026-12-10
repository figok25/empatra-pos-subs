import LogoutButton from '../../components/LogoutButton';

interface Props {
    reason: 'suspended' | 'lapsed';
    message: string;
}

const title = { suspended: 'Akun ditangguhkan', lapsed: 'Langganan berakhir' };

export default function Blocked({ reason, message }: Props) {
    return (
        <div className="flex min-h-screen items-center justify-center bg-zinc-50 px-6 text-zinc-800">
            <main className="w-full max-w-md space-y-4 rounded-lg bg-white p-6 shadow-sm">
                <h1 className="text-lg font-semibold">{title[reason]}</h1>
                <p className="text-sm text-zinc-600">{message}</p>
                <LogoutButton />
            </main>
        </div>
    );
}
