import LogoutButton from '../components/LogoutButton';

interface Props {
    name: string;
}

export default function Dashboard({ name }: Props) {
    return (
        <div className="flex min-h-screen flex-col items-center justify-center gap-4 bg-zinc-50 px-6 text-zinc-800">
            <h1 className="text-lg font-semibold">Halo, {name}</h1>

            <LogoutButton />
        </div>
    );
}
