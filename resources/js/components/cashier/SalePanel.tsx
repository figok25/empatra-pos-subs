import { useEffect, useMemo, useState } from 'react';
import { ApiError, postSale } from '../../lib/cashierApi';
import { centsText, milliText, newSaleKey, priceLine, toScaled } from '../../lib/cashier';
import { paymentMethodLabel } from '../../lib/labels';
import { formatRupiah } from '../../lib/money';
import type { CartLine, MemberHit, OutletChoice, ProductHit, SaleDone } from '../../types/cashier';
import MemberPicker from './MemberPicker';
import ProductSearch from './ProductSearch';

interface Props {
    tenantId: number;
    /** The active outlets this user may sell at. */
    outlets: OutletChoice[];
}

/** What survives a reload of the page: the cart and how it is being paid, not the answer of a finished sale. */
interface Saved {
    outletId: number | null;
    lines: CartLine[];
    member: MemberHit | null;
    method: string;
    tendered: string;
    attemptKey: string | null;
}

const QUICK_CASH = [20000, 50000, 100000];

function load(tenantId: number, outlets: OutletChoice[]): Saved {
    const empty: Saved = { outletId: null, lines: [], member: null, method: 'cash', tendered: '', attemptKey: null };

    try {
        const remembered = Number(localStorage.getItem(`kasir:outlet:${tenantId}`));
        const saved = JSON.parse(sessionStorage.getItem(`kasir:${tenantId}`) ?? 'null') as Partial<Saved> | null;
        const allowed = (id: unknown) => outlets.some((outlet) => outlet.id === id);
        const outletId = allowed(saved?.outletId)
            ? (saved?.outletId as number)
            : allowed(remembered)
              ? remembered
              : outlets.length === 1
                ? outlets[0].id
                : null;

        return {
            outletId,
            lines: Array.isArray(saved?.lines) ? saved.lines : [],
            member: saved?.member ?? null,
            method: typeof saved?.method === 'string' && saved.method in paymentMethodLabel ? saved.method : 'cash',
            tendered: typeof saved?.tendered === 'string' ? saved.tendered : '',
            attemptKey: typeof saved?.attemptKey === 'string' ? saved.attemptKey : null,
        };
    } catch {
        return { ...empty, outletId: outlets.length === 1 ? outlets[0].id : null };
    }
}

