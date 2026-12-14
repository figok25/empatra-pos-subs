import { usePage } from '@inertiajs/react';

/** The reason an action was refused, sent back by the server after a form was submitted (409 or 422). */
export default function FlashError() {
    const { flashError } = usePage<{ flashError?: string | null }>().props;

    if (!flashError) {
        return null;
    }

    return (
        <p role="alert" className="mb-4 rounded-md bg-red-50 px-3 py-2 text-sm text-red-800">
            {flashError}
        </p>
    );
}
