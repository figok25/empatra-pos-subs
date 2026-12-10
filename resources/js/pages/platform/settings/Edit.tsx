import { useForm } from '@inertiajs/react';
import type { FormEvent } from 'react';
import PlatformLayout from '../../../layouts/PlatformLayout';
import type { PlatformSettings } from '../../../types/settings';

interface Props {
    name: string;
    status?: string | null;
    settings: PlatformSettings | null;
}

const fields = [
    { name: 'bank_name', label: 'Nama bank' },
    { name: 'bank_account_number', label: 'Nomor rekening' },
    { name: 'bank_account_holder', label: 'Atas nama' },
] as const;

export default function Edit({ name, status, settings }: Props) {
    const form = useForm({
        bank_name: settings?.bank_name ?? '',
        bank_account_number: settings?.bank_account_number ?? '',
        bank_account_holder: settings?.bank_account_holder ?? '',
        payment_notes: settings?.payment_notes ?? '',
    });

    function submit(event: FormEvent) {
        event.preventDefault();
        form.put('/platform/settings');
    }

    const inputClass = 'w-full rounded-md border border-zinc-300 px-3 py-2 text-sm';

    return (
        <PlatformLayout name={name}>
            {status && (
                <p role="status" className="mb-4 rounded-md bg-green-50 px-3 py-2 text-sm text-green-800">
                    {status}
                </p>
            )}

            <h1 className="text-lg font-semibold">Pengaturan platform</h1>
            <p className="mt-1 text-sm text-zinc-600">
                Rekening tujuan transfer yang tampil di setiap invoice baru. Invoice yang sudah terbit tidak berubah.
            </p>

            <form onSubmit={submit} className="mt-4 w-full max-w-md space-y-4 rounded-lg bg-white p-6 shadow-sm">
                {fields.map((field) => (
                    <div key={field.name} className="space-y-1">
                        <label htmlFor={field.name} className="text-sm font-medium">
                            {field.label}
                        </label>
                        <input
                            id={field.name}
                            value={form.data[field.name]}
                            onChange={(event) => form.setData(field.name, event.target.value)}
                            autoComplete="off"
                            className={inputClass}
                        />
                        {form.errors[field.name] && <p className="text-sm text-red-600">{form.errors[field.name]}</p>}
                    </div>
                ))}

                <div className="space-y-1">
                    <label htmlFor="payment_notes" className="text-sm font-medium">
                        Catatan pembayaran (opsional)
                    </label>
                    <textarea
                        id="payment_notes"
                        rows={3}
                        value={form.data.payment_notes}
                        onChange={(event) => form.setData('payment_notes', event.target.value)}
                        className={inputClass}
                    />
                    {form.errors.payment_notes && <p className="text-sm text-red-600">{form.errors.payment_notes}</p>}
                </div>

                <button
                    type="submit"
                    disabled={form.processing}
                    className="rounded-md bg-zinc-900 px-3 py-2 text-sm font-medium text-white disabled:opacity-50"
                >
                    Simpan pengaturan
                </button>
            </form>
        </PlatformLayout>
    );
}
