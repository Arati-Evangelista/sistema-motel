import { Form, router } from '@inertiajs/react';
import { useState, type FormEvent } from 'react';

import CatalogDialog from '@/components/CatalogDialog';
import TableActionButton from '@/components/TableActionButton';
import CatalogPagination from '@/components/CatalogPagination';
import MotelLayout from '@/layouts/MotelLayout';
import { formatMoney } from '@/lib/money';

interface Apartment {
    id: number;
    number: string;
    roomTypeId: number;
    roomTypeName: string;
    dailyRate: string;
    minutes: number;
    status: string;
    situation: string;
    notes: string | null;
}

interface RoomTypeOption {
    id: number;
    name: string;
}

interface Pagination {
    currentPage: number;
    lastPage: number;
    total: number;
    perPage: number;
}

interface Props {
    apartments: Apartment[];
    roomTypes: RoomTypeOption[];
    pagination: Pagination;
    search: string;
}

const statusLabels: Record<string, string> = {
    disponivel: 'Disponível',
    ocupado: 'Ocupado',
    limpeza: 'Limpeza',
    manutencao: 'Manutenção',
};

const situationLabels: Record<string, string> = {
    ativo: 'Ativo',
    inativo: 'Inativo',
};

type DialogState = { mode: 'create' } | { mode: 'view' | 'edit' | 'delete'; apartment: Apartment } | null;

