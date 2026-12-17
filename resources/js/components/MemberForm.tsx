import { Link, useForm } from '@inertiajs/react';
import type { FormEvent } from 'react';
import type { Member } from '../types/member';

interface Props {
    /** Present when editing. */
    member?: Member;
    submitLabel: string;
}

const inputClass = 'w-full rounded-md border border-zinc-300 px-3 py-2 text-sm';

/** Today's date in Jakarta as the date box wants it ("2026-12-17"), whatever the time zone of the browser. */
const todayInJakarta = () => new Date().toLocaleDateString('en-CA', { timeZone: 'Asia/Jakarta' });

export default function MemberForm({ member, submitLabel }: Props) {
    const form = useForm({
        code: member?.code ?? '',
        name: member?.name ?? '',
        phone: member?.phone ?? '',
        email: member?.email ?? '',
        address: member?.address ?? '',
        joined_on: member?.joined_on ?? todayInJakarta(),
        notes: member?.notes ?? '',
    });

    function submit(event: FormEvent) {
        event.preventDefault();

        if (member) {
            form.put(`/admin/members/${member.id}`);
        } else {
            form.post('/admin/members');
        }
    }

    return (
        <form onSubmit={submit} noValidate className="mt-4 w-full max-w-xl space-y-4 rounded-lg bg-white p-6 shadow-sm">
            <div className="space-y-1">
                <label htmlFor="code" className="text-sm font-medium">
                    Kode member
                </label>
                <input
                    id="code"
                    value={form.data.code}
                    onChange={(event) => form.setData('code', event.target.value.toUpperCase())}
                    placeholder={member ? undefined : 'Otomatis, misalnya MBR-000001'}
                    autoComplete="off"
                    className={inputClass}
                />
                <p className="text-xs text-zinc-500">
                    {member
                        ? 'Boleh diubah, tidak boleh sama dengan member lain.'
                        : 'Kosongkan agar dibuatkan otomatis.'}
                </p>
                {form.errors.code && <p className="text-sm text-red-600">{form.errors.code}</p>}
            </div>

            <div className="space-y-1">
                <label htmlFor="name" className="text-sm font-medium">
                    Nama member
                </label>
                <input
                    id="name"
                    value={form.data.name}
                    onChange={(event) => form.setData('name', event.target.value)}
                    autoComplete="off"
                    className={inputClass}
                />
                {form.errors.name && <p className="text-sm text-red-600">{form.errors.name}</p>}
            </div>

            <div className="grid gap-4 sm:grid-cols-2">
                <div className="space-y-1">
                    <label htmlFor="phone" className="text-sm font-medium">
                        Telepon
                    </label>
                    <input
                        id="phone"
                        value={form.data.phone}
                        onChange={(event) => form.setData('phone', event.target.value)}
                        autoComplete="off"
                        className={inputClass}
                    />
                    {form.errors.phone && <p className="text-sm text-red-600">{form.errors.phone}</p>}
                </div>

                <div className="space-y-1">
                    <label htmlFor="joined_on" className="text-sm font-medium">
                        Tanggal bergabung
                    </label>
                    <input
                        id="joined_on"
                        type="date"
                        value={form.data.joined_on}
                        onChange={(event) => form.setData('joined_on', event.target.value)}
                        className={inputClass}
                    />
                    {form.errors.joined_on && <p className="text-sm text-red-600">{form.errors.joined_on}</p>}
                </div>
            </div>

            <div className="space-y-1">
                <label htmlFor="email" className="text-sm font-medium">
                    Email
                </label>
                <input
                    id="email"
                    value={form.data.email}
                    onChange={(event) => form.setData('email', event.target.value)}
                    autoComplete="off"
                    className={inputClass}
                />
                {form.errors.email && <p className="text-sm text-red-600">{form.errors.email}</p>}
            </div>

            <div className="space-y-1">
                <label htmlFor="address" className="text-sm font-medium">
                    Alamat
                </label>
                <textarea
                    id="address"
                    rows={3}
                    value={form.data.address}
                    onChange={(event) => form.setData('address', event.target.value)}
                    className={inputClass}
                />
                {form.errors.address && <p className="text-sm text-red-600">{form.errors.address}</p>}
            </div>

            <div className="space-y-1">
                <label htmlFor="notes" className="text-sm font-medium">
                    Catatan
                </label>
                <textarea
                    id="notes"
                    rows={3}
                    value={form.data.notes}
                    onChange={(event) => form.setData('notes', event.target.value)}
                    className={inputClass}
                />
                {form.errors.notes && <p className="text-sm text-red-600">{form.errors.notes}</p>}
            </div>

            <div className="flex items-center gap-3">
                <button
                    type="submit"
                    disabled={form.processing}
                    className="rounded-md bg-zinc-900 px-3 py-2 text-sm font-medium text-white disabled:opacity-50"
                >
                    {submitLabel}
                </button>
                <Link href="/admin/members" className="text-sm text-zinc-600">
                    Batal
                </Link>
            </div>
        </form>
    );
}
