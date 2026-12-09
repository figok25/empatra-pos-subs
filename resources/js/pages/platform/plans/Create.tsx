import PlanForm from '../../../components/PlanForm';
import PlatformLayout from '../../../layouts/PlatformLayout';

interface Props {
    name: string;
}

export default function Create({ name }: Props) {
    return (
        <PlatformLayout name={name}>
            <h1 className="text-lg font-semibold">Tambah paket</h1>

            <PlanForm submitLabel="Simpan paket" />
        </PlatformLayout>
    );
}
