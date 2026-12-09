import { Form, Link } from '@inertiajs/react';
import PlatformLayout from '../../../layouts/PlatformLayout';

interface Props {
    name: string;
}

const fields = [
    { name: 'name', label: 'Nama usaha', type: 'text', autoComplete: 'off' },
    {
        name: 'slug',
        label: 'Kode tenant',
        type: 'text',
        autoComplete: 'off',
        hint: 'Huruf kecil, angka, dan tanda hubung. Contoh: toko-maju',
    },
    { name: 'admin_name', label: 'Nama admin', type: 'text', autoComplete: 'off' },
    { name: 'admin_email', label: 'Email admin', type: 'email', autoComplete: 'off' },
    { name: 'admin_password', label: 'Password admin', type: 'password', autoComplete: 'new-password' },
    {
        name: 'admin_password_confirmation',
        label: 'Ulangi password admin',
        type: 'password',
        autoComplete: 'new-password',
    },
];

export default function Create({ name }: Props) {
    return (
        <PlatformLayout name={name}>
            <h1 className="text-lg font-semibold">Tambah tenant</h1>

            <Form
                action="/platform/tenants"
                method="post"
                className="mt-4 w-full max-w-md space-y-4 rounded-lg bg-white p-6 shadow-sm"
            >
                {({ errors, processing }) => (
                    <>
                        {fields.map((field) => (
                            <div key={field.name} className="space-y-1">
                                <label htmlFor={field.name} className="text-sm font-medium">
                                    {field.label}
                                </label>
                                <input
                                    id={field.name}
                                    name={field.name}
                                    type={field.type}
                                    autoComplete={field.autoComplete}
                                    required
                                    className="w-full rounded-md border border-zinc-300 px-3 py-2 text-sm"
                                />
                                {field.hint && <p className="text-xs text-zinc-500">{field.hint}</p>}
                                {errors[field.name] && <p className="text-sm text-red-600">{errors[field.name]}</p>}
                            </div>
                        ))}

                        <div className="flex items-center gap-3">
                            <button
                                type="submit"
                                disabled={processing}
                                className="rounded-md bg-zinc-900 px-3 py-2 text-sm font-medium text-white disabled:opacity-50"
                            >
                                Simpan tenant
                            </button>
                            <Link href="/platform" className="text-sm text-zinc-600">
                                Batal
                            </Link>
                        </div>
                    </>
                )}
            </Form>
        </PlatformLayout>
    );
}
