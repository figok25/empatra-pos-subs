export const invoiceStatusLabel = {
    unpaid: 'Belum dibayar',
    paid: 'Lunas',
    expired: 'Kedaluwarsa',
    voided: 'Dibatalkan',
};
export const paymentStatusLabel = { submitted: 'Menunggu verifikasi', verified: 'Terverifikasi', rejected: 'Ditolak' };
export const periodLabel = { monthly: 'Bulanan', yearly: 'Tahunan' };
export const formatDate = (value: string) => new Date(value).toLocaleDateString('id-ID');