export default function Apartamentos({ apartments, roomTypes, pagination, search }: Props) {
    const [term, setTerm] = useState(search);
    const [dialog, setDialog] = useState<DialogState>(null);

    function submitSearch(event: FormEvent) {
        event.preventDefault();
        router.get('/cadastros/apartamentos', { search: term }, { preserveState: true, replace: true });
    }

    return (
        <MotelLayout section="Cadastros" page="Apartamentos">
            <section className="motel-page-heading">
                <div>
                    <p className="motel-eyebrow">CADASTROS</p>
                    <h1>Apartamentos</h1>
                    <p className="motel-page-description">
                        Cadastre número, tipo, valor da diária, minutos, status e situação.
                    </p>
                </div>
                <div className="motel-toolbar">
                    <form className="motel-search" onSubmit={submitSearch}>
                        <label className="sr-only" htmlFor="apartment-search">
                            Buscar apartamento
                        </label>
                        <input
                            id="apartment-search"
                            value={term}
                            onChange={(event) => setTerm(event.target.value)}
                            placeholder="Buscar por número"
                        />
                    </form>
                    <button
                        className="motel-primary-button"
                        type="button"
                        onClick={() => setDialog({ mode: 'create' })}
                    >
                        Novo apartamento
                    </button>
                </div>
            </section>

            <div className="motel-table-wrap">
                <table className="motel-table">
                    <thead>
                        <tr>
                            <th>NÚMERO</th>
                            <th>TIPO</th>
                            <th>DIÁRIA</th>
                            <th>MINUTOS</th>
                            <th>STATUS</th>
                            <th>SITUAÇÃO</th>
                            <th />
                        </tr>
                    </thead>
                    <tbody>
                        {apartments.length === 0 ? (
                            <tr>
                                <td colSpan={7}>Nenhum apartamento encontrado.</td>
                            </tr>
                        ) : (
                            apartments.map((apartment) => (
                                <tr key={apartment.id}>
                                    <td>
                                        <strong>{apartment.number}</strong>
                                    </td>
                                    <td>{apartment.roomTypeName}</td>
                                    <td>{formatMoney(apartment.dailyRate)}</td>
                                    <td>{apartment.minutes}</td>
                                    <td>{statusLabels[apartment.status] ?? apartment.status}</td>
                                    <td>{situationLabels[apartment.situation] ?? apartment.situation}</td>
                                    <td>
                                        <div className="motel-table-actions">
                                            <TableActionButton
                                                action="view"
                                                onClick={() => setDialog({ mode: 'view', apartment })}
                                            />
                                            <TableActionButton
                                                action="edit"
                                                onClick={() => setDialog({ mode: 'edit', apartment })}
                                            />
                                            <TableActionButton
                                                action="delete"
                                                onClick={() => setDialog({ mode: 'delete', apartment })}
                                            />
                                        </div>
                                    </td>
                                </tr>
                            ))
                        )}
                    </tbody>
                </table>
            </div>
            <CatalogPagination path="/cadastros/apartamentos" search={search} pagination={pagination} />

            {dialog?.mode === 'create' && (
                <CatalogDialog title="Novo apartamento" onClose={() => setDialog(null)}>
                    <ApartmentForm
                        action="/cadastros/apartamentos"
                        method="post"
                        roomTypes={roomTypes}
                        onCancel={() => setDialog(null)}
                    />
                </CatalogDialog>
            )}
            {dialog?.mode === 'edit' && (
                <CatalogDialog title="Editar apartamento" onClose={() => setDialog(null)}>
                    <ApartmentForm
                        action={`/cadastros/apartamentos/${dialog.apartment.id}`}
                        method="put"
                        roomTypes={roomTypes}
                        apartment={dialog.apartment}
                        onCancel={() => setDialog(null)}
                    />
                </CatalogDialog>
            )}
            {dialog?.mode === 'view' && (
                <CatalogDialog title="Apartamento" onClose={() => setDialog(null)}>
                    <dl className="motel-detail-list">
                        <div>
                            <dt>NÚMERO</dt>
                            <dd>{dialog.apartment.number}</dd>
                        </div>
                        <div>
                            <dt>TIPO DE APARTAMENTO</dt>
                            <dd>{dialog.apartment.roomTypeName}</dd>
                        </div>
                        <div>
                            <dt>VALOR DA DIÁRIA</dt>
                            <dd>{formatMoney(dialog.apartment.dailyRate)}</dd>
                        </div>
                        <div>
                            <dt>MINUTOS</dt>
                            <dd>{dialog.apartment.minutes}</dd>
                        </div>
                        <div>
                            <dt>STATUS</dt>
                            <dd>{statusLabels[dialog.apartment.status] ?? dialog.apartment.status}</dd>
                        </div>
                        <div>
                            <dt>SITUAÇÃO</dt>
                            <dd>{situationLabels[dialog.apartment.situation] ?? dialog.apartment.situation}</dd>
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
            {dialog?.mode === 'delete' && (
                <CatalogDialog title="Excluir apartamento" onClose={() => setDialog(null)}>
                    <p>Excluir o apartamento {dialog.apartment.number}? Esta ação não pode ser desfeita.</p>
                    <Form
                        action={`/cadastros/apartamentos/${dialog.apartment.id}`}
                        method="delete"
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

function ApartmentForm({
    action,
    method,
    roomTypes,
    apartment,
    onCancel,
}: {
    action: string;
    method: 'post' | 'put';
    roomTypes: RoomTypeOption[];
    apartment?: Apartment;
    onCancel: () => void;
}) {
    const [status, setStatus] = useState(apartment?.status ?? 'disponivel');

    return (
        <Form action={action} method={method} className="motel-form-grid" onSuccess={onCancel}>
            {({ errors, processing }) => (
                <>
                    <div className="motel-field">
                        <label htmlFor="numero">Número do apartamento</label>
                        <input
                            id="numero"
                            name="numero"
                            defaultValue={apartment?.number ?? ''}
                            required
                            maxLength={50}
                        />
                        {errors.numero && <p className="motel-field-error">{errors.numero}</p>}
                    </div>
                    <div className="motel-field">
                        <label htmlFor="room_type_id">Tipo de apartamento</label>
                        <select
                            id="room_type_id"
                            name="room_type_id"
                            defaultValue={apartment?.roomTypeId ?? ''}
                            required
                        >
                            <option value="">Selecione</option>
                            {roomTypes.map((roomType) => (
                                <option key={roomType.id} value={roomType.id}>
                                    {roomType.name}
                                </option>
                            ))}
                        </select>
                        {errors.room_type_id && <p className="motel-field-error">{errors.room_type_id}</p>}
                    </div>
                    <div className="motel-field">
                        <label htmlFor="valor_diaria">Valor da diária</label>
                        <input
                            id="valor_diaria"
                            name="valor_diaria"
                            type="number"
                            min="0"
                            step="0.01"
                            defaultValue={apartment?.dailyRate ?? ''}
                            required
                        />
                        {errors.valor_diaria && <p className="motel-field-error">{errors.valor_diaria}</p>}
                    </div>
                    <div className="apartment-form-trio">
                        <div className="motel-field">
                            <label htmlFor="minutos">Minutos</label>
                            <input
                                id="minutos"
                                name="minutos"
                                type="number"
                                min={1}
                                max={1440}
                                defaultValue={apartment?.minutes ?? 1440}
                                required
                            />
                            {errors.minutos && <p className="motel-field-error">{errors.minutos}</p>}
                        </div>
                        <div className="motel-field">
                            <label htmlFor="status">Status</label>
                            <select
                                id="status"
                                name="status"
                                value={status}
                                onChange={(event) => setStatus(event.target.value)}
                                required
                            >
                                <option value="disponivel">Disponível</option>
                                <option value="ocupado">Ocupado</option>
                                <option value="limpeza">Limpeza</option>
                                <option value="manutencao">Manutenção</option>
                            </select>
                            {errors.status && <p className="motel-field-error">{errors.status}</p>}
                        </div>
                        <div className="motel-field">
                            <label htmlFor="situacao">Situação</label>
                            <select
                                id="situacao"
                                name="situacao"
                                defaultValue={apartment?.situation ?? 'ativo'}
                                required
                            >
                                <option value="ativo">Ativo</option>
                                <option value="inativo">Inativo</option>
                            </select>
                            {errors.situacao && <p className="motel-field-error">{errors.situacao}</p>}
                        </div>
                    </div>
                    {status === 'manutencao' && (
                        <div className="motel-field is-wide">
                            <label htmlFor="observacao">Observação da manutenção</label>
                            <textarea
                                id="observacao"
                                name="observacao"
                                defaultValue={apartment?.notes ?? ''}
                                rows={3}
                                maxLength={500}
                                placeholder="Descreva o motivo ou serviço de manutenção..."
                            />
                            {errors.observacao && <p className="motel-field-error">{errors.observacao}</p>}
                        </div>
                    )}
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
