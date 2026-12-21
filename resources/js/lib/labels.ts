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

export const stockReasonLabel: Record<string, string> = {
    opening: 'Stok awal',
    count: 'Hasil hitung stok',
    damaged: 'Rusak',
    lost: 'Hilang',
    expired: 'Kedaluwarsa',
    other: 'Lainnya',
};

/** A quantity with the three decimals of the database trimmed: 12.000 reads as 12 and 2.500 as 2,5. */
export const formatQuantity = (value: string | number) =>
    Number(value).toLocaleString('id-ID', { maximumFractionDigits: 3 });

/** The date and time of a stored instant, on the Jakarta clock. */
export const formatDateTime = (value: string) =>
    new Date(value).toLocaleString('id-ID', { timeZone: 'Asia/Jakarta', dateStyle: 'medium', timeStyle: 'short' });

export const paymentMethodLabel: Record<string, string> = {
    cash: 'Tunai',
    transfer: 'Transfer bank',
    qris: 'QRIS',
    other: 'Lainnya',
};

export const expenseStatusLabel: Record<string, string> = { final: 'Final', voided: 'Dibatalkan' };

/** A calendar date stored without a time ("2026-12-21"), shown as written, without any time zone shift. */
export const formatDay = (value: string) => {
    const [year, month, day] = value.split('-').map(Number);

    return new Date(year, month - 1, day).toLocaleDateString('id-ID', { dateStyle: 'medium' });
};

export const purchaseStatusLabel: Record<string, string> = {
    draft: 'Draf',
    received: 'Diterima',
    voided: 'Dibatalkan',
};

export const purchasePaymentStatusLabel: Record<string, string> = {
    unpaid: 'Belum dibayar',
    partially_paid: 'Dibayar sebagian',
    paid: 'Lunas',
};
