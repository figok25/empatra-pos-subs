import { Link, router } from '@inertiajs/react';
import ListSearch from '../../../components/ListSearch';
import Pagination from '../../../components/Pagination';
import StatusNotice from '../../../components/StatusNotice';
import AdminLayout from '../../../layouts/AdminLayout';
import { listUrl } from '../../../lib/listUrl';
import type { Access } from '../../../types/access';
import type { ListFilters, PageOf } from '../../../types/list';
import type { Member } from '../../../types/member';

interface Props {
    name: string;
    tenant: string;
    access: Access;
    members: PageOf<Member>;
    filters: ListFilters;
}

const PATH = '/admin/members';

export default function Index({ name, tenant, access, members, filters }: Props) {
    function toggle(member: Member) {
        const action = member.is_active ? 'Nonaktifkan' : 'Aktifkan';

        if (window.confirm(`${action} member ${member.name}?`)) {
            if (member.is_active) {
                router.delete(`${PATH}/${member.id}/activation`);
            } else {
                router.post(`${PATH}/${member.id}/activation`);
            }
        }
    }

    return (
        <AdminLayout tenant={tenant} name={name} access={access}>
            <div className="flex flex-wrap items-center justify-between gap-3">
                <div>
                    <h1 className="text-lg font-semibold">Member</h1>
                    <p className="mt-1 text-sm text-zinc-600">Pelanggan yang dikenal tenant.</p>
                </div>
                <Link
                    href={`${PATH}/create`}
                    className="rounded-md bg-zinc-900 px-3 py-2 text-sm font-medium text-white"
                >
                    Tambah member
                </Link>
            </div>

            <ListSearch path={PATH} filters={filters} placeholder="Nama, kode, atau telepon" />

            <div className="mt-4">
                <StatusNotice />
            </div>

            {members.data.length === 0 ? (
                <p className="mt-2 text-sm text-zinc-600">
                    {filters.q || filters.status
                        ? 'Tidak ada member yang cocok.'
                        : 'Belum ada member. Tambahkan member pertama.'}
                </p>
            ) : (
                <div className="mt-2 overflow-x-auto rounded-lg border border-zinc-200 bg-white">
                    <table className="w-full text-left text-sm">
                        <thead className="border-b border-zinc-200 text-zinc-500">
                            <tr>
                                <th className="px-3 py-2 font-medium">Kode</th>
                                <th className="px-3 py-2 font-medium">Nama</th>
                                <th className="px-3 py-2 font-medium">Telepon</th>
                                <th className="px-3 py-2 font-medium">Bergabung</th>
                                <th className="px-3 py-2 font-medium">Status</th>
                                <th className="px-3 py-2" />
                            </tr>
                        </thead>
                        <tbody>
                            {members.data.map((member) => (
                                <tr key={member.id} className="border-b border-zinc-100 last:border-0">
                                    <td className="px-3 py-2">{member.code}</td>
                                    <td className="px-3 py-2">{member.name}</td>
                                    <td className="px-3 py-2">{member.phone}</td>
                                    <td className="px-3 py-2">{member.joined_on}</td>
                                    <td className="px-3 py-2">{member.is_active ? 'Aktif' : 'Tidak aktif'}</td>
                                    <td className="px-3 py-2 text-right whitespace-nowrap">
                                        <Link href={`${PATH}/${member.id}/edit`} className="underline">
                                            Ubah
                                        </Link>
                                        <button type="button" onClick={() => toggle(member)} className="ml-3 underline">
                                            {member.is_active ? 'Nonaktifkan' : 'Aktifkan'}
                                        </button>
                                    </td>
                                </tr>
                            ))}
                        </tbody>
                    </table>
                </div>
            )}

            <Pagination
                page={members}
                noun="member"
                hrefFor={(page) => listUrl(PATH, { q: filters.q, status: filters.status }, page)}
            />
        </AdminLayout>
    );
}
