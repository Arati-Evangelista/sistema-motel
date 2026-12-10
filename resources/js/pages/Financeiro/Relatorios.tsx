import { router } from '@inertiajs/react';
import { useState, type FormEvent } from 'react';

import PrintFooter from '@/components/PrintFooter';
import MotelLayout from '@/layouts/MotelLayout';
import { formatMoney } from '@/lib/money';

type ReportType =
    | 'fluxo_caixa'
    | 'contas_pagar'
    | 'contas_receber'
    | 'categorias'
    | 'formas_pagamento'
    | 'fechamento_caixa'
    | 'completo';

interface EstablishmentHeader {
    name: string;
    legalName: string | null;
    cnpj: string | null;
    phone: string | null;
    city: string | null;
}

interface CategoryOption {
    id: number;
    name: string;
    kind: 'receita' | 'despesa';
}

interface CashflowReportRow {
    id: number;
    date: string;
    kind: 'entrada' | 'saida';
    origin: string;
    category: string;
    description: string;
    paymentMethod: string;
    amount: string;
    runningBalance: string;
}

interface CashflowReport {
    totalEntries: string;
    totalExits: string;
    netBalance: string;
    rows: CashflowReportRow[];
}

interface TitleReportRow {
    id: number;
    counterparty: string;
    description: string;
    documentNumber: string | null;
    category: string;
    parcel: string;
    dueDate: string;
    status: 'pendente' | 'parcial' | 'pago' | 'cancelado';
    overdue: boolean;
    originalAmount: string;
    paidAmount: string;
    remainingAmount: string;
}

interface TitleReport {
    totalOriginal: string;
    totalPaid: string;
    totalOpen: string;
    totalOverdue: string;
    rows: TitleReportRow[];
}

interface CategoryReportRow {
    category: string;
    kind: 'entrada' | 'saida';
    count: number;
    total: string;
    sharePercent: string;
}

interface CategoryReport {
    totalEntries: string;
    totalExits: string;
    rows: CategoryReportRow[];
}

interface PaymentMethodReportRow {
    methodKey: string;
    method: string;
    entriesCount: number;
    exitsCount: number;
    entriesTotal: string;
    exitsTotal: string;
    netTotal: string;
}

interface PaymentMethodReport {
    totalEntries: string;
    totalExits: string;
    netTotal: string;
    rows: PaymentMethodReportRow[];
}

interface CashRegisterReportRow {
    id: number;
    status: 'aberto' | 'fechado';
    openedBy: string;
    closedBy: string | null;
    openedAt: string;
    closedAt: string | null;
    initialBalance: string;
    totalEntries: string;
    totalExits: string;
    expectedCash: string;
    countedCash: string | null;
    difference: string | null;
    notes: string | null;
}

interface CashRegisterReport {
    totalOpened: number;
    totalClosed: number;
    totalEntries: string;
    totalExits: string;
    totalDifference: string;
    rows: CashRegisterReportRow[];
}

interface Filters {
    tipo: ReportType;
    inicio: string;
    fim: string;
    status: string;
    categoryId: string;
    formaPagamento: string;
}

interface Props {
    establishment: EstablishmentHeader;
    generatedAt: string;
    generatedBy: string;
    categories: CategoryOption[];
    cashflowReport: CashflowReport;
    payablesReport: TitleReport;
    receivablesReport: TitleReport;
    categoryReport: CategoryReport;
    paymentReport: PaymentMethodReport;
    cashRegisterReport: CashRegisterReport;
    filters: Filters;
}

const reportTabs: { key: ReportType; label: string }[] = [
    { key: 'fluxo_caixa', label: 'Fluxo de caixa' },
    { key: 'contas_pagar', label: 'Contas a pagar' },
    { key: 'contas_receber', label: 'Contas a receber' },
    { key: 'categorias', label: 'Resumo por categoria' },
    { key: 'formas_pagamento', label: 'Formas de pagamento' },
    { key: 'fechamento_caixa', label: 'Abertura e fechamento' },
    { key: 'completo', label: 'Relatório completo' },
];

const statusLabels: Record<TitleReportRow['status'], string> = {
    pendente: 'Pendente',
    parcial: 'Parcial',
    pago: 'Quitada',
    cancelado: 'Cancelada',
};

