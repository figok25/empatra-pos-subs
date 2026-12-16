import { Link } from '@inertiajs/react';
import type { PageOf } from '../types/list';

interface Props {
    page: PageOf<unknown>;
    /** What the rows are, in the plural, for the summary line: "outlet". */
    noun: string;
    hrefFor: (page: number) => string;
}

export default function Pagination({ page, noun, hrefFor }: Props) {
    return (
        <div className="mt-4 flex items-center justify-between text-sm">
            <span className="text-zinc-600">
                {page.total} {noun}, halaman {page.current_page} dari {Math.max(page.last_page, 1)}
            </span>
            <span className="flex gap-3">
                {page.current_page > 1 && (
                    <Link href={hrefFor(page.current_page - 1)} className="underline">
                        Sebelumnya
                    </Link>
                )}
                {page.current_page < page.last_page && (
                    <Link href={hrefFor(page.current_page + 1)} className="underline">
                        Berikutnya
                    </Link>
                )}
            </span>
        </div>
    );
}
