import { Form, router } from '@inertiajs/react';
import { useState, type FormEvent } from 'react';

import CatalogDialog from '@/components/CatalogDialog';
import TableActionButton from '@/components/TableActionButton';
import CatalogPagination from '@/components/CatalogPagination';
import MotelLayout from '@/layouts/MotelLayout';

interface RoomType {
    id: number;
    name: string;
    description: string | null;
    capacity: number;
}

interface Pagination {
    currentPage: number;
    lastPage: number;
    total: number;
    perPage: number;
}

interface Props {
    roomTypes: RoomType[];
    pagination: Pagination;
    search: string;
}

type DialogState = { mode: 'create' } | { mode: 'view' | 'edit' | 'delete'; roomType: RoomType } | null;

export default function TiposDeQuartos({ roomTypes, pagination, search }: Props) {
    const [term, setTerm] = useState(search);
    const [dialog, setDialog] = useState<DialogState>(null);

    function submitSearch(event: FormEvent) {
        event.preventDefault();
        router.get('/cadastros/tipos-de-quartos', { search: term }, { preserveState: true, replace: true });
    }

    return (
        <MotelLayout section="Cadastros" page="Tipos de quartos">
            <section className="motel-page-heading">
                <div>
                    <p className="motel-eyebrow">CADASTROS</p>
                    <h1>Tipos de quartos</h1>
                    <p className="motel-page-description">Defina nome, descrição e capacidade de cada tipo de quarto.</p>
                </div>
                <div className="motel-toolbar">
                    <form className="motel-search" onSubmit={submitSearch}>
                        <label className="sr-only" htmlFor="room-type-search">
                            Buscar tipo de quarto
                        </label>
                        <input
                            id="room-type-search"
                            value={term}
                            onChange={(event) => setTerm(event.target.value)}
                            placeholder="Buscar por nome ou descrição"
                        />
                    </form>
                    <button className="motel-primary-button" type="button" onClick={() => setDialog({ mode: 'create' })}>
                        Novo tipo
                    </button>
                </div>
            </section>

            <div className="motel-table-wrap">
                <table className="motel-table">
                    <thead>
                        <tr>
                            <th>NOME</th>
                            <th>CAPACIDADE</th>
                            <th>DESCRIÇÃO</th>
                            <th />
                        </tr>
                    </thead>
                    <tbody>
                        {roomTypes.length === 0 ? (
                            <tr>
                                <td colSpan={4}>Nenhum tipo de quarto encontrado.</td>
                            </tr>
                        ) : (
                            roomTypes.map((roomType) => (
                                <tr key={roomType.id}>
                                    <td>
                                        <strong>{roomType.name}</strong>
                                    </td>
                                    <td>{roomType.capacity} {roomType.capacity === 1 ? 'pessoa' : 'pessoas'}</td>
                                    <td>{roomType.description || '—'}</td>
                                    <td>
                                        <div className="motel-table-actions">
                                            <TableActionButton action="view" onClick={() => setDialog({ mode: 'view', roomType })} />
                                            <TableActionButton action="edit" onClick={() => setDialog({ mode: 'edit', roomType })} />
                                            <TableActionButton action="delete" onClick={() => setDialog({ mode: 'delete', roomType })} />
                                        </div>
                                    </td>
                                </tr>
                            ))
                        )}
                    </tbody>
                </table>
            </div>
            <CatalogPagination path="/cadastros/tipos-de-quartos" search={search} pagination={pagination} />

            {dialog?.mode === 'create' && (
                <CatalogDialog title="Novo tipo de quarto" onClose={() => setDialog(null)}>
                    <RoomTypeForm action="/cadastros/tipos-de-quartos" method="post" onCancel={() => setDialog(null)} />
                </CatalogDialog>
            )}
            {dialog?.mode === 'edit' && (
                <CatalogDialog title="Editar tipo de quarto" onClose={() => setDialog(null)}>
                    <RoomTypeForm
                        action={`/cadastros/tipos-de-quartos/${dialog.roomType.id}`}
                        method="put"
                        roomType={dialog.roomType}
                        onCancel={() => setDialog(null)}
                    />
                </CatalogDialog>
            )}
            {dialog?.mode === 'view' && (
                <CatalogDialog title="Tipo de quarto" onClose={() => setDialog(null)}>
                    <dl className="motel-detail-list">
                        <div>
                            <dt>NOME</dt>
                            <dd>{dialog.roomType.name}</dd>
                        </div>
                        <div>
                            <dt>CAPACIDADE</dt>
                            <dd>
                                {dialog.roomType.capacity} {dialog.roomType.capacity === 1 ? 'pessoa' : 'pessoas'}
                            </dd>
                        </div>
                        <div>
                            <dt>DESCRIÇÃO</dt>
                            <dd>{dialog.roomType.description || '—'}</dd>
                        </div>
                    </dl>
                </CatalogDialog>
            )}
            {dialog?.mode === 'delete' && (
                <CatalogDialog title="Excluir tipo de quarto" onClose={() => setDialog(null)}>
                    <p>Excluir o tipo {dialog.roomType.name}? Esta ação não pode ser desfeita.</p>
                    <Form action={`/cadastros/tipos-de-quartos/${dialog.roomType.id}`} method="delete" className="motel-form-actions" onSuccess={() => setDialog(null)}>
                        {({ processing }) => (
                            <>
                                <button className="motel-secondary-button" type="button" onClick={() => setDialog(null)}>
                                    Cancelar
                                </button>
                                <button className="motel-danger-button" type="submit" disabled={processing}>
                                    {processing ? 'Excluindo...' : 'Excluir'}
                                </button>
                            </>
                        )}
                    </Form>
                </CatalogDialog>
            )}
        </MotelLayout>
    );
}

function RoomTypeForm({
    action,
    method,
    roomType,
    onCancel,
}: {
    action: string;
    method: 'post' | 'put';
    roomType?: RoomType;
    onCancel: () => void;
}) {
    return (
        <Form action={action} method={method} className="motel-form-grid" onSuccess={onCancel}>
            {({ errors, processing }) => (
                <>
                    <div className="motel-field">
                        <label htmlFor="nome">Nome</label>
                        <input id="nome" name="nome" defaultValue={roomType?.name ?? ''} required maxLength={255} />
                        {errors.nome && <p className="motel-field-error">{errors.nome}</p>}
                    </div>
                    <div className="motel-field">
                        <label htmlFor="capacidade">Capacidade</label>
                        <input
                            id="capacidade"
                            name="capacidade"
                            type="number"
                            min={1}
                            max={20}
                            defaultValue={roomType?.capacity ?? 2}
                            required
                        />
                        {errors.capacidade && <p className="motel-field-error">{errors.capacidade}</p>}
                    </div>
                    <div className="motel-field">
                        <label htmlFor="descricao">Descrição</label>
                        <textarea id="descricao" name="descricao" defaultValue={roomType?.description ?? ''} maxLength={1000} rows={3} />
                        {errors.descricao && <p className="motel-field-error">{errors.descricao}</p>}
                    </div>
                    <div className="motel-form-actions">
                        <button className="motel-secondary-button" type="button" onClick={onCancel}>
                            Cancelar
                        </button>
                        <button className="motel-primary-button" type="submit" disabled={processing}>
                            {processing ? 'Salvando...' : 'Salvar'}
                        </button>
                    </div>
                </>
            )}
        </Form>
    );
}
