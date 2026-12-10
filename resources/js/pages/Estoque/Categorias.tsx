import { Form, router } from '@inertiajs/react';
import { useState, type FormEvent } from 'react';

import CatalogDialog from '@/components/CatalogDialog';
import CatalogPagination from '@/components/CatalogPagination';
import TableActionButton from '@/components/TableActionButton';
import MotelLayout from '@/layouts/MotelLayout';

interface Category {
    id: number;
    name: string;
    active: boolean;
}

interface Pagination {
    currentPage: number;
    lastPage: number;
    total: number;
    perPage: number;
}

interface Props {
    categories: Category[];
    pagination: Pagination;
    search: string;
}

type DialogState =
    | { mode: 'create' }
    | { mode: 'view' | 'edit' | 'delete'; category: Category }
    | null;

export default function Categorias({ categories, pagination, search }: Props) {
    const [term, setTerm] = useState(search);
    const [dialog, setDialog] = useState<DialogState>(null);

    function submitSearch(event: FormEvent) {
        event.preventDefault();
        router.get('/estoque/categorias', { search: term }, { preserveState: true, replace: true });
    }

    return (
        <MotelLayout section="Estoque" page="Categorias">
            <section className="motel-page-heading">
                <div>
                    <p className="motel-eyebrow">ESTOQUE</p>
                    <h1>Categorias</h1>
                    <p className="motel-page-description">Cadastre categorias para organizar os produtos.</p>
                </div>
                <div className="motel-toolbar">
                    <form className="motel-search" onSubmit={submitSearch}>
                        <label className="sr-only" htmlFor="category-search">Buscar categoria</label>
                        <input
                            id="category-search"
                            value={term}
                            onChange={(event) => setTerm(event.target.value)}
                            placeholder="Buscar por nome"
                        />
                    </form>
                    <button className="motel-primary-button" type="button" onClick={() => setDialog({ mode: 'create' })}>
                        Nova categoria
                    </button>
                </div>
            </section>

            <div className="motel-table-wrap">
                <table className="motel-table">
                    <thead>
                        <tr><th>NOME</th><th>SITUAÇÃO</th><th /></tr>
                    </thead>
                    <tbody>
                        {categories.length === 0 ? (
                            <tr><td colSpan={3}>Nenhuma categoria encontrada.</td></tr>
                        ) : categories.map((category) => (
                            <tr key={category.id}>
                                <td><strong>{category.name}</strong></td>
                                <td>{category.active ? 'Ativa' : 'Inativa'}</td>
                                <td>
                                    <div className="motel-table-actions">
                                        <TableActionButton action="view" onClick={() => setDialog({ mode: 'view', category })} />
                                        <TableActionButton action="edit" onClick={() => setDialog({ mode: 'edit', category })} />
                                        <TableActionButton action="delete" onClick={() => setDialog({ mode: 'delete', category })} />
                                    </div>
                                </td>
                            </tr>
                        ))}
                    </tbody>
                </table>
            </div>
            <CatalogPagination path="/estoque/categorias" search={search} pagination={pagination} />

            {dialog?.mode === 'create' && (
                <CatalogDialog title="Nova categoria" onClose={() => setDialog(null)}>
                    <CategoryForm action="/estoque/categorias" method="post" onCancel={() => setDialog(null)} />
                </CatalogDialog>
            )}
            {dialog?.mode === 'edit' && (
                <CatalogDialog title="Editar categoria" onClose={() => setDialog(null)}>
                    <CategoryForm
                        action={`/estoque/categorias/${dialog.category.id}`}
                        method="put"
                        category={dialog.category}
                        onCancel={() => setDialog(null)}
                    />
                </CatalogDialog>
            )}
            {dialog?.mode === 'view' && (
                <CatalogDialog title="Categoria" onClose={() => setDialog(null)}>
                    <dl className="motel-detail-list">
                        <div><dt>NOME</dt><dd>{dialog.category.name}</dd></div>
                        <div><dt>SITUAÇÃO</dt><dd>{dialog.category.active ? 'Ativa' : 'Inativa'}</dd></div>
                    </dl>
                </CatalogDialog>
            )}
            {dialog?.mode === 'delete' && (
                <CatalogDialog title="Excluir categoria" onClose={() => setDialog(null)}>
                    <p>Excluir a categoria {dialog.category.name}? Esta ação não pode ser desfeita.</p>
                    <Form
                        action={`/estoque/categorias/${dialog.category.id}`}
                        method="delete"
                        className="motel-form-actions"
                        onSuccess={() => setDialog(null)}
                    >
                        {({ processing }) => (
                            <>
                                <button className="motel-secondary-button" type="button" onClick={() => setDialog(null)}>Cancelar</button>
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

function CategoryForm({
    action,
    method,
    category,
    onCancel,
}: {
    action: string;
    method: 'post' | 'put';
    category?: Category;
    onCancel: () => void;
}) {
    return (
        <Form action={action} method={method} className="motel-form-grid" onSuccess={onCancel}>
            {({ errors, processing }) => (
                <>
                    <div className="motel-field">
                        <label htmlFor="category-name">Nome</label>
                        <input
                            id="category-name"
                            name="nome"
                            defaultValue={category?.name ?? ''}
                            required
                            maxLength={255}
                        />
                        {errors.nome && <p className="motel-field-error">{errors.nome}</p>}
                    </div>
                    <div className="motel-field">
                        <label htmlFor="category-active">Situação</label>
                        <select
                            id="category-active"
                            name="ativo"
                            defaultValue={category?.active === false ? '0' : '1'}
                        >
                            <option value="1">Ativa</option>
                            <option value="0">Inativa</option>
                        </select>
                    </div>
                    <div className="motel-form-actions">
                        <button className="motel-secondary-button" type="button" onClick={onCancel}>Cancelar</button>
                        <button className="motel-primary-button" type="submit" disabled={processing}>
                            {processing ? 'Salvando...' : 'Salvar'}
                        </button>
                    </div>
                </>
            )}
        </Form>
    );
}