function formatDateBr(iso: string): string {
    const parts = iso.split('-');
    if (parts.length !== 3) {
        return iso;
    }
    return `${parts[2]}/${parts[1]}/${parts[0]}`;
}

export default function Relatorios({
    establishment,
    generatedAt,
    generatedBy,
    categories,
    cashflowReport,
    payablesReport,
    receivablesReport,
    categoryReport,
    paymentReport,
    cashRegisterReport,
    filters,
}: Props) {
    const [tipo, setTipo] = useState<ReportType>(filters.tipo);
    const [inicio, setInicio] = useState(filters.inicio);
    const [fim, setFim] = useState(filters.fim);
    const [status, setStatus] = useState(filters.status);
    const [categoryId, setCategoryId] = useState(filters.categoryId);
    const [formaPagamento, setFormaPagamento] = useState(filters.formaPagamento);
    const [orientation, setOrientation] = useState<'portrait' | 'landscape'>('portrait');
    const [includeSummary, setIncludeSummary] = useState(true);
    const [includeSignature, setIncludeSignature] = useState(true);

    function visit(next: Partial<Filters>) {
        const merged = {
            tipo: next.tipo ?? tipo,
            inicio: next.inicio ?? inicio,
            fim: next.fim ?? fim,
            status: next.status ?? status,
            category_id: next.categoryId ?? categoryId,
            forma_pagamento: next.formaPagamento ?? formaPagamento,
        };
        router.get('/financeiro/relatorios', merged, { preserveState: true, replace: true });
    }

    function applyFilters(event: FormEvent) {
        event.preventDefault();
        visit({});
    }

    function selectTab(nextType: ReportType) {
        setTipo(nextType);
        visit({ tipo: nextType });
    }

    function triggerPrint(targetOrientation: 'portrait' | 'landscape' = orientation) {
        setOrientation(targetOrientation);
        window.setTimeout(() => window.print(), 50);
    }

    const activeLabel = reportTabs.find((tab) => tab.key === tipo)?.label ?? 'Relatório financeiro';
    const showAll = tipo === 'completo';

    return (
        <MotelLayout section="Financeiro" page="Relatórios">
            <style>{`@media print { @page { size: A4 ${orientation}; margin: 12mm; } }`}</style>

            <section className="motel-page-heading no-print">
                <div>
                    <p className="motel-eyebrow">FINANCEIRO</p>
                    <h1>Relatórios e impressão</h1>
                    <p className="motel-page-description">
                        Filtre os relatórios financeiros, escolha o formato da página e imprima ou salve em PDF pelo
                        navegador.
                    </p>
                </div>
                <div className="finance-heading-actions">
                    <button className="motel-secondary-button" type="button" onClick={() => triggerPrint('portrait')}>
                        Imprimir (Retrato)
                    </button>
                    <button className="motel-secondary-button" type="button" onClick={() => triggerPrint('landscape')}>
                        Imprimir (Paisagem)
                    </button>
                    <button className="motel-primary-button" type="button" onClick={() => triggerPrint(orientation)}>
                        Imprimir / Salvar PDF
                    </button>
                </div>
            </section>

            <nav className="finance-report-tabs no-print" aria-label="Tipos de relatório">
                {reportTabs.map((tab) => (
                    <button
                        key={tab.key}
                        type="button"
                        className={tipo === tab.key ? 'finance-report-tab is-active' : 'finance-report-tab'}
                        onClick={() => selectTab(tab.key)}
                    >
                        {tab.label}
                    </button>
                ))}
            </nav>

            <form className="motel-finance-filters no-print" onSubmit={applyFilters}>
                <div className="motel-field">
                    <label htmlFor="rep-start">Data inicial</label>
                    <input
                        id="rep-start"
                        type="date"
                        value={inicio}
                        onChange={(event) => setInicio(event.target.value)}
                    />
                </div>
                <div className="motel-field">
                    <label htmlFor="rep-end">Data final</label>
                    <input id="rep-end" type="date" value={fim} onChange={(event) => setFim(event.target.value)} />
                </div>
                <div className="motel-field">
                    <label htmlFor="rep-category">Categoria</label>
                    <select
                        id="rep-category"
                        value={categoryId}
                        onChange={(event) => setCategoryId(event.target.value)}
                    >
                        <option value="">Todas</option>
                        {categories.map((cat) => (
                            <option key={cat.id} value={cat.id}>
                                {cat.name} ({cat.kind === 'receita' ? 'Receita' : 'Despesa'})
                            </option>
                        ))}
                    </select>
                </div>
                <div className="motel-field">
                    <label htmlFor="rep-payment">Forma de pagamento</label>
                    <select
                        id="rep-payment"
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
                    <label htmlFor="rep-status">Situação (Pagar/Receber)</label>
                    <select id="rep-status" value={status} onChange={(event) => setStatus(event.target.value)}>
                        <option value="">Todas</option>
                        <option value="em_aberto">Em aberto</option>
                        <option value="pendente">Pendente</option>
                        <option value="parcial">Parcial</option>
                        <option value="vencido">Vencidas</option>
                        <option value="pago">Quitadas</option>
                        <option value="cancelado">Canceladas</option>
                    </select>
                </div>
                <div className="motel-form-actions">
                    <button className="motel-primary-button" type="submit">
                        Atualizar relatório
                    </button>
                </div>
            </form>

            <section className="finance-print-options no-print" aria-label="Opções de impressão">
                <label className="finance-checkbox">
                    <input
                        type="checkbox"
                        checked={includeSummary}
                        onChange={(event) => setIncludeSummary(event.target.checked)}
                    />
                    <span>Exibir cartões de resumo na impressão</span>
                </label>
                <label className="finance-checkbox">
                    <input
                        type="checkbox"
                        checked={includeSignature}
                        onChange={(event) => setIncludeSignature(event.target.checked)}
                    />
                    <span>Incluir campo de conferência e assinatura</span>
                </label>
                <span className="finance-results-count">
                    Dica: para gerar PDF, clique em &ldquo;Imprimir / Salvar PDF&rdquo; e escolha &ldquo;Salvar como
                    PDF&rdquo; no destino.
                </span>
            </section>

            <header className="finance-print-header">
                <div>
                    <p className="motel-eyebrow">RELATÓRIO FINANCEIRO</p>
                    <h2>{establishment.name}</h2>
                    <p className="finance-subtext">
                        {[
                            establishment.legalName,
                            establishment.cnpj && `CNPJ ${establishment.cnpj}`,
                            establishment.phone,
                            establishment.city,
                        ]
                            .filter(Boolean)
                            .join(' • ')}
                    </p>
                </div>
                <div className="finance-print-meta">
                    <strong>{activeLabel}</strong>
                    <span>
                        Período: {formatDateBr(inicio)} até {formatDateBr(fim)}
                    </span>
                    <span>
                        Emitido em {generatedAt.replace('T', ' ')} por {generatedBy}
                    </span>
                </div>
            </header>

            {(showAll || tipo === 'fluxo_caixa') && (
                <section className="finance-panel">
                    <div className="finance-panel-heading">
                        <div>
                            <p className="motel-eyebrow">MOVIMENTAÇÃO FINANCEIRA</p>
                            <h2>Fluxo de caixa detalhado</h2>
                        </div>
                        <span className="finance-results-count">{cashflowReport.rows.length} lançamento(s)</span>
                    </div>
                    {includeSummary && (
                        <div className="finance-kpis" style={{ marginTop: 14 }}>
                            <article className="finance-kpi-card">
                                <span>Total de entradas</span>
                                <strong>{formatMoney(cashflowReport.totalEntries)}</strong>
                            </article>
                            <article className="finance-kpi-card">
                                <span>Total de saídas</span>
                                <strong>{formatMoney(cashflowReport.totalExits)}</strong>
                            </article>
                            <article className="finance-kpi-card is-highlight">
                                <span>Saldo líquido</span>
                                <strong>{formatMoney(cashflowReport.netBalance)}</strong>
                            </article>
                        </div>
                    )}
                    <div className="motel-table-wrap">
                        <table className="motel-table">
                            <thead>
                                <tr>
                                    <th>DATA</th>
                                    <th>ORIGEM</th>
                                    <th>DESCRIÇÃO</th>
                                    <th>CATEGORIA</th>
                                    <th>PAGAMENTO</th>
                                    <th className="finance-amount-cell">VALOR</th>
                                    <th className="finance-amount-cell">SALDO ACUM.</th>
                                </tr>
                            </thead>
                            <tbody>
                                {cashflowReport.rows.length === 0 ? (
                                    <tr>
                                        <td colSpan={7}>Nenhuma movimentação no período.</td>
                                    </tr>
                                ) : (
                                    cashflowReport.rows.map((row) => (
                                        <tr key={row.id}>
                                            <td>{formatDateBr(row.date)}</td>
                                            <td>{row.origin}</td>
                                            <td>{row.description}</td>
                                            <td>{row.category}</td>
                                            <td>{row.paymentMethod}</td>
                                            <td className="finance-amount-cell">
                                                {row.kind === 'saida' ? '- ' : '+ '}
                                                {formatMoney(row.amount)}
                                            </td>
                                            <td className="finance-amount-cell">
                                                <strong>{formatMoney(row.runningBalance)}</strong>
                                            </td>
                                        </tr>
                                    ))
                                )}
                            </tbody>
                        </table>
                    </div>
                </section>
            )}

            {(showAll || tipo === 'contas_pagar') && (
                <TitleReportSection
                    eyebrow="COMPROMISSOS"
                    title="Contas a pagar"
                    counterpartyHeader="FORNECEDOR"
                    paidHeader="PAGO"
                    report={payablesReport}
                    includeSummary={includeSummary}
                />
            )}

            {(showAll || tipo === 'contas_receber') && (
                <TitleReportSection
                    eyebrow="RECEBÍVEIS"
                    title="Contas a receber"
                    counterpartyHeader="CLIENTE / PAGADOR"
                    paidHeader="RECEBIDO"
                    report={receivablesReport}
                    includeSummary={includeSummary}
                />
            )}

            {(showAll || tipo === 'categorias') && (
                <section className="finance-panel">
                    <div className="finance-panel-heading">
                        <div>
                            <p className="motel-eyebrow">CLASSIFICAÇÃO</p>
                            <h2>Resumo por categoria</h2>
                        </div>
                        <span className="finance-results-count">{categoryReport.rows.length} categoria(s)</span>
                    </div>
                    {includeSummary && (
                        <div
                            className="finance-kpis"
                            style={{ marginTop: 14, gridTemplateColumns: 'repeat(2, minmax(0, 1fr))' }}
                        >
                            <article className="finance-kpi-card">
                                <span>Receitas por categoria</span>
                                <strong>{formatMoney(categoryReport.totalEntries)}</strong>
                            </article>
                            <article className="finance-kpi-card">
                                <span>Despesas por categoria</span>
                                <strong>{formatMoney(categoryReport.totalExits)}</strong>
                            </article>
                        </div>
                    )}
                    <div className="motel-table-wrap">
                        <table className="motel-table">
                            <thead>
                                <tr>
                                    <th>CATEGORIA</th>
                                    <th>TIPO</th>
                                    <th>LANÇAMENTOS</th>
                                    <th className="finance-amount-cell">PARTICIPAÇÃO</th>
                                    <th className="finance-amount-cell">TOTAL</th>
                                </tr>
                            </thead>
                            <tbody>
                                {categoryReport.rows.length === 0 ? (
                                    <tr>
                                        <td colSpan={5}>Nenhuma movimentação categorizada no período.</td>
                                    </tr>
                                ) : (
                                    categoryReport.rows.map((row) => (
                                        <tr key={`${row.kind}-${row.category}`}>
                                            <td>
                                                <strong>{row.category}</strong>
                                            </td>
                                            <td>{row.kind === 'entrada' ? 'Receita' : 'Despesa'}</td>
                                            <td>{row.count}</td>
                                            <td className="finance-amount-cell">{row.sharePercent}%</td>
                                            <td className="finance-amount-cell">
                                                <strong>{formatMoney(row.total)}</strong>
                                            </td>
                                        </tr>
                                    ))
                                )}
                            </tbody>
                        </table>
                    </div>
                </section>
            )}

            {(showAll || tipo === 'formas_pagamento') && (
                <section className="finance-panel">
                    <div className="finance-panel-heading">
                        <div>
                            <p className="motel-eyebrow">MEIOS DE PAGAMENTO</p>
                            <h2>Movimentações por forma de pagamento</h2>
                        </div>
                        <span className="finance-results-count">{paymentReport.rows.length} forma(s)</span>
                    </div>
                    {includeSummary && (
                        <div className="finance-kpis" style={{ marginTop: 14 }}>
                            <article className="finance-kpi-card">
                                <span>Total entradas</span>
                                <strong>{formatMoney(paymentReport.totalEntries)}</strong>
                            </article>
                            <article className="finance-kpi-card">
                                <span>Total saídas</span>
                                <strong>{formatMoney(paymentReport.totalExits)}</strong>
                            </article>
                            <article className="finance-kpi-card is-highlight">
                                <span>Resultado líquido</span>
                                <strong>{formatMoney(paymentReport.netTotal)}</strong>
                            </article>
                        </div>
                    )}
                    <div className="motel-table-wrap">
                        <table className="motel-table">
                            <thead>
                                <tr>
                                    <th>FORMA DE PAGAMENTO</th>
                                    <th>QTD. ENTRADAS</th>
                                    <th className="finance-amount-cell">ENTRADAS</th>
                                    <th>QTD. SAÍDAS</th>
                                    <th className="finance-amount-cell">SAÍDAS</th>
                                    <th className="finance-amount-cell">LÍQUIDO</th>
                                </tr>
                            </thead>
                            <tbody>
                                {paymentReport.rows.length === 0 ? (
                                    <tr>
                                        <td colSpan={6}>Nenhuma movimentação no período.</td>
                                    </tr>
                                ) : (
                                    paymentReport.rows.map((row) => (
                                        <tr key={row.methodKey}>
                                            <td>
                                                <strong>{row.method}</strong>
                                            </td>
                                            <td>{row.entriesCount}</td>
                                            <td className="finance-amount-cell">{formatMoney(row.entriesTotal)}</td>
                                            <td>{row.exitsCount}</td>
                                            <td className="finance-amount-cell">{formatMoney(row.exitsTotal)}</td>
                                            <td className="finance-amount-cell">
                                                <strong>{formatMoney(row.netTotal)}</strong>
                                            </td>
                                        </tr>
                                    ))
                                )}
                            </tbody>
                        </table>
                    </div>
                </section>
            )}

            {(showAll || tipo === 'fechamento_caixa') && (
                <section className="finance-panel">
                    <div className="finance-panel-heading">
                        <div>
                            <p className="motel-eyebrow">TURNOS DE CAIXA</p>
                            <h2>Abertura e fechamento de caixa</h2>
                        </div>
                        <span className="finance-results-count">
                            {cashRegisterReport.totalOpened} aberto(s) • {cashRegisterReport.totalClosed} fechado(s)
                        </span>
                    </div>
                    {includeSummary && (
                        <div className="finance-kpis" style={{ marginTop: 14 }}>
                            <article className="finance-kpi-card">
                                <span>Entradas em turnos</span>
                                <strong>{formatMoney(cashRegisterReport.totalEntries)}</strong>
                            </article>
                            <article className="finance-kpi-card">
                                <span>Saídas em turnos</span>
                                <strong>{formatMoney(cashRegisterReport.totalExits)}</strong>
                            </article>
                            <article className="finance-kpi-card is-highlight">
                                <span>Diferença acumulada</span>
                                <strong>{formatMoney(cashRegisterReport.totalDifference)}</strong>
                            </article>
                        </div>
                    )}
                    <div className="motel-table-wrap">
                        <table className="motel-table">
                            <thead>
                                <tr>
                                    <th>TURNO</th>
                                    <th>OPERADOR</th>
                                    <th>ABERTURA / FECHAMENTO</th>
                                    <th className="finance-amount-cell">FUNDO INICIAL</th>
                                    <th className="finance-amount-cell">ESPERADO</th>
                                    <th className="finance-amount-cell">CONTADO</th>
                                    <th className="finance-amount-cell">DIFERENÇA</th>
                                </tr>
                            </thead>
                            <tbody>
                                {cashRegisterReport.rows.length === 0 ? (
                                    <tr>
                                        <td colSpan={7}>Nenhum turno de caixa registrado no período.</td>
                                    </tr>
                                ) : (
                                    cashRegisterReport.rows.map((row) => (
                                        <tr key={row.id}>
                                            <td>
                                                <strong>#{row.id}</strong>{' '}
                                                <small className="finance-subtext">
                                                    {row.status === 'aberto' ? 'Aberto' : 'Fechado'}
                                                </small>
                                            </td>
                                            <td>
                                                {row.openedBy}
                                                {row.closedBy && row.closedBy !== row.openedBy && (
                                                    <small className="finance-subtext">
                                                        Fechado por: {row.closedBy}
                                                    </small>
                                                )}
                                            </td>
                                            <td>
                                                {row.openedAt.replace('T', ' ')}
                                                {row.closedAt && (
                                                    <small className="finance-subtext">
                                                        até {row.closedAt.replace('T', ' ')}
                                                    </small>
                                                )}
                                            </td>
                                            <td className="finance-amount-cell">{formatMoney(row.initialBalance)}</td>
                                            <td className="finance-amount-cell">{formatMoney(row.expectedCash)}</td>
                                            <td className="finance-amount-cell">
                                                {row.countedCash ? formatMoney(row.countedCash) : '—'}
                                            </td>
                                            <td className="finance-amount-cell">
                                                <strong>{row.difference ? formatMoney(row.difference) : '—'}</strong>
                                            </td>
                                        </tr>
                                    ))
                                )}
                            </tbody>
                        </table>
                    </div>
                </section>
            )}

            {includeSignature && (
                <footer className="finance-print-signatures">
                    <div>
                        <span className="finance-signature-line" />
                        <small>Responsável pela conferência</small>
                    </div>
                    <div>
                        <span className="finance-signature-line" />
                        <small>Gerência / Administração</small>
                    </div>
                </footer>
            )}
            <PrintFooter alwaysVisible />
        </MotelLayout>
    );
}

