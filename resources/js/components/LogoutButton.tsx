import { Form } from '@inertiajs/react';

export default function LogoutButton() {
    return (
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
    );
}
