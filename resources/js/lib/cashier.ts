/**
 * Money and quantities on the cashier screen are worked out in whole units (cents, thousandths) with `BigInt`, so a
 * total here is exactly the total the server will compute: a line is rounded half up to the cent, as on the server.
 */

/** Reads "12", "12.5" or "12,5" as a whole number of 10^-scale units, or null when it is not a plain amount. */
export function toScaled(text: string, scale: number): bigint | null {
    const normal = text.trim().replace(',', '.');

    if (!/^\d+(\.\d+)?$/.test(normal)) {
        return null;
    }
    const [whole, fraction = ''] = normal.split('.');

    if (fraction.length > scale) {
        return null;
    }

    return BigInt(whole + fraction.padEnd(scale, '0'));
}

/** A line's total in cents: quantity (thousandths) times price (cents), rounded half up to the cent. */
export const lineCents = (quantityMilli: bigint, priceCents: bigint) => (quantityMilli * priceCents + 500n) / 1000n;

/** Thousandths as text for a quantity box, such as 2500n -> "2.5" and 3000n -> "3". */
export function milliText(milli: bigint): string {
    const fraction = (milli % 1000n).toString().padStart(3, '0').replace(/0+$/, '');

    return fraction === '' ? `${milli / 1000n}` : `${milli / 1000n}.${fraction}`;
}

/** Cents as text the server and `formatRupiah` read, such as "23750.75". */
export function centsText(cents: bigint): string {
    const negative = cents < 0n;
    const value = negative ? -cents : cents;
    const fraction = (value % 100n).toString().padStart(2, '0');

    return `${negative ? '-' : ''}${value / 100n}.${fraction}`;
}

/** A line the cashier can sell: a valid quantity above zero, and the price the server sent. */
export function priceLine(quantity: string, price: string): { milli: bigint; cents: bigint } | null {
    const milli = toScaled(quantity, 3);
    const priceCents = toScaled(price, 2);

    if (milli === null || milli <= 0n || priceCents === null) {
        return null;
    }

    return { milli, cents: lineCents(milli, priceCents) };
}

/** A fresh key for one attempt to sell. The server accepts 16 to 64 letters, digits, "-" and "_". */
export function newSaleKey(): string {
    if (typeof crypto !== 'undefined' && typeof crypto.randomUUID === 'function') {
        return crypto.randomUUID();
    }
    const bytes = crypto.getRandomValues(new Uint8Array(16));

    return Array.from(bytes, (byte) => byte.toString(16).padStart(2, '0')).join('');
}
