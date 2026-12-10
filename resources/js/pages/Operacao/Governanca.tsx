import { Form, Link, router } from '@inertiajs/react';
import { useState, type FormEvent } from 'react';

import CatalogDialog from '@/components/CatalogDialog';
import TableActionButton from '@/components/TableActionButton';
import CatalogPagination from '@/components/CatalogPagination';
import MotelLayout from '@/layouts/MotelLayout';

interface Apartment {
    id: number;
    number: string;
    typeName: string;
    status: string;
    situation: string;
    notes: string | null;
    hasActiveStay: boolean;
}

interface Pagination {
    currentPage: number;
    lastPage: number;
    total: number;
    perPage: number;
}

interface Props {
    apartments: Apartment[];
    pagination: Pagination;
    search: string;
}

type DialogState = { mode: 'view' | 'release'; apartment: Apartment } | null;

export default function Governanca({ apartments, pagination, search }: Props) {
    const [term, setTerm] = useState(search);
    const [dialog, setDialog] = useState<DialogState>(null);

    function submitSearch(event: FormEvent) {
        event.preventDefault();
        router.get('/governanca', { search: term }, { preserveState: true, replace: true });
    }

    return (
        <MotelLayout section="Operação" page="Governança">
            <section className="motel-page-heading">
                <div>
                    <p className="motel-eyebrow">OPERAÇÃO</p>
                    <h1>Governança</h1>
                    <p className="motel-page-description">
                        Libere os apartamentos que estão em limpeza ou manutenção para voltarem a ficar disponíveis.
                    </p>
                </div>
                <div className="motel-toolbar">
                    <form className="motel-search" onSubmit={submitSearch}>
                        <label className="sr-only" htmlFor="governance-search">
                            Buscar apartamento
                        </label>
                        <input
                            id="governance-search"
                            value={term}
                            onChange={(event) => setTerm(event.target.value)}
                            placeholder="Buscar por número"
                        />
                    </form>
                    <Link href="/governanca/relatorio" className="motel-primary-button">
                        Relatório de governança
                    </Link>
                </div>
            </section>

            <div className="motel-table-wrap">
                <table className="motel-table">
                    <thead>
                        <tr>
                            <th>NÚMERO</th>
                            <th>TIPO</th>
                            <th>STATUS</th>
                            <th>SITUAÇÃO</th>
                            <th />
                        </tr>
                    </thead>
                    <tbody>
                        {apartments.length === 0 ? (
                            <tr>
                                <td colSpan={5}>Nenhum apartamento em limpeza ou manutenção.</td>
                            </tr>
                        ) : (
                            apartments.map((apartment) => (
                                <tr key={apartment.id}>
                                    <td>
                                        <strong>{apartment.number}</strong>
                                    </td>
                                    <td>{apartment.typeName}</td>
                                    <td>{apartment.status}</td>
                                    <td>{apartment.situation}</td>
                                    <td>
                                        <div className="motel-table-actions">
                                            <TableActionButton
                                                action="view"
                                                onClick={() => setDialog({ mode: 'view', apartment })}
                                            />
                                            <TableActionButton
                                                action="release"
                                                onClick={() => setDialog({ mode: 'release', apartment })}
                                            />
                                        </div>
                                    </td>
                                </tr>
                            ))
                        )}
                    </tbody>
                </table>
            </div>
            <CatalogPagination path="/governanca" search={search} pagination={pagination} />

            {dialog?.mode === 'view' && (
                <CatalogDialog title="Apartamento" onClose={() => setDialog(null)}>
                    <dl className="motel-detail-list">
                        <div>
                            <dt>NÚMERO</dt>
                            <dd>{dialog.apartment.number}</dd>
                        </div>
                        <div>
                            <dt>TIPO</dt>
                            <dd>{dialog.apartment.typeName}</dd>
                        </div>
                        <div>
                            <dt>STATUS</dt>
                            <dd>{dialog.apartment.status}</dd>
                        </div>
                        <div>
                            <dt>SITUAÇÃO</dt>
                            <dd>{dialog.apartment.situation}</dd>
                        </div>
                        {dialog.apartment.notes && (
                            <div>
                                <dt>OBSERVAÇÃO (MANUTENÇÃO)</dt>
                                <dd>{dialog.apartment.notes}</dd>
                            </div>
                        )}
                    </dl>
                </CatalogDialog>
            )}
            {dialog?.mode === 'release' && (
                <CatalogDialog title="Liberar apartamento" onClose={() => setDialog(null)}>
                    {dialog.apartment.hasActiveStay ? (
                        <p>Encerre a hospedagem do apartamento {dialog.apartment.number} antes de liberá-lo.</p>
                    ) : (
                        <>
                            <p>
                                Liberar o apartamento {dialog.apartment.number}? Ele sairá de{' '}
                                {dialog.apartment.status.toLowerCase()} e voltará para disponível.
                            </p>
                            <Form
                                action={`/governanca/${dialog.apartment.id}/liberacoes`}
                                method="post"
                                className="motel-form-actions"
                                onSuccess={() => setDialog(null)}
                            >
                                {({ processing }) => (
                                    <>
                                        <button
                                            className="motel-secondary-button"
                                            type="button"
                                            onClick={() => setDialog(null)}
                                        >
                                            Cancelar
                                        </button>
                                        <button className="motel-danger-button" type="submit" disabled={processing}>
                                            {processing ? 'Liberando...' : 'Liberar'}
                                        </button>
                                    </>
                                )}
                            </Form>
                        </>
                    )}
                </CatalogDialog>
            )}
        </MotelLayout>
    );
}
