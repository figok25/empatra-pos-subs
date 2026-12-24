import { Link } from '@inertiajs/react';
import { useState } from 'react';
import { paymentMethodLabel } from '../../lib/labels';
import type { ReceiptLine, ReceiptOutlet, ReceiptPayment, ReceiptSale } from '../../types/receipt';

interface Props {
    tenant: string;
    outlet: ReceiptOutlet | null;
    sale: ReceiptSale;
    items: ReceiptLine[];
    payment: ReceiptPayment;
    cashier: string | null;
    member: string | null;
}

type Width = 58 | 80;

const STORAGE_KEY = 'kasir:receipt-width';

/** The width chosen on this device last time; 58 mm until one is chosen. */
function rememberedWidth(): Width {
    try {
        return localStorage.getItem(STORAGE_KEY) === '80' ? 80 : 58;
    } catch {
        return 58;
    }
}

/** An amount as printed: "23.750,75", without the "Rp" and without cents that are zero. */
const amount = (value: string) =>
    new Intl.NumberFormat('id-ID', { minimumFractionDigits: 0, maximumFractionDigits: 2 }).format(Number(value));

const when = (value: string) =>
    `${new Date(value).toLocaleString('id-ID', {
        timeZone: 'Asia/Jakarta',
        day: '2-digit',
        month: '2-digit',
        year: 'numeric',
        hour: '2-digit',
        minute: '2-digit',
    })} WIB`;

function Row({ left, right, bold = false }: { left: string; right: string; bold?: boolean }) {
    return (
        <div className={`flex justify-between gap-2 ${bold ? 'font-bold' : ''}`}>
            <span>{left}</span>
            <span className="whitespace-nowrap">{right}</span>
        </div>
    );
}

/** A receipt made to be printed from the browser, on 58 mm or 80 mm paper (the choice is kept per device). */
export default function Receipt({ tenant, outlet, sale, items, payment, cashier, member }: Props) {
    const [width, setWidth] = useState<Width>(rememberedWidth);
    // The printable part of a thermal roll is narrower than the paper: about 48 mm of 58 and 72 mm of 80.
    const printable = width === 58 ? 48 : 72;

    function choose(next: Width) {
        setWidth(next);
        try {
            localStorage.setItem(STORAGE_KEY, String(next));
        } catch {
            // The choice is only not remembered.
        }
    }

    return (
        <div className="min-h-screen bg-zinc-100 p-4 print:bg-white print:p-0">
            <style>{`
                @page { size: ${width}mm auto; margin: 0; }
                @media print {
                    html, body { margin: 0; background: #fff !important; }
                    body * { visibility: hidden; }
                    #receipt, #receipt * { visibility: visible; }
                    #receipt { position: absolute; left: ${(width - printable) / 2}mm; top: 0; }
                }
            `}</style>

            <div className="mx-auto mb-4 flex max-w-sm flex-wrap items-center gap-3 print:hidden">
                <div className="flex overflow-hidden rounded-md border border-zinc-300 bg-white text-sm">
                    {([58, 80] as const).map((option) => (
                        <button
                            key={option}
                            type="button"
                            aria-pressed={width === option}
                            onClick={() => choose(option)}
                            className={`px-3 py-2 ${width === option ? 'bg-zinc-900 text-white' : ''}`}
                        >
                            {option} mm
                        </button>
                    ))}
                </div>
                <button
                    type="button"
                    onClick={() => window.print()}
                    className="rounded-md bg-zinc-900 px-4 py-2 text-sm font-medium text-white"
                >
                    Cetak
                </button>
                <Link href="/kasir" className="text-sm underline">
                    Kembali ke kasir
                </Link>
            </div>

            <article
                id="receipt"
                style={{ width: `${printable}mm` }}
                className={`mx-auto bg-white p-2 font-mono leading-snug text-black ${width === 58 ? 'text-[11px]' : 'text-[13px]'}`}
            >
                <header className="text-center">
                    <p className="text-sm font-bold">{tenant}</p>
                    {outlet && (
                        <>
                            <p className="font-bold">{outlet.name}</p>
                            {outlet.address && <p>{outlet.address}</p>}
                            {outlet.phone && <p>Telp {outlet.phone}</p>}
                        </>
                    )}
                </header>

                {sale.status === 'voided' && <p className="my-1 text-center font-bold">*** DIBATALKAN ***</p>}

                <hr className="my-1 border-t border-dashed border-black" />
                <Row left="No" right={sale.number} />
                <Row left="Tgl" right={when(sale.created_at)} />
                {cashier && <Row left="Kasir" right={cashier} />}
                {member && <Row left="Member" right={member} />}
                <hr className="my-1 border-t border-dashed border-black" />

                {items.map((item, index) => (
                    <div key={index} className="mb-1">
                        <p className="break-words">{item.name}</p>
                        <Row
                            left={`${Number(item.quantity)} ${item.unit} x ${amount(item.unit_price)}`}
                            right={amount(item.line_total)}
                        />
                    </div>
                ))}

                <hr className="my-1 border-t border-dashed border-black" />
                <Row left="TOTAL" right={amount(sale.total)} bold />
                <Row left={paymentMethodLabel[payment.method] ?? payment.method} right={amount(payment.amount)} />
                {payment.tendered && <Row left="Diterima" right={amount(payment.tendered)} />}
                {payment.change && <Row left="Kembali" right={amount(payment.change)} />}

                {outlet?.receipt_footer && (
                    <>
                        <hr className="my-1 border-t border-dashed border-black" />
                        <p className="text-center break-words">{outlet.receipt_footer}</p>
                    </>
                )}
            </article>
        </div>
    );
}
