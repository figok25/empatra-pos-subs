import { Link, usePage } from '@inertiajs/react';

interface Props {
    error: {
        status: number;
        message: string;
    };
}

const title: Record<number, string> = {
    401: 'Perlu masuk',
    402: 'Langganan diperlukan',
    403: 'Akses ditolak',
    404: 'Halaman tidak ditemukan',
    405: 'Aksi tidak didukung',
    409: 'Aksi tidak bisa dilakukan',
    419: 'Halaman kedaluwarsa',
    422: 'Data tidak bisa diproses',
    429: 'Terlalu banyak permintaan',
    500: 'Terjadi kesalahan di server',
    503: 'Layanan sedang tidak tersedia',
};

const explanation: Record<number, string> = {
    401: 'Masuk dulu untuk membuka halaman ini.',
    402: 'Langganan tenant ini perlu diperpanjang.',
    403: 'Anda tidak punya hak untuk membuka halaman ini.',
    404: 'Halaman yang Anda cari tidak ada atau sudah dipindahkan.',
    405: 'Aksi ini tidak didukung oleh halaman tersebut.',
    409: 'Keadaan datanya sudah berubah. Muat ulang halaman lalu coba lagi.',
    419: 'Sesi Anda sudah habis. Muat ulang halaman lalu coba lagi.',
    422: 'Data yang dikirim tidak bisa diproses.',
    429: 'Terlalu banyak permintaan. Tunggu sebentar lalu coba lagi.',
    500: 'Ada masalah di server kami. Coba lagi sebentar lagi.',
    503: 'Layanan sedang dalam perbaikan. Coba lagi sebentar lagi.',
};

/** The framework's English reason phrases: when the message is only one of these, we show our own sentence. */
const reasonPhrases = new Set([
    'Unauthorized',
    'Payment Required',
    'Forbidden',
    'Not Found',
    'Method Not Allowed',
    'Conflict',
    'Page Expired',
    'Unprocessable Content',
    'Unprocessable Entity',
    'Too Many Requests',
    'Server Error',
    'Internal Server Error',
    'Service Unavailable',
]);

/** The message of a 403 that closes a page because the plan lacks a feature (`feature_gate.rs`). */
const isPlanFeatureBlock = (status: number, message: string) =>
    status === 403 && message.startsWith('Fitur ') && message.includes('paket Anda');

export default function Error({ error }: Props) {
    const { role } = usePage<{ role?: string | null }>().props;
    const heading = title[error.status] ?? 'Terjadi kesalahan';
    const text = reasonPhrases.has(error.message)
        ? (explanation[error.status] ?? 'Terjadi kesalahan. Coba lagi sebentar lagi.')
        : error.message;

    return (
        <div className="flex min-h-screen items-center justify-center bg-zinc-50 px-6 text-zinc-800">
            <main className="w-full max-w-md space-y-4 rounded-lg bg-white p-6 shadow-sm">
                <p className="text-sm text-zinc-500">Kode {error.status}</p>
                <h1 className="text-lg font-semibold">{heading}</h1>
                <p className="text-sm text-zinc-600">{text}</p>
                {isPlanFeatureBlock(error.status, error.message) &&
                    (role === 'tenant_admin' ? (
                        <Link
                            href="/admin/billing"
                            className="inline-block rounded-md bg-zinc-900 px-3 py-2 text-sm text-white"
                        >
                            Lihat paket
                        </Link>
                    ) : role === 'cashier' ? (
                        <p className="text-sm text-zinc-600">Hubungi admin usaha Anda.</p>
                    ) : null)}
                <div className="flex gap-3 text-sm">
                    <button type="button" onClick={() => window.history.back()} className="underline">
                        Kembali
                    </button>
                    <Link href="/" className="underline">
                        Ke beranda
                    </Link>
                </div>
            </main>
        </div>
    );
}
