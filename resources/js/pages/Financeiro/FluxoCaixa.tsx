import { Form, Link, router } from '@inertiajs/react';
import { useState, type FormEvent } from 'react';

import CatalogDialog from '@/components/CatalogDialog';
import CatalogPagination from '@/components/CatalogPagination';
import TableActionButton from '@/components/TableActionButton';
import MotelLayout from '@/layouts/MotelLayout';
import { formatMoney } from '@/lib/money';

interface CashRegisterView {
    id: number;
    operator: string;
    openedAt: string;
    initialBalance: string;
    expectedCash: string;
    totalEntries: string;
    totalExits: string;
}

interface Kpis {
    totalReceitas: string;
    totalDespesas: string;
    saldoLiquido: string;
    aReceberPeriodo: string;
    aPagarPeriodo: string;
}

interface PaymentSummaryRow {
    formaPagamento: string;
    label: string;
    entradas: string;
    saidas: string;
    saldo: string;
}

interface CategorySummaryRow {
    categoryId: number | null;
    categoryName: string;
    kind: 'entrada' | 'saida';
    total: string;
    count: number;
}

interface CategoryOption {
    id: number;
    nome: string;
    tipo: 'receita' | 'despesa';
}

interface MovementRow {
    id: number;
    kind: 'entrada' | 'saida';
    origin: string;
    originKey: string;
    description: string;
    category: string;
    paymentMethod: string;
    paymentMethodKey: string;
    amount: string;
    occurredAt: string;
    notes: string | null;
    canDelete: boolean;
}

interface Pagination {
    currentPage: number;
    lastPage: number;
    total: number;
    perPage: number;
}

interface Filters {
    search: string;
    kind: string;
    categoryId: string;
    formaPagamento: string;
    inicio: string;
    fim: string;
}

interface Props {
    cashRegister: CashRegisterView | null;
    kpis: Kpis;
    paymentSummary: PaymentSummaryRow[];
    categorySummary: CategorySummaryRow[];
    movements: MovementRow[];
    pagination: Pagination;
    categories: CategoryOption[];
    today: string;
    filters: Filters;
}

type DialogState =
    | { mode: 'open' }
    | { mode: 'close' }
    | { mode: 'create' }
    | { mode: 'view' | 'delete'; movement: MovementRow }
    | null;

function formatDateBr(iso: string): string {
    const parts = iso.split('-');
    if (parts.length !== 3) {
        return iso;
    }
    return `${parts[2]}/${parts[1]}/${parts[0]}`;
}

