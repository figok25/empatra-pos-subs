import PlanForm from '../../../components/PlanForm';
import PlatformLayout from '../../../layouts/PlatformLayout';
import type { Plan } from '../../../types/plan';

interface Props {
    name: string;
    plan: Plan;
}

export default function Edit({ name, plan }: Props) {
    return (
        <PlatformLayout name={name}>
            <h1 className="text-lg font-semibold">Ubah paket {plan.name}</h1>

            <PlanForm plan={plan} submitLabel="Simpan perubahan" />
        </PlatformLayout>
    );
}
