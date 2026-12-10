const rupiah = new Intl.NumberFormat('id-ID', { style: 'currency', currency: 'IDR', maximumFractionDigits: 0 });

/** Formats a decimal amount sent by the server as text, such as "249000.00". */
export const formatRupiah = (amount: string) => rupiah.format(Number(amount));
