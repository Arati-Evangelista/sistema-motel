import { Form, router } from '@inertiajs/react';
import { useState, type FormEvent } from 'react';

import CatalogDialog from '@/components/CatalogDialog';
import CatalogPagination from '@/components/CatalogPagination';
import TableActionButton from '@/components/TableActionButton';
import MotelLayout from '@/layouts/MotelLayout';

interface Category {
    id: number;
    kind: 'receita' | 'despesa';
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
    kind: string;
}

type DialogState =
    | { mode: 'create' }
    | { mode: 'view' | 'edit' | 'delete'; category: Category }
    | null;

const kindLabels = { receita: 'Receita', despesa: 'Despesa' };

export default function CategoriasFinanceiras({ categories, pagination, search, kind }: Props) {
    const [term, setTerm] = useState(search);
    const [kindFilter, setKindFilter] = useState(kind);
    const [dialog, setDialog] = useState<DialogState>(null);

    function submitFilters(event: FormEvent) {
        event.preventDefault();
        router.get('/financeiro/categorias', { search: term, kind: kindFilter }, { preserveState: true, replace: true });
    }

    return (
        <MotelLayout section="Financeiro" page="Categorias">
            <section className="motel-page-heading">
                <div>
                    <p className="motel-eyebrow">FINANCEIRO</p>
                    <h1>Categorias</h1>
                    <p className="motel-page-description">Cadastre categorias para receitas e despesas.</p>
                </div>
                <div className="motel-toolbar">
                    <form className="motel-search" onSubmit={submitFilters}>
                        <label className="sr-only" htmlFor="finance-category-search">Buscar categoria</label>
                        <input
                            id="finance-category-search"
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

            <div className="motel-field" style={{ maxWidth: 240, marginBottom: 16 }}>
                <label htmlFor="finance-category-kind-filter">Tipo</label>
                <select
                    id="finance-category-kind-filter"
                    value={kindFilter}
                    onChange={(event) => {
                        const value = event.target.value;
                        setKindFilter(value);
                        router.get('/financeiro/categorias', { search: term, kind: value }, { preserveState: true, replace: true });
                    }}
                >
                    <option value="">Todas</option>
                    <option value="receita">Receitas</option>
                    <option value="despesa">Despesas</option>
                </select>
            </div>

            <div className="motel-table-wrap">
                <table className="motel-table">
                    <thead>
                        <tr><th>NOME</th><th>TIPO</th><th>SITUAÇÃO</th><th /></tr>
                    </thead>
                    <tbody>
                        {categories.length === 0 ? (
                            <tr><td colSpan={4}>Nenhuma categoria encontrada.</td></tr>
                        ) : categories.map((category) => (
                            <tr key={category.id}>
                                <td><strong>{category.name}</strong></td>
                                <td>{kindLabels[category.kind]}</td>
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
            <CatalogPagination
                path="/financeiro/categorias"
                search={search}
                params={{ kind }}
                pagination={pagination}
            />

            {dialog?.mode === 'create' && (
                <CatalogDialog title="Nova categoria" onClose={() => setDialog(null)}>
                    <CategoryForm action="/financeiro/categorias" method="post" onCancel={() => setDialog(null)} />
                </CatalogDialog>
            )}
            {dialog?.mode === 'edit' && (
                <CatalogDialog title="Editar categoria" onClose={() => setDialog(null)}>
                    <CategoryForm
                        action={`/financeiro/categorias/${dialog.category.id}`}
                        method="put"
                        category={dialog.category}
                        onCancel={() => setDialog(null)}
                    />
                </CatalogDialog>
            )}
            {dialog?.mode === 'view' && (
                <CatalogDialog title="Categoria financeira" onClose={() => setDialog(null)}>
                    <dl className="motel-detail-list">
                        <div><dt>NOME</dt><dd>{dialog.category.name}</dd></div>
                        <div><dt>TIPO</dt><dd>{kindLabels[dialog.category.kind]}</dd></div>
                        <div><dt>SITUAÇÃO</dt><dd>{dialog.category.active ? 'Ativa' : 'Inativa'}</dd></div>
                    </dl>
                </CatalogDialog>
            )}
            {dialog?.mode === 'delete' && (
                <CatalogDialog title="Excluir categoria" onClose={() => setDialog(null)}>
                    <p>Excluir a categoria {dialog.category.name}? Esta ação não pode ser desfeita.</p>
                    <Form
                        action={`/financeiro/categorias/${dialog.category.id}`}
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
                        <label htmlFor="finance-category-name">Nome</label>
                        <input
                            id="finance-category-name"
                            name="nome"
                            defaultValue={category?.name ?? ''}
                            required
                            maxLength={255}
                        />
                        {errors.nome && <p className="motel-field-error">{errors.nome}</p>}
                    </div>
                    <div className="motel-field">
                        <label htmlFor="finance-category-type">Tipo</label>
                        <select id="finance-category-type" name="tipo" defaultValue={category?.kind ?? 'despesa'} required>
                            <option value="receita">Receita</option>
                            <option value="despesa">Despesa</option>
                        </select>
                        {errors.tipo && <p className="motel-field-error">{errors.tipo}</p>}
                    </div>
                    <div className="motel-field">
                        <label htmlFor="finance-category-active">Situação</label>
                        <select
                            id="finance-category-active"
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
