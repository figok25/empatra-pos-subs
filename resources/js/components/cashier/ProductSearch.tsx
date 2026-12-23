import { useEffect, useRef, useState } from 'react';
import type { KeyboardEvent } from 'react';
import { ApiError, searchProducts } from '../../lib/cashierApi';
import { formatRupiah } from '../../lib/money';
import type { ProductHit } from '../../types/cashier';

interface Props {
    outletId: number;
    onAdd: (product: ProductHit) => void;
}

/** Looks products up as the cashier types. Enter on a scanned barcode puts that product straight into the cart. */
export default function ProductSearch({ outletId, onAdd }: Props) {
    const [text, setText] = useState('');
    const [hits, setHits] = useState<ProductHit[]>([]);
    const [problem, setProblem] = useState<string | null>(null);
    const input = useRef<HTMLInputElement>(null);
    const latest = useRef(0);

    async function find(query: string, signal?: AbortSignal) {
        const turn = ++latest.current;

        try {
            const found = await searchProducts(outletId, query, signal);

            // An older answer that arrives after a newer one is ignored.
            if (turn === latest.current) {
                setHits(found.products);
                setProblem(null);
            }

            return found;
        } catch (error) {
            if (error instanceof DOMException && error.name === 'AbortError') {
                return null;
            }
            if (turn === latest.current) {
                setProblem(error instanceof ApiError ? error.message : 'Pencarian gagal.');
            }

            return null;
        }
    }

    useEffect(() => {
        const query = text.trim();

        if (query === '') {
            latest.current++;
            setHits([]);
            setProblem(null);

            return;
        }
        const controller = new AbortController();
        const timer = setTimeout(() => void find(query, controller.signal), 250);

        return () => {
            clearTimeout(timer);
            controller.abort();
        };
        // `find` only reads the outlet and the latest-turn counter, so it is not a dependency.
        // eslint-disable-next-line react-hooks/exhaustive-deps
    }, [text, outletId]);

    function pick(product: ProductHit) {
        onAdd(product);
        setText('');
        setHits([]);
        input.current?.focus();
    }

    async function enter(event: KeyboardEvent<HTMLInputElement>) {
        if (event.key !== 'Enter') {
            return;
        }
        event.preventDefault();
        const query = text.trim();

        if (query === '') {
            return;
        }
        const found = await find(query);
        const chosen =
            found?.products.find((product) => product.id === found.exact) ??
            (found?.products.length === 1 ? found.products[0] : null);

        if (chosen) {
            pick(chosen);
        }
    }

    return (
        <div className="space-y-2">
            <label htmlFor="product_search" className="text-sm font-medium">
                Cari produk
            </label>
            <input
                id="product_search"
                ref={input}
                value={text}
                onChange={(event) => setText(event.target.value)}
                onKeyDown={enter}
                placeholder="Nama, SKU, atau scan barcode lalu Enter"
                autoComplete="off"
                autoFocus
                className="w-full rounded-md border border-zinc-300 px-3 py-3 text-base"
            />
            {problem && <p className="text-sm text-red-600">{problem}</p>}
            {text.trim() !== '' && !problem && (
                <ul className="divide-y divide-zinc-100 rounded-md border border-zinc-200 bg-white text-sm">
                    {hits.length === 0 && (
                        <li className="px-3 py-3 text-zinc-500">Tidak ada produk aktif berharga yang cocok.</li>
                    )}
                    {hits.map((product) => (
                        <li key={product.id}>
                            <button
                                type="button"
                                onClick={() => pick(product)}
                                className="flex w-full items-center justify-between gap-3 px-3 py-3 text-left hover:bg-zinc-50"
                            >
                                <span className="min-w-0">
                                    <span className="block truncate font-medium">{product.name}</span>
                                    <span className="block text-xs text-zinc-500">
                                        {product.sku} · stok {Number(product.stock)} {product.unit}
                                    </span>
                                </span>
                                <span className="whitespace-nowrap">{formatRupiah(product.price)}</span>
                            </button>
                        </li>
                    ))}
                </ul>
            )}
        </div>
    );
}
