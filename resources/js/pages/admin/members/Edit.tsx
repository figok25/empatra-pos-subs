import MemberForm from '../../../components/MemberForm';
import AdminLayout from '../../../layouts/AdminLayout';
import type { Access } from '../../../types/access';
import type { Member } from '../../../types/member';

interface Props {
    name: string;
    tenant: string;
    access: Access;
    member: Member;
}

export default function Edit({ name, tenant, access, member }: Props) {
    return (
        <AdminLayout tenant={tenant} name={name} access={access}>
            <h1 className="text-lg font-semibold">Ubah member {member.name}</h1>

            <MemberForm member={member} submitLabel="Simpan perubahan" />
        </AdminLayout>
    );
}