export default function SalePanel({ tenantId, outlets }: Props) {
    const [state, setState] = useState<Saved>(() => load(tenantId, outlets));
    const [sending, setSending] = useState(false);
    const [problem, setProblem] = useState<{ text: string; retry: boolean } | null>(null);
    const [done, setDone] = useState<SaleDone | null>(null);
    const { outletId, lines, member, method, tendered, attemptKey } = state;

    useEffect(() => {
        try {
            sessionStorage.setItem(`kasir:${tenantId}`, JSON.stringify(state));
            if (state.outletId !== null) {
                localStorage.setItem(`kasir:outlet:${tenantId}`, String(state.outletId));
            }
        } catch {
            // Storage can be full or blocked; the screen still works, it just forgets on reload.
        }
    }, [state, tenantId]);

    /** Any change to what would be sent starts a new attempt: an old key must never stand for different contents. */
    const change = (next: Partial<Saved>) => setState((current) => ({ ...current, ...next, attemptKey: null }));

    const priced = useMemo(
        () => lines.map((line) => ({ line, priced: priceLine(line.quantity, line.product.price) })),
        [lines],
    );
    const total = priced.reduce((sum, row) => sum + (row.priced?.cents ?? 0n), 0n);
    const linesValid = lines.length > 0 && priced.every((row) => row.priced !== null);
    const tenderedCents = method === 'cash' && tendered.trim() !== '' ? toScaled(tendered, 2) : null;
    const tenderedBad =
        method === 'cash' && tendered.trim() !== '' && (tenderedCents === null || tenderedCents < total);
    const changeCents = tenderedCents !== null && tenderedCents >= total ? tenderedCents - total : null;
    const canPay = outletId !== null && linesValid && total > 0n && !tenderedBad && !sending;

    function add(product: ProductHit) {
        setDone(null);
        const existing = lines.find((line) => line.product.id === product.id);

        if (existing) {
            // One more of the same product; a box that does not hold a valid number starts again from one.
            const current = toScaled(existing.quantity, 3);
            const next = milliText((current !== null && current > 0n ? current : 0n) + 1000n);

            change({
                lines: lines.map((line) => (line.product.id === product.id ? { ...line, quantity: next } : line)),
            });

            return;
        }
        change({ lines: [...lines, { product, quantity: '1' }] });
    }

    function chooseOutlet(id: number) {
        if (lines.length > 0 && !window.confirm('Ganti outlet akan mengosongkan keranjang. Lanjutkan?')) {
            return;
        }
        change({ outletId: id, lines: [], member: null, tendered: '' });
    }

    async function pay() {
        if (!canPay || outletId === null) {
            return;
        }
        const key = attemptKey ?? newSaleKey();

        setState((current) => ({ ...current, attemptKey: key }));
        setSending(true);
        setProblem(null);
        try {
            const result = await postSale({
                outlet_id: outletId,
                member_id: member?.id ?? null,
                idempotency_key: key,
                payment_method: method,
                tendered: method === 'cash' && tendered.trim() !== '' ? tendered.trim().replace(',', '.') : null,
                items: lines.map((line) => ({
                    product_id: line.product.id,
                    quantity: line.quantity.trim().replace(',', '.'),
                })),
            });

            setDone(result);
            setState((current) => ({ ...current, lines: [], member: null, tendered: '', attemptKey: null }));
        } catch (error) {
            const known = error instanceof ApiError ? error : null;
            // After a lost connection or a server failure the sale may or may not exist, so the same key is kept and
            // pressing the button again either makes it or finds it. A refusal means nothing was made.
            const retry = known?.kind === 'network' || known?.kind === 'server';

            if (!retry) {
                setState((current) => ({ ...current, attemptKey: null }));
            }
            setProblem({ text: known?.message ?? 'Penjualan gagal disimpan.', retry });
        } finally {
            setSending(false);
        }
    }

    if (outlets.length === 0) {
        return null;
    }

    if (done) {
        return (
            <section className="mx-auto mt-4 max-w-xl space-y-3 rounded-lg bg-white p-6 text-center shadow-sm">
                <p className="text-sm text-green-700">Penjualan tersimpan</p>
                <p className="text-2xl font-semibold">{done.number}</p>
                <p className="text-3xl font-semibold">{formatRupiah(done.total)}</p>
                <p className="text-sm text-zinc-600">
                    {paymentMethodLabel[done.payment_method] ?? done.payment_method}
                    {done.tendered && <> · diterima {formatRupiah(done.tendered)}</>}
                </p>
                {done.change && (
                    <p className="text-xl">
                        Kembalian <span className="font-semibold">{formatRupiah(done.change)}</span>
                    </p>
                )}
                {done.replayed && (
                    <p className="rounded-md bg-amber-50 px-3 py-2 text-sm text-amber-800">
                        Penjualan ini sudah tercatat sebelumnya; stok tidak dikurangi lagi.
                    </p>
                )}
                <a
                    href={`/kasir/sales/${done.id}/receipt`}
                    target="_blank"
                    rel="noopener"
                    className="block w-full rounded-md border border-zinc-900 px-4 py-3 text-base font-medium"
                >
                    Cetak struk
                </a>
                <button
                    type="button"
                    onClick={() => setDone(null)}
                    className="w-full rounded-md bg-zinc-900 px-4 py-3 text-base font-medium text-white"
                >
                    Transaksi baru
                </button>
            </section>
        );
    }

    return (
        <div className="mt-4 grid gap-6 lg:grid-cols-[1fr_24rem]">
            <section className="space-y-4">
                {outlets.length > 1 && (
                    <div className="space-y-1">
                        <label htmlFor="outlet" className="text-sm font-medium">
                            Outlet
                        </label>
                        <select
                            id="outlet"
                            value={outletId ?? ''}
                            onChange={(event) => event.target.value !== '' && chooseOutlet(Number(event.target.value))}
                            className="w-full rounded-md border border-zinc-300 px-3 py-2 text-sm sm:w-72"
                        >
                            <option value="">Pilih outlet</option>
                            {outlets.map((outlet) => (
                                <option key={outlet.id} value={outlet.id}>
                                    {outlet.name} ({outlet.code})
                                </option>
                            ))}
                        </select>
                    </div>
                )}

                {outletId === null ? (
                    <p className="text-sm text-zinc-600">Pilih outlet untuk mulai menjual.</p>
                ) : (
                    <ProductSearch outletId={outletId} onAdd={add} />
                )}

                {lines.length === 0 ? (
                    <p className="rounded-md border border-dashed border-zinc-300 px-3 py-6 text-center text-sm text-zinc-500">
                        Keranjang kosong. Cari atau scan produk untuk memulai.
                    </p>
                ) : (
                    <ul className="divide-y divide-zinc-100 rounded-lg border border-zinc-200 bg-white">
                        {priced.map(({ line, priced: row }, index) => {
                            const stock = Number(line.product.stock);
                            const asked = row ? Number(row.milli) / 1000 : 0;

                            return (
                                <li key={line.product.id} className="space-y-1 px-3 py-3">
                                    <div className="flex flex-wrap items-center gap-3">
                                        <span className="min-w-40 flex-1">
                                            <span className="block text-sm font-medium">{line.product.name}</span>
                                            <span className="block text-xs text-zinc-500">
                                                {formatRupiah(line.product.price)} / {line.product.unit}
                                            </span>
                                        </span>
                                        <input
                                            aria-label={`Jumlah ${line.product.name}`}
                                            value={line.quantity}
                                            inputMode="decimal"
                                            onChange={(event) =>
                                                change({
                                                    lines: lines.map((item, position) =>
                                                        position === index
                                                            ? { ...item, quantity: event.target.value }
                                                            : item,
                                                    ),
                                                })
                                            }
                                            className="w-24 rounded-md border border-zinc-300 px-3 py-2 text-right text-base"
                                        />
                                        <span className="w-24 text-right text-sm">
                                            {row ? formatRupiah(centsText(row.cents)) : '-'}
                                        </span>
                                        <button
                                            type="button"
                                            onClick={() =>
                                                change({ lines: lines.filter((_, position) => position !== index) })
                                            }
                                            className="text-sm text-red-700 underline"
                                        >
                                            Hapus
                                        </button>
                                    </div>
                                    {!row && (
                                        <p className="text-sm text-red-600">
                                            Jumlah harus angka lebih dari nol, maksimal 3 angka di belakang koma.
                                        </p>
                                    )}
                                    {row && asked > stock && (
                                        <p className="text-sm text-amber-700">
                                            Stok tercatat hanya {stock} {line.product.unit}. Penjualan akan ditolak bila
                                            stok memang kurang.
                                        </p>
                                    )}
                                </li>
                            );
                        })}
                    </ul>
                )}
            </section>

            <section className="space-y-4 rounded-lg bg-white p-4 shadow-sm lg:self-start">
                <MemberPicker member={member} onChange={(next) => change({ member: next })} />

                <div className="text-right">
                    <p className="text-sm text-zinc-500">Total</p>
                    <p className="text-3xl font-semibold">{formatRupiah(centsText(total))}</p>
                </div>

                <fieldset className="space-y-2">
                    <legend className="text-sm font-medium">Cara bayar</legend>
                    <div className="grid grid-cols-2 gap-2">
                        {Object.entries(paymentMethodLabel).map(([value, label]) => (
                            <button
                                key={value}
                                type="button"
                                aria-pressed={method === value}
                                onClick={() => change({ method: value, tendered: '' })}
                                className={`rounded-md border px-3 py-2 text-sm ${method === value ? 'border-zinc-900 bg-zinc-900 text-white' : 'border-zinc-300'}`}
                            >
                                {label}
                            </button>
                        ))}
                    </div>
                </fieldset>

                {method === 'cash' && (
                    <div className="space-y-2">
                        <label htmlFor="tendered" className="text-sm font-medium">
                            Uang diterima (Rp)
                        </label>
                        <input
                            id="tendered"
                            value={tendered}
                            inputMode="decimal"
                            onChange={(event) => change({ tendered: event.target.value })}
                            autoComplete="off"
                            className="w-full rounded-md border border-zinc-300 px-3 py-2 text-base"
                        />
                        <div className="flex flex-wrap gap-2">
                            <button
                                type="button"
                                disabled={total <= 0n}
                                onClick={() => change({ tendered: centsText(total) })}
                                className="rounded-md border border-zinc-300 px-3 py-1 text-sm disabled:opacity-50"
                            >
                                Uang pas
                            </button>
                            {QUICK_CASH.map((amount) => (
                                <button
                                    key={amount}
                                    type="button"
                                    onClick={() => change({ tendered: String(amount) })}
                                    className="rounded-md border border-zinc-300 px-3 py-1 text-sm"
                                >
                                    {amount / 1000}rb
                                </button>
                            ))}
                        </div>
                        {tenderedBad && (
                            <p className="text-sm text-red-600">
                                {tenderedCents === null
                                    ? 'Uang diterima harus angka, maksimal 2 angka di belakang koma.'
                                    : 'Uang diterima kurang dari total.'}
                            </p>
                        )}
                        {changeCents !== null && (
                            <p className="text-lg">
                                Kembalian <span className="font-semibold">{formatRupiah(centsText(changeCents))}</span>
                            </p>
                        )}
                        <p className="text-xs text-zinc-500">
                            Tulis angka saja, tanpa titik ribuan. Boleh dikosongkan.
                        </p>
                    </div>
                )}

                {problem && (
                    <p role="alert" className="rounded-md bg-red-50 px-3 py-2 text-sm text-red-800">
                        {problem.text}
                        {problem.retry &&
                            ' Tekan tombol lagi: bila penjualan sudah masuk, tidak akan tercatat dua kali.'}
                    </p>
                )}

                <button
                    type="button"
                    disabled={!canPay}
                    onClick={() => void pay()}
                    className="w-full rounded-md bg-zinc-900 px-4 py-4 text-lg font-semibold text-white disabled:opacity-40"
                >
                    {sending ? 'Menyimpan...' : problem?.retry ? 'Coba lagi' : 'Bayar'}
                </button>
            </section>
        </div>
    );
}
