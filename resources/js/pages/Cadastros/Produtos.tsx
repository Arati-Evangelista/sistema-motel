import { Form, router } from '@inertiajs/react';
import { useState, type FormEvent } from 'react';

import CatalogDialog from '@/components/CatalogDialog';
import TableActionButton from '@/components/TableActionButton';
import CatalogPagination from '@/components/CatalogPagination';
import MotelLayout from '@/layouts/MotelLayout';
import { formatMoney, formatQuantity } from '@/lib/money';

interface Product {
    id: number;
    name: string;
    categoryId: number | null;
    categoryName: string | null;
    price: string;
    stock: string;
    minimum: string;
    active: boolean;
}

interface Pagination {
    currentPage: number;
    lastPage: number;
    total: number;
    perPage: number;
}

interface Props {
    products: Product[];
    pagination: Pagination;
    search: string;
    categories: CategoryOption[];
}
interface CategoryOption {
    id: number;
    name: string;
    active: boolean;
}

type DialogState = { mode: 'create' } | { mode: 'view' | 'edit' | 'delete'; product: Product } | null;

export default function Produtos({ products, pagination, search, categories }: Props) {
    const [term, setTerm] = useState(search);
    const [dialog, setDialog] = useState<DialogState>(null);

    function submitSearch(event: FormEvent) {
        event.preventDefault();
        router.get('/estoque/produtos', { search: term }, { preserveState: true, replace: true });
    }

    return (
        <MotelLayout section="Estoque" page="Produtos">
            <section className="motel-page-heading">
                <div>
                    <p className="motel-eyebrow">ESTOQUE</p>
                    <h1>Produtos</h1>
                    <p className="motel-page-description">
                        Controle preço, estoque e disponibilidade dos itens de consumo.
                    </p>
                </div>
                <div className="motel-toolbar">
                    <form className="motel-search" onSubmit={submitSearch}>
                        <label className="sr-only" htmlFor="product-search">
                            Buscar produto
                        </label>
                        <input
                            id="product-search"
                            value={term}
                            onChange={(event) => setTerm(event.target.value)}
                            placeholder="Buscar por nome"
                        />
                    </form>
                    <button
                        className="motel-primary-button"
                        type="button"
                        onClick={() => setDialog({ mode: 'create' })}
                    >
                        Novo produto
                    </button>
                </div>
            </section>

            <div className="motel-table-wrap">
                <table className="motel-table">
                    <thead>
                        <tr>
                            <th>NOME</th>
                            <th>CATEGORIA</th>
                            <th>PREÇO</th>
                            <th>ESTOQUE</th>
                            <th>ESTOQUE MÍNIMO</th>
                            <th>SITUAÇÃO</th>
                            <th />
                        </tr>
                    </thead>
                    <tbody>
                        {products.length === 0 ? (
                            <tr>
                                <td colSpan={7}>Nenhum produto encontrado.</td>
                            </tr>
                        ) : (
                            products.map((product) => (
                                <tr key={product.id}>
                                    <td>
                                        <strong>{product.name}</strong>
                                    </td>
                                    <td>{product.categoryName ?? 'Sem categoria'}</td>
                                    <td>{formatMoney(product.price)}</td>
                                    <td>{formatQuantity(product.stock)}</td>
                                    <td>{formatQuantity(product.minimum)}</td>
                                    <td>{product.active ? 'Ativo' : 'Inativo'}</td>
                                    <td>
                                        <div className="motel-table-actions">
                                            <TableActionButton
                                                action="view"
                                                onClick={() => setDialog({ mode: 'view', product })}
                                            />
                                            <TableActionButton
                                                action="edit"
                                                onClick={() => setDialog({ mode: 'edit', product })}
                                            />
                                            <TableActionButton
                                                action="delete"
                                                onClick={() => setDialog({ mode: 'delete', product })}
                                            />
                                        </div>
                                    </td>
                                </tr>
                            ))
                        )}
                    </tbody>
                </table>
            </div>
            <CatalogPagination path="/estoque/produtos" search={search} pagination={pagination} />

            {dialog?.mode === 'create' && (
                <CatalogDialog title="Novo produto" onClose={() => setDialog(null)}>
                    <ProductForm action="/estoque/produtos" method="post" categories={categories} onCancel={() => setDialog(null)} />
                </CatalogDialog>
            )}
            {dialog?.mode === 'edit' && (
                <CatalogDialog title="Editar produto" onClose={() => setDialog(null)}>
                    <ProductForm
                        action={`/estoque/produtos/${dialog.product.id}`}
                        method="put"
                        product={dialog.product}
                        categories={categories}
                        onCancel={() => setDialog(null)}
                    />
                </CatalogDialog>
            )}
            {dialog?.mode === 'view' && (
                <CatalogDialog title="Produto" onClose={() => setDialog(null)}>
                    <dl className="motel-detail-list">
                        <div>
                            <dt>NOME</dt>
                            <dd>{dialog.product.name}</dd>
                        </div>
                        <div>
                            <dt>CATEGORIA</dt>
                            <dd>{dialog.product.categoryName ?? 'Sem categoria'}</dd>
                        </div>
                        <div>
                            <dt>PREÇO DE VENDA</dt>
                            <dd>{formatMoney(dialog.product.price)}</dd>
                        </div>
                        <div>
                            <dt>ESTOQUE ATUAL</dt>
                            <dd>{formatQuantity(dialog.product.stock)}</dd>
                        </div>
                        <div>
                            <dt>ESTOQUE MÍNIMO</dt>
                            <dd>{formatQuantity(dialog.product.minimum)}</dd>
                        </div>
                        <div>
                            <dt>SITUAÇÃO</dt>
                            <dd>{dialog.product.active ? 'Ativo' : 'Inativo'}</dd>
                        </div>
                    </dl>
                </CatalogDialog>
            )}
            {dialog?.mode === 'delete' && (
                <CatalogDialog title="Excluir produto" onClose={() => setDialog(null)}>
                    <p>Excluir o produto {dialog.product.name}? Esta ação não pode ser desfeita.</p>
                    <Form
                        action={`/estoque/produtos/${dialog.product.id}`}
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

function ProductForm({
    action,
    method,
    product,
    categories,
    onCancel,
}: {
    action: string;
    method: 'post' | 'put';
    product?: Product;
    categories: CategoryOption[];
    onCancel: () => void;
}) {
    return (
        <Form action={action} method={method} className="motel-form-grid" onSuccess={onCancel}>
            {({ errors, processing }) => (
                <>
                    <div className="motel-field">
                        <label htmlFor="nome">Nome</label>
                        <input id="nome" name="nome" defaultValue={product?.name ?? ''} required maxLength={255} />
                        {errors.nome && <p className="motel-field-error">{errors.nome}</p>}
                    </div>
                    <div className="motel-field">
                        <label htmlFor="product-category">Categoria</label>
                        <select
                            id="product-category"
                            name="product_category_id"
                            defaultValue={product?.categoryId?.toString() ?? ''}
                            required
                        >
                            <option value="">Selecione</option>
                            {categories.filter((category) => category.active).map((category) => (
                                <option key={category.id} value={category.id}>
                                    {category.name}
                                </option>
                            ))}
                        </select>
                        {errors.product_category_id && (
                            <p className="motel-field-error">{errors.product_category_id}</p>
                        )}
                    </div>
                    <div className="motel-field">
                        <label htmlFor="preco">Preço de venda</label>
                        <input
                            id="preco"
                            name="preco"
                            type="number"
                            min="0"
                            step="0.01"
                            defaultValue={product?.price ?? ''}
                            required
                        />
                        {errors.preco && <p className="motel-field-error">{errors.preco}</p>}
                    </div>
                    <div className="motel-field">
                        <label htmlFor="estoque_atual">Estoque atual</label>
                        <input
                            id="estoque_atual"
                            name="estoque_atual"
                            type="number"
                            min="0"
                            step="0.001"
                            defaultValue={product?.stock ?? '0'}
                            required
                        />
                        {errors.estoque_atual && <p className="motel-field-error">{errors.estoque_atual}</p>}
                    </div>
                    <div className="motel-field">
                        <label htmlFor="estoque_minimo">Estoque mínimo</label>
                        <input
                            id="estoque_minimo"
                            name="estoque_minimo"
                            type="number"
                            min="0"
                            step="0.001"
                            defaultValue={product?.minimum ?? '0'}
                            required
                        />
                        {errors.estoque_minimo && <p className="motel-field-error">{errors.estoque_minimo}</p>}
                    </div>
                    <div className="motel-field">
                        <label htmlFor="ativo">Situação</label>
                        <select id="ativo" name="ativo" defaultValue={product?.active === false ? '0' : '1'}>
                            <option value="1">Ativo</option>
                            <option value="0">Inativo</option>
                        </select>
                        {errors.ativo && <p className="motel-field-error">{errors.ativo}</p>}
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
