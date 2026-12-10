import { Link } from '@inertiajs/react';

import CatalogPagination from '@/components/CatalogPagination';
import MotelLayout from '@/layouts/MotelLayout';
import { formatMoney, formatQuantity } from '@/lib/money';

interface StockProduct {
    id: number;
    name: string;
    category: string;
    price: string;
    stock: string;
    minimum: string;
    lowStock: boolean;
    active: boolean;
}

interface Props {
    products: StockProduct[];
    suppliers: unknown[];
    movements: unknown[];
    lowStockCount: number;
    pagination: Pagination;
}

interface Pagination {
    currentPage: number;
    lastPage: number;
    total: number;
    perPage: number;
}

export default function Estoque({ products, lowStockCount, pagination }: Props) {
    return (
        <MotelLayout section="Estoque" page="Painel">
            <section className="motel-page-heading">
                <div>
                    <p className="motel-eyebrow">ESTOQUE</p>
                    <h1>Controle de estoque</h1>
                    <p className="motel-page-description">
                        Consulte os saldos e acesse os cadastros do módulo.
                    </p>
                </div>
                <CatalogPagination path="/estoque" search="" pagination={pagination} />
            </section>

            <section className="apartment-status-bar" aria-label="Resumo do estoque">
                <div className="apartment-status-chip">
                    <strong>{products.length}</strong>
                    <span>Produtos</span>
                </div>
                <div className="apartment-status-chip">
                    <strong>{lowStockCount}</strong>
                    <span>Abaixo do mínimo</span>
                </div>
            </section>

            <div className="motel-stock-links">
                <Link href="/estoque/produtos" className="motel-primary-button">
                    Produtos
                </Link>
                <Link href="/estoque/movimentacoes" className="motel-primary-button">
                    Movimentações
                </Link>
                <Link href="/estoque/fornecedores" className="motel-primary-button">
                    Fornecedores
                </Link>
            </div>

            <div className="motel-table-wrap">
                <table className="motel-table">
                    <thead>
                        <tr>
                            <th>PRODUTO</th>
                            <th>PREÇO</th>
                            <th>ESTOQUE</th>
                            <th>MÍNIMO</th>
                            <th>SITUAÇÃO</th>
                        </tr>
                    </thead>
                    <tbody>
                        {products.length === 0 ? (
                            <tr>
                                <td colSpan={5}>Nenhum produto cadastrado.</td>
                            </tr>
                        ) : (
                            products.map((product) => (
                                <tr key={product.id}>
                                    <td><strong>{product.name}</strong></td>
                                    <td>{formatMoney(product.price)}</td>
                                    <td>{formatQuantity(product.stock)}</td>
                                    <td>{formatQuantity(product.minimum)}</td>
                                    <td>
                                        {product.lowStock ? (
                                            <span className="motel-field-error">Abaixo do mínimo</span>
                                        ) : (
                                            'Estoque normal'
                                        )}
                                    </td>
                                </tr>
                            ))
                        )}
                    </tbody>
                </table>
            </div>
        </MotelLayout>
    );
}
