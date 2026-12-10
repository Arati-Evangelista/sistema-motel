import { Link } from '@inertiajs/react';

interface Pagination {
    currentPage: number;
    lastPage: number;
    total: number;
    perPage: number;
}

interface CatalogPaginationProps {
    path: string;
    search: string;
    pagination: Pagination;
    params?: Record<string, string>;
}

export default function CatalogPagination({ path, search, pagination, params = {} }: CatalogPaginationProps) {
    const pages = Array.from({ length: pagination.lastPage }, (_, index) => index + 1);
    const hasPrevious = pagination.currentPage > 1;
    const hasNext = pagination.currentPage < pagination.lastPage;

    return (
        <nav className="motel-pagination" aria-label="Paginação">
            <span className="motel-pagination-total">
                {pagination.total} {pagination.total === 1 ? 'registro' : 'registros'}
            </span>
            <div className="motel-pagination-links">
                {hasPrevious ? (
                    <Link
                        href={pageHref(path, search, pagination.currentPage - 1, params)}
                        className="motel-pagination-direction"
                        preserveScroll
                    >
                        ‹ Anterior
                    </Link>
                ) : (
                    <span className="motel-pagination-direction" aria-disabled="true">
                        ‹ Anterior
                    </span>
                )}
                {pages.map((page) => (
                    <Link
                        key={page}
                        href={pageHref(path, search, page, params)}
                        className={page === pagination.currentPage ? 'is-current' : undefined}
                        aria-current={page === pagination.currentPage ? 'page' : undefined}
                        preserveScroll
                    >
                        {page}
                    </Link>
                ))}
                {hasNext ? (
                    <Link
                        href={pageHref(path, search, pagination.currentPage + 1, params)}
                        className="motel-pagination-direction"
                        preserveScroll
                    >
                        Próxima ›
                    </Link>
                ) : (
                    <span className="motel-pagination-direction" aria-disabled="true">
                        Próxima ›
                    </span>
                )}
            </div>
        </nav>
    );
}

function pageHref(path: string, search: string, page: number, paramsExtra: Record<string, string>) {
    const params = new URLSearchParams();
    Object.entries(paramsExtra).forEach(([key, value]) => {
        if (value.trim() !== '') {
            params.set(key, value);
        }
    });
    if (search.trim() !== '') {
        params.set('search', search);
    }
    if (page > 1) {
        params.set('page', String(page));
    }
    const query = params.toString();
    return query === '' ? path : `${path}?${query}`;
}
