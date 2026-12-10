import { Form } from '@inertiajs/react';
import { useState } from 'react';

import CatalogDialog from '@/components/CatalogDialog';
import CatalogPagination from '@/components/CatalogPagination';
import MotelLayout from '@/layouts/MotelLayout';
import { formatQuantity } from '@/lib/money';

interface StockProduct {
    id: number;
    name: string;
    stock: string;
    active: boolean;
}

interface Supplier {
    id: number;
    name: string;
    active: boolean;
}

interface Movement {
    id: number;
    productName: string;
    kind: 'entrada' | 'saida' | 'ajuste' | 'consumo';
    quantity: string;
    previousBalance: string;
    newBalance: string;
    supplierName: string | null;
    note: string | null;
    createdAt: string;
}

interface Props {
    movements: Movement[];
    products: StockProduct[];
    suppliers: Supplier[];
    pagination: Pagination;
}

interface Pagination {
    currentPage: number;
    lastPage: number;
    total: number;
    perPage: number;
}

const labels: Record<Movement['kind'], string> = {
    entrada: 'Entrada',
    saida: 'Saída',
    ajuste: 'Ajuste',
    consumo: 'Consumo',
};

export default function Movimentacoes({ movements, products, suppliers, pagination }: Props) {
    const [open, setOpen] = useState(false);

    return (
        <MotelLayout section="Estoque" page="Movimentações">
            <section className="motel-page-heading">
                <div>
                    <p className="motel-eyebrow">ESTOQUE</p>
                    <h1>Movimentações</h1>
                    <p className="motel-page-description">Registre entradas, saídas, ajustes e consumos.</p>
                </div>
                <CatalogPagination path="/estoque/movimentacoes" search="" pagination={pagination} />
                <button className="motel-primary-button" type="button" onClick={() => setOpen(true)}>
                    Nova movimentação
                </button>
            </section>

            <div className="motel-table-wrap">
                <table className="motel-table">
                    <thead>
                        <tr>
                            <th>DATA</th>
                            <th>PRODUTO</th>
                            <th>TIPO</th>
                            <th>QUANTIDADE</th>
                            <th>SALDO</th>
                            <th>FORNECEDOR</th>
                        </tr>
                    </thead>
                    <tbody>
                        {movements.length === 0 ? (
                            <tr><td colSpan={6}>Nenhuma movimentação registrada.</td></tr>
                        ) : movements.map((movement) => (
                            <tr key={movement.id}>
                                <td>{movement.createdAt}</td>
                                <td><strong>{movement.productName}</strong></td>
                                <td>{labels[movement.kind]}</td>
                                <td>{formatQuantity(movement.quantity)}</td>
                                <td>{formatQuantity(movement.previousBalance)} → {formatQuantity(movement.newBalance)}</td>
                                <td>{movement.supplierName ?? '—'}</td>
                            </tr>
                        ))}
                    </tbody>
                </table>
            </div>

            {open && (
                <CatalogDialog title="Nova movimentação" onClose={() => setOpen(false)}>
                    <Form action="/estoque/movimentacoes" method="post" className="motel-form-grid" onSuccess={() => setOpen(false)}>
                        {({ errors, processing }) => (
                            <>
                                <div className="motel-field">
                                    <label htmlFor="stock-product">Produto</label>
                                    <select id="stock-product" name="product_id" required>
                                        <option value="">Selecione</option>
                                        {products.filter((product) => product.active).map((product) => (
                                            <option key={product.id} value={product.id}>{product.name}</option>
                                        ))}
                                    </select>
                                    {errors.product_id && <p className="motel-field-error">{errors.product_id}</p>}
                                </div>
                                <div className="motel-field">
                                    <label htmlFor="stock-kind">Tipo</label>
                                    <select id="stock-kind" name="tipo" defaultValue="entrada" required>
                                        <option value="entrada">Entrada</option>
                                        <option value="saida">Saída</option>
                                        <option value="ajuste">Ajuste para quantidade informada</option>
                                        <option value="consumo">Consumo interno</option>
                                    </select>
                                </div>
                                <div className="motel-field">
                                    <label htmlFor="stock-quantity">Quantidade</label>
                                    <input id="stock-quantity" name="quantidade" type="number" min="0" step="0.001" required />
                                    {errors.quantidade && <p className="motel-field-error">{errors.quantidade}</p>}
                                </div>
                                <div className="motel-field">
                                    <label htmlFor="stock-unit-cost">Custo unitário</label>
                                    <input
                                        id="stock-unit-cost"
                                        name="valor_unitario"
                                        type="number"
                                        min="0"
                                        step="0.01"
                                    />
                                    {errors.valor_unitario && (
                                        <p className="motel-field-error">{errors.valor_unitario}</p>
                                    )}
                                </div>
                                <div className="motel-field">
                                    <label htmlFor="stock-supplier">Fornecedor</label>
                                    <select id="stock-supplier" name="supplier_id" defaultValue="">
                                        <option value="">Sem fornecedor</option>
                                        {suppliers.filter((supplier) => supplier.active).map((supplier) => (
                                            <option key={supplier.id} value={supplier.id}>{supplier.name}</option>
                                        ))}
                                    </select>
                                </div>
                                <div className="motel-field">
                                    <label htmlFor="stock-note">Observação</label>
                                    <input id="stock-note" name="observacao" maxLength={1000} />
                                </div>
                                <div className="motel-form-actions">
                                    <button className="motel-secondary-button" type="button" onClick={() => setOpen(false)}>Cancelar</button>
                                    <button className="motel-primary-button" type="submit" disabled={processing}>
                                        {processing ? 'Salvando...' : 'Registrar'}
                                    </button>
                                </div>
                            </>
                        )}
                    </Form>
                </CatalogDialog>
            )}
        </MotelLayout>
    );
}
