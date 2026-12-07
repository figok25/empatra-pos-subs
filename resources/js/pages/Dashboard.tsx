import { Form } from '@inertiajs/react';

interface Props {
    name: string;
}

export default function Dashboard({ name }: Props) {
    return (
        <div className="flex min-h-screen flex-col items-center justify-center gap-4 bg-zinc-50 px-6 text-zinc-800">
            <h1 className="text-lg font-semibold">Halo, {name}</h1>

            <Form action="/logout" method="post">
                {({ processing }) => (
                    <button
                        type="submit"
                        disabled={processing}
                        className="rounded-md border border-zinc-300 px-3 py-2 text-sm disabled:opacity-50"
                    >
                        Keluar
                    </button>
                )}
            </Form>
        </div>
    );
}