export default function FluxoCaixa({
    cashRegister,
    kpis,
    paymentSummary,
    categorySummary,
    movements,
    pagination,
    categories,
    today,
    filters,
}: Props) {
    const [search, setSearch] = useState(filters.search);
    const [kind, setKind] = useState(filters.kind);
    const [categoryId, setCategoryId] = useState(filters.categoryId);
    const [formaPagamento, setFormaPagamento] = useState(filters.formaPagamento);
    const [inicio, setInicio] = useState(filters.inicio);
    const [fim, setFim] = useState(filters.fim);
    const [dialog, setDialog] = useState<DialogState>(null);
    const [movementType, setMovementType] = useState<'receita_avulsa' | 'despesa_avulsa' | 'suprimento' | 'sangria'>(
        'despesa_avulsa',
    );

    function applyFilters(event: FormEvent) {
        event.preventDefault();
        router.get(
            '/financeiro',
            {
                search,
                kind,
                category_id: categoryId,
                forma_pagamento: formaPagamento,
                inicio,
                fim,
            },
            { preserveState: true, replace: true },
        );
    }

    const expectedCategoryKind =
        movementType === 'receita_avulsa' || movementType === 'suprimento' ? 'receita' : 'despesa';
    const filteredCategories = categories.filter((category) => category.tipo === expectedCategoryKind);

    return (
        <MotelLayout section="Financeiro" page="Fluxo de caixa">
            <section className="motel-page-heading">
                <div>
                    <p className="motel-eyebrow">FINANCEIRO</p>
                    <h1>Fluxo de caixa</h1>
                    <p className="motel-page-description">
                        Acompanhe o turno de caixa, entradas, saídas por categoria e conciliação de pagamentos.
                    </p>
                </div>
                <div className="finance-heading-actions no-print">
                    {!cashRegister && (
                        <button
                            className="motel-primary-button"
                            type="button"
                            onClick={() => setDialog({ mode: 'open' })}
                        >
                            Abrir caixa
                        </button>
                    )}
                    <button
                        className="motel-primary-button"
                        type="button"
                        onClick={() => setDialog({ mode: 'create' })}
                    >
                        Novo lançamento
                    </button>
                    <Link
                        href={`/financeiro/relatorios?tipo=fluxo_caixa&inicio=${inicio}&fim=${fim}`}
                        className="motel-secondary-button"
                    >
                        Relatórios e impressão
                    </Link>
                    <button className="motel-secondary-button" type="button" onClick={() => window.print()}>
                        Imprimir
                    </button>
                </div>
            </section>

            <section
                className={cashRegister ? 'finance-register is-open' : 'finance-register'}
                aria-label="Turno de caixa"
            >
                <div className="finance-register-status">
                    <span className="finance-status-dot" aria-hidden="true" />
                    <div>
                        <p className="motel-eyebrow">TURNO DE CAIXA</p>
                        <h2>{cashRegister ? 'Caixa aberto' : 'Nenhum turno aberto'}</h2>
                        <p>
                            {cashRegister
                                ? `Operador: ${cashRegister.operator} • Entradas: ${formatMoney(cashRegister.totalEntries)} • Saídas: ${formatMoney(cashRegister.totalExits)}`
                                : 'Você pode lançar movimentações livremente ou abrir um turno para controlar o dinheiro em gaveta.'}
                        </p>
                    </div>
                </div>
                {cashRegister ? (
                    <>
                        <div className="finance-register-metric">
                            <span>Fundo inicial</span>
                            <strong>{formatMoney(cashRegister.initialBalance)}</strong>
                        </div>
                        <div className="finance-register-metric">
                            <span>Esperado em dinheiro</span>
                            <strong>{formatMoney(cashRegister.expectedCash)}</strong>
                        </div>
                        <button
                            className="motel-danger-button no-print"
                            type="button"
                            onClick={() => setDialog({ mode: 'close' })}
                        >
                            Fechar caixa
                        </button>
                    </>
                ) : (
                    <button
                        className="motel-secondary-button no-print"
                        type="button"
                        onClick={() => setDialog({ mode: 'open' })}
                    >
                        Abrir turno agora
                    </button>
                )}
            </section>

            <section className="finance-kpis finance-kpis-five" aria-label="Indicadores do período">
                <article className="finance-kpi-card">
                    <span>Entradas</span>
                    <strong>{formatMoney(kpis.totalReceitas)}</strong>
                    <small>Recebido no período</small>
                </article>
                <article className="finance-kpi-card">
                    <span>Saídas</span>
                    <strong>{formatMoney(kpis.totalDespesas)}</strong>
                    <small>Pago no período</small>
                </article>
                <article className="finance-kpi-card is-highlight">
                    <span>Saldo líquido</span>
                    <strong>{formatMoney(kpis.saldoLiquido)}</strong>
                    <small>Entradas menos saídas</small>
                </article>
                <article className="finance-kpi-card">
                    <span>A receber</span>
                    <strong>{formatMoney(kpis.aReceberPeriodo)}</strong>
                    <small>Em aberto no período</small>
                </article>
                <article className="finance-kpi-card">
                    <span>A pagar</span>
                    <strong>{formatMoney(kpis.aPagarPeriodo)}</strong>
                    <small>Em aberto no período</small>
                </article>
            </section>

            <form className="motel-finance-filters no-print" onSubmit={applyFilters}>
                <div className="motel-field">
                    <label htmlFor="cf-search">Buscar</label>
                    <input
                        id="cf-search"
                        value={search}
                        onChange={(event) => setSearch(event.target.value)}
                        placeholder="Descrição, categoria ou origem"
                    />
                </div>
                <div className="motel-field">
                    <label htmlFor="cf-kind">Tipo</label>
                    <select id="cf-kind" value={kind} onChange={(event) => setKind(event.target.value)}>
                        <option value="">Todos</option>
                        <option value="entrada">Entradas</option>
                        <option value="saida">Saídas</option>
                    </select>
                </div>
                <div className="motel-field">
                    <label htmlFor="cf-category">Categoria</label>
                    <select id="cf-category" value={categoryId} onChange={(event) => setCategoryId(event.target.value)}>
                        <option value="">Todas</option>
                        {categories.map((category) => (
                            <option key={category.id} value={category.id}>
                                {category.nome} ({category.tipo === 'receita' ? 'Receita' : 'Despesa'})
                            </option>
                        ))}
                    </select>
                </div>
                <div className="motel-field">
                    <label htmlFor="cf-payment">Pagamento</label>
                    <select
                        id="cf-payment"
                        value={formaPagamento}
                        onChange={(event) => setFormaPagamento(event.target.value)}
                    >
                        <option value="">Todas</option>
                        <option value="dinheiro">Dinheiro</option>
                        <option value="pix">Pix</option>
                        <option value="debito">Débito</option>
                        <option value="credito">Crédito</option>
                        <option value="transferencia">Transferência</option>
                    </select>
                </div>
                <div className="motel-field">
                    <label htmlFor="cf-start">Início</label>
                    <input
                        id="cf-start"
                        type="date"
                        value={inicio}
                        onChange={(event) => setInicio(event.target.value)}
                    />
                </div>
                <div className="motel-field">
                    <label htmlFor="cf-end">Fim</label>
                    <input id="cf-end" type="date" value={fim} onChange={(event) => setFim(event.target.value)} />
                </div>
                <div className="motel-form-actions">
                    <button className="motel-primary-button" type="submit">
                        Filtrar
                    </button>
                </div>
            </form>

            <section className="finance-summary-grid">
                <article className="finance-panel">
                    <div className="finance-panel-heading">
                        <div>
                            <p className="motel-eyebrow">CONSOLIDAÇÃO</p>
                            <h2>Por categoria</h2>
                        </div>
                        <span className="finance-results-count">{categorySummary.length} grupo(s)</span>
                    </div>
                    <div className="motel-table-wrap">
                        <table className="motel-table">
                            <thead>
                                <tr>
                                    <th>CATEGORIA</th>
                                    <th>TIPO</th>
                                    <th>QTD.</th>
                                    <th className="finance-amount-cell">TOTAL</th>
                                </tr>
                            </thead>
                            <tbody>
                                {categorySummary.length === 0 ? (
                                    <tr>
                                        <td colSpan={4}>Sem movimentações no período.</td>
                                    </tr>
                                ) : (
                                    categorySummary.map((row) => (
                                        <tr key={`${row.kind}-${row.categoryId ?? 'none'}`}>
                                            <td>
                                                <strong>{row.categoryName}</strong>
                                            </td>
                                            <td>
                                                <span className={`finance-badge is-${row.kind}`}>
                                                    {row.kind === 'entrada' ? 'Entrada' : 'Saída'}
                                                </span>
                                            </td>
                                            <td>{row.count}</td>
                                            <td className="finance-amount-cell">{formatMoney(row.total)}</td>
                                        </tr>
                                    ))
                                )}
                            </tbody>
                        </table>
                    </div>
                </article>

                <article className="finance-panel">
                    <div className="finance-panel-heading">
                        <div>
                            <p className="motel-eyebrow">CONSOLIDAÇÃO</p>
                            <h2>Por forma de pagamento</h2>
                        </div>
                        <span className="finance-results-count">{paymentSummary.length} forma(s)</span>
                    </div>
                    <div className="motel-table-wrap">
                        <table className="motel-table">
                            <thead>
                                <tr>
                                    <th>FORMA</th>
                                    <th className="finance-amount-cell">ENTRADAS</th>
                                    <th className="finance-amount-cell">SAÍDAS</th>
                                    <th className="finance-amount-cell">LÍQUIDO</th>
                                </tr>
                            </thead>
                            <tbody>
                                {paymentSummary.length === 0 ? (
                                    <tr>
                                        <td colSpan={4}>Sem movimentações no período.</td>
                                    </tr>
                                ) : (
                                    paymentSummary.map((row) => (
                                        <tr key={row.formaPagamento}>
                                            <td>
                                                <strong>{row.label}</strong>
                                            </td>
                                            <td className="finance-amount-cell">{formatMoney(row.entradas)}</td>
                                            <td className="finance-amount-cell">{formatMoney(row.saidas)}</td>
                                            <td className="finance-amount-cell">
                                                <strong>{formatMoney(row.saldo)}</strong>
                                            </td>
                                        </tr>
                                    ))
                                )}
                            </tbody>
                        </table>
                    </div>
                </article>
            </section>

            <section className="finance-panel">
                <div className="finance-panel-heading">
                    <div>
                        <p className="motel-eyebrow">EXTRATO DO PERÍODO</p>
                        <h2>Movimentações</h2>
                    </div>
                    <span className="finance-results-count">{pagination.total} lançamento(s)</span>
                </div>
                <div className="motel-table-wrap">
                    <table className="motel-table">
                        <thead>
                            <tr>
                                <th>DATA</th>
                                <th>TIPO</th>
                                <th>ORIGEM</th>
                                <th>DESCRIÇÃO</th>
                                <th>CATEGORIA</th>
                                <th>PAGAMENTO</th>
                                <th className="finance-amount-cell">VALOR</th>
                                <th className="no-print" />
                            </tr>
                        </thead>
                        <tbody>
                            {movements.length === 0 ? (
                                <tr>
                                    <td colSpan={8}>Nenhuma movimentação encontrada para o período informado.</td>
                                </tr>
                            ) : (
                                movements.map((movement) => (
                                    <tr key={movement.id}>
                                        <td>{formatDateBr(movement.occurredAt)}</td>
                                        <td>
                                            <span className={`finance-badge is-${movement.kind}`}>
                                                {movement.kind === 'entrada' ? 'Entrada' : 'Saída'}
                                            </span>
                                        </td>
                                        <td>{movement.origin}</td>
                                        <td>
                                            <strong>{movement.description}</strong>
                                        </td>
                                        <td>{movement.category}</td>
                                        <td>{movement.paymentMethod}</td>
                                        <td className="finance-amount-cell">
                                            <strong>
                                                {movement.kind === 'saida' ? '- ' : '+ '}
                                                {formatMoney(movement.amount)}
                                            </strong>
                                        </td>
                                        <td className="no-print">
                                            <div className="motel-table-actions">
                                                <TableActionButton
                                                    action="view"
                                                    onClick={() => setDialog({ mode: 'view', movement })}
                                                />
                                                {movement.canDelete && (
                                                    <TableActionButton
                                                        action="delete"
                                                        onClick={() => setDialog({ mode: 'delete', movement })}
                                                    />
                                                )}
                                            </div>
                                        </td>
                                    </tr>
                                ))
                            )}
                        </tbody>
                    </table>
                </div>
                <div className="no-print">
                    <CatalogPagination
                        path="/financeiro"
                        search={filters.search}
                        params={{
                            kind: filters.kind,
                            category_id: filters.categoryId,
                            forma_pagamento: filters.formaPagamento,
                            inicio: filters.inicio,
                            fim: filters.fim,
                        }}
                        pagination={pagination}
                    />
                </div>
            </section>

            {dialog?.mode === 'open' && (
                <CatalogDialog title="Abrir turno de caixa" onClose={() => setDialog(null)}>
                    <Form
                        action="/financeiro/caixa/abrir"
                        method="post"
                        className="motel-form-grid"
                        onSuccess={() => setDialog(null)}
                    >
                        {({ errors, processing }) => (
                            <>
                                <div className="motel-field">
                                    <label htmlFor="open-initial-balance">Fundo inicial em dinheiro</label>
                                    <input
                                        id="open-initial-balance"
                                        name="saldo_inicial"
                                        type="number"
                                        min="0"
                                        step="0.01"
                                        defaultValue="0.00"
                                        required
                                    />
                                    {errors.saldo_inicial && (
                                        <p className="motel-field-error">{errors.saldo_inicial}</p>
                                    )}
                                </div>
                                <div className="motel-form-actions">
                                    <button
                                        className="motel-secondary-button"
                                        type="button"
                                        onClick={() => setDialog(null)}
                                    >
                                        Cancelar
                                    </button>
                                    <button className="motel-primary-button" type="submit" disabled={processing}>
                                        {processing ? 'Abrindo...' : 'Abrir turno'}
                                    </button>
                                </div>
                            </>
                        )}
                    </Form>
                </CatalogDialog>
            )}

            {dialog?.mode === 'close' && cashRegister && (
                <CatalogDialog title="Fechar turno de caixa" onClose={() => setDialog(null)}>
                    <p className="finance-dialog-copy" style={{ marginBottom: 14 }}>
                        Saldo esperado em dinheiro na gaveta: <strong>{formatMoney(cashRegister.expectedCash)}</strong>.
                        Informe o valor contado para registrar eventuais diferenças.
                    </p>
                    <Form
                        action={`/financeiro/caixa/${cashRegister.id}/fechar`}
                        method="post"
                        className="motel-form-grid"
                        onSuccess={() => setDialog(null)}
                    >
                        {({ errors, processing }) => (
                            <>
                                <div className="motel-field">
                                    <label htmlFor="close-counted">Dinheiro contado em gaveta</label>
                                    <input
                                        id="close-counted"
                                        name="saldo_informado_dinheiro"
                                        type="number"
                                        min="0"
                                        step="0.01"
                                        defaultValue={cashRegister.expectedCash}
                                        required
                                    />
                                    {errors.saldo_informado_dinheiro && (
                                        <p className="motel-field-error">{errors.saldo_informado_dinheiro}</p>
                                    )}
                                </div>
                                <div className="motel-field">
                                    <label htmlFor="close-notes">Observações do fechamento</label>
                                    <input id="close-notes" name="observacoes_fechamento" maxLength={500} />
                                </div>
                                <div className="motel-form-actions">
                                    <button
                                        className="motel-secondary-button"
                                        type="button"
                                        onClick={() => setDialog(null)}
                                    >
                                        Cancelar
                                    </button>
                                    <button className="motel-danger-button" type="submit" disabled={processing}>
                                        {processing ? 'Fechando...' : 'Confirmar fechamento'}
                                    </button>
                                </div>
                            </>
                        )}
                    </Form>
                </CatalogDialog>
            )}

            {dialog?.mode === 'create' && (
                <CatalogDialog title="Novo lançamento no fluxo de caixa" onClose={() => setDialog(null)}>
                    <Form
                        action="/financeiro/lancamentos"
                        method="post"
                        className="motel-form-grid"
                        onSuccess={() => setDialog(null)}
                    >
                        {({ errors, processing }) => (
                            <>
                                <div className="motel-field">
                                    <label htmlFor="mv-type">Tipo de movimentação</label>
                                    <select
                                        id="mv-type"
                                        name="tipo"
                                        value={movementType}
                                        onChange={(event) =>
                                            setMovementType(
                                                event.target.value as
                                                    | 'receita_avulsa'
                                                    | 'despesa_avulsa'
                                                    | 'suprimento'
                                                    | 'sangria',
                                            )
                                        }
                                        required
                                    >
                                        <option value="receita_avulsa">Receita avulsa (Entrada)</option>
                                        <option value="suprimento">Suprimento de caixa (Entrada)</option>
                                        <option value="despesa_avulsa">Despesa avulsa (Saída)</option>
                                        <option value="sangria">Sangria de caixa (Saída)</option>
                                    </select>
                                    {errors.tipo && <p className="motel-field-error">{errors.tipo}</p>}
                                </div>
                                <div className="motel-field">
                                    <label htmlFor="mv-category">Categoria</label>
                                    <select id="mv-category" name="financial_category_id" defaultValue="">
                                        <option value="">Sem categoria</option>
                                        {filteredCategories.map((category) => (
                                            <option key={category.id} value={category.id}>
                                                {category.nome}
                                            </option>
                                        ))}
                                    </select>
                                    {errors.financial_category_id && (
                                        <p className="motel-field-error">{errors.financial_category_id}</p>
                                    )}
                                </div>
                                <div className="motel-field">
                                    <label htmlFor="mv-description">Descrição</label>
                                    <input id="mv-description" name="descricao" required maxLength={255} />
                                    {errors.descricao && <p className="motel-field-error">{errors.descricao}</p>}
                                </div>
                                <div className="motel-field">
                                    <label htmlFor="mv-amount">Valor</label>
                                    <input id="mv-amount" name="valor" type="number" min="0.01" step="0.01" required />
                                    {errors.valor && <p className="motel-field-error">{errors.valor}</p>}
                                </div>
                                <div className="motel-field">
                                    <label htmlFor="mv-payment">Forma de pagamento</label>
                                    <select id="mv-payment" name="forma_pagamento" defaultValue="dinheiro" required>
                                        <option value="dinheiro">Dinheiro</option>
                                        <option value="pix">Pix</option>
                                        <option value="debito">Débito</option>
                                        <option value="credito">Crédito</option>
                                        <option value="transferencia">Transferência</option>
                                    </select>
                                    {errors.forma_pagamento && (
                                        <p className="motel-field-error">{errors.forma_pagamento}</p>
                                    )}
                                </div>
                                <div className="motel-field">
                                    <label htmlFor="mv-date">Data</label>
                                    <input
                                        id="mv-date"
                                        name="data_competencia"
                                        type="date"
                                        defaultValue={today}
                                        required
                                    />
                                    {errors.data_competencia && (
                                        <p className="motel-field-error">{errors.data_competencia}</p>
                                    )}
                                </div>
                                <div className="motel-field">
                                    <label htmlFor="mv-notes">Observações</label>
                                    <input id="mv-notes" name="observacoes" maxLength={500} />
                                </div>
                                {cashRegister && (
                                    <label className="finance-checkbox">
                                        <input
                                            type="checkbox"
                                            name="movimentar_caixa_aberto"
                                            value="1"
                                            defaultChecked
                                        />
                                        <span>Vincular ao turno de caixa aberto</span>
                                    </label>
                                )}
                                <div className="motel-form-actions">
                                    <button
                                        className="motel-secondary-button"
                                        type="button"
                                        onClick={() => setDialog(null)}
                                    >
                                        Cancelar
                                    </button>
                                    <button className="motel-primary-button" type="submit" disabled={processing}>
                                        {processing ? 'Salvando...' : 'Registrar'}
                                    </button>
                                </div>
                            </>
                        )}
                    </Form>
                </CatalogDialog>
            )}

            {dialog?.mode === 'view' && (
                <CatalogDialog title="Detalhes do lançamento" onClose={() => setDialog(null)}>
                    <dl className="motel-detail-list">
                        <div>
                            <dt>DATA</dt>
                            <dd>{formatDateBr(dialog.movement.occurredAt)}</dd>
                        </div>
                        <div>
                            <dt>TIPO / ORIGEM</dt>
                            <dd>
                                {dialog.movement.kind === 'entrada' ? 'Entrada' : 'Saída'} • {dialog.movement.origin}
                            </dd>
                        </div>
                        <div>
                            <dt>DESCRIÇÃO</dt>
                            <dd>{dialog.movement.description}</dd>
                        </div>
                        <div>
                            <dt>CATEGORIA</dt>
                            <dd>{dialog.movement.category}</dd>
                        </div>
                        <div>
                            <dt>FORMA DE PAGAMENTO</dt>
                            <dd>{dialog.movement.paymentMethod}</dd>
                        </div>
                        <div>
                            <dt>VALOR</dt>
                            <dd>
                                <strong>{formatMoney(dialog.movement.amount)}</strong>
                            </dd>
                        </div>
                        {dialog.movement.notes && (
                            <div>
                                <dt>OBSERVAÇÕES</dt>
                                <dd>{dialog.movement.notes}</dd>
                            </div>
                        )}
                    </dl>
                </CatalogDialog>
            )}

            {dialog?.mode === 'delete' && (
                <CatalogDialog title="Excluir lançamento" onClose={() => setDialog(null)}>
                    <p>
                        Excluir o lançamento <strong>{dialog.movement.description}</strong> no valor de{' '}
                        {formatMoney(dialog.movement.amount)}? Se estiver vinculado ao caixa aberto, o saldo do turno
                        será recalculado.
                    </p>
                    <Form
                        action={`/financeiro/lancamentos/${dialog.movement.id}`}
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
