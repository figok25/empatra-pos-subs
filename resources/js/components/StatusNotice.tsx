import { usePage } from '@inertiajs/react';

/** The confirmation the server sets after a form went through ("Outlet berhasil dibuat."). */
export default function StatusNotice() {
    const { status } = usePage<{ status?: string | null }>().props;

    if (!status) {
        return null;
    }

    return (
        <p role="status" className="mb-4 rounded-md bg-green-50 px-3 py-2 text-sm text-green-800">
            {status}
        </p>
    );
}
