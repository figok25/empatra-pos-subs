import { useEffect, useState } from 'react';
import { ApiError, searchMembers } from '../../lib/cashierApi';
import type { MemberHit } from '../../types/cashier';

interface Props {
    member: MemberHit | null;
    onChange: (member: MemberHit | null) => void;
}

/** An optional member for the sale: none by default, found by code, name or phone number. */
export default function MemberPicker({ member, onChange }: Props) {
    const [text, setText] = useState('');
    const [hits, setHits] = useState<MemberHit[]>([]);
    const [problem, setProblem] = useState<string | null>(null);

    useEffect(() => {
        const query = text.trim();

        if (query === '') {
            setHits([]);
            setProblem(null);

            return;
        }
        const controller = new AbortController();
        const timer = setTimeout(() => {
            searchMembers(query, controller.signal)
                .then((found) => {
                    setHits(found.members);
                    setProblem(null);
                })
                .catch((error: unknown) => {
                    if (!(error instanceof DOMException && error.name === 'AbortError')) {
                        setProblem(error instanceof ApiError ? error.message : 'Pencarian gagal.');
                    }
                });
        }, 250);

        return () => {
            clearTimeout(timer);
            controller.abort();
        };
    }, [text]);

    if (member) {
        return (
            <div className="flex items-center justify-between gap-3 rounded-md bg-zinc-100 px-3 py-2 text-sm">
                <span>
                    Member: <span className="font-medium">{member.name}</span> ({member.code})
                </span>
                <button type="button" onClick={() => onChange(null)} className="underline">
                    Lepas
                </button>
            </div>
        );
    }

    return (
        <div className="space-y-2">
            <label htmlFor="member_search" className="text-sm font-medium">
                Member (opsional)
            </label>
            <input
                id="member_search"
                value={text}
                onChange={(event) => setText(event.target.value)}
                placeholder="Kode, nama, atau nomor telepon"
                autoComplete="off"
                className="w-full rounded-md border border-zinc-300 px-3 py-2 text-sm"
            />
            {problem && <p className="text-sm text-red-600">{problem}</p>}
            {text.trim() !== '' && !problem && (
                <ul className="divide-y divide-zinc-100 rounded-md border border-zinc-200 bg-white text-sm">
                    {hits.length === 0 && (
                        <li className="px-3 py-2 text-zinc-500">Tidak ada member aktif yang cocok.</li>
                    )}
                    {hits.map((hit) => (
                        <li key={hit.id}>
                            <button
                                type="button"
                                onClick={() => {
                                    onChange(hit);
                                    setText('');
                                }}
                                className="flex w-full justify-between gap-3 px-3 py-2 text-left hover:bg-zinc-50"
                            >
                                <span>{hit.name}</span>
                                <span className="text-zinc-500">
                                    {hit.code} · {hit.phone}
                                </span>
                            </button>
                        </li>
                    ))}
                </ul>
            )}
        </div>
    );
}
