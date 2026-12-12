import type { Access } from '../types/access';

export const invoiceStatusLabel = {
    unpaid: 'Belum dibayar',
    paid: 'Lunas',
    expired: 'Kedaluwarsa',
    voided: 'Dibatalkan',
};
export const paymentStatusLabel = { submitted: 'Menunggu verifikasi', verified: 'Terverifikasi', rejected: 'Ditolak' };
export const periodLabel = { monthly: 'Bulanan', yearly: 'Tahunan' };
export const formatDate = (value: string) => new Date(value).toLocaleDateString('id-ID');

export const subscriptionStatusLabel = {
    trialing: 'Trial',
    active: 'Berlangganan',
    expired: 'Berakhir',
    canceled: 'Dibatalkan',
};

/** One line that says where a tenant stands, from the server's `TenantAccess`. */
export function accessText(access: Access): string {
    switch (access.state) {
        case 'active':
            return `${access.trialing ? 'Trial' : 'Berlangganan'} ${access.plan_name}, sampai ${formatDate(access.ends_at)}`;
        case 'grace':
            return `Masa tenggang ${access.plan_name}, sampai ${formatDate(access.until)}`;
        case 'lapsed':
            return access.plan_name ? `Berakhir (${access.plan_name})` : 'Belum berlangganan';
        case 'suspended':
            return 'Ditangguhkan';
    }
}