function TitleReportSection({
    eyebrow,
    title,
    counterpartyHeader,
    paidHeader,
    report,
    includeSummary,
}: {
    eyebrow: string;
    title: string;
    counterpartyHeader: string;
    paidHeader: string;
    report: TitleReport;
    includeSummary: boolean;
}) {
    return (
        <section className="finance-panel">
            <div className="finance-panel-heading">
                <div>
                    <p className="motel-eyebrow">{eyebrow}</p>
                    <h2>{title}</h2>
                </div>
                <span className="finance-results-count">{report.rows.length} parcela(s)</span>
            </div>
            {includeSummary && (
                <div className="finance-kpis finance-kpis-four" style={{ marginTop: 14 }}>
                    <article className="finance-kpi-card">
                        <span>Valor previsto</span>
                        <strong>{formatMoney(report.totalOriginal)}</strong>
                    </article>
                    <article className="finance-kpi-card">
                        <span>{paidHeader}</span>
                        <strong>{formatMoney(report.totalPaid)}</strong>
                    </article>
                    <article className="finance-kpi-card is-highlight">
                        <span>Em aberto</span>
                        <strong>{formatMoney(report.totalOpen)}</strong>
                    </article>
                    <article className="finance-kpi-card">
                        <span>Vencidas</span>
                        <strong>{formatMoney(report.totalOverdue)}</strong>
                    </article>
                </div>
            )}
            <div className="motel-table-wrap">
                <table className="motel-table">
                    <thead>
                        <tr>
                            <th>{counterpartyHeader}</th>
                            <th>DESCRIÇÃO</th>
                            <th>CATEGORIA</th>
                            <th>PARC.</th>
                            <th>VENCIMENTO</th>
                            <th>SITUAÇÃO</th>
                            <th className="finance-amount-cell">ORIGINAL</th>
                            <th className="finance-amount-cell">{paidHeader}</th>
                            <th className="finance-amount-cell">SALDO</th>
                        </tr>
                    </thead>
                    <tbody>
                        {report.rows.length === 0 ? (
                            <tr>
                                <td colSpan={9}>Nenhuma parcela no período selecionado.</td>
                            </tr>
                        ) : (
                            report.rows.map((row) => (
                                <tr key={row.id}>
                                    <td>
                                        <strong>{row.counterparty}</strong>
                                        {row.documentNumber && (
                                            <small className="finance-subtext">Doc: {row.documentNumber}</small>
                                        )}
                                    </td>
                                    <td>{row.description}</td>
                                    <td>{row.category}</td>
                                    <td>{row.parcel}</td>
                                    <td>{formatDateBr(row.dueDate)}</td>
                                    <td>{row.overdue ? 'Vencida' : statusLabels[row.status]}</td>
                                    <td className="finance-amount-cell">{formatMoney(row.originalAmount)}</td>
                                    <td className="finance-amount-cell">{formatMoney(row.paidAmount)}</td>
                                    <td className="finance-amount-cell">
                                        <strong>{formatMoney(row.remainingAmount)}</strong>
                                    </td>
                                </tr>
                            ))
                        )}
                    </tbody>
                </table>
            </div>
        </section>
    );
}
