import { Link, router } from '@inertiajs/react';
import { useState } from 'react';

import MotelLayout from '@/layouts/MotelLayout';
import { formatMoney, formatQuantity } from '@/lib/money';

type PeriodKey = 'dia' | 'semana' | 'mes' | 'ano';

interface ChartSeriesPoint {
    label: string;
    entries: string;
    exits: string;
    balance: string;
}

interface ChartSlice {
    label: string;
    kind: 'entrada' | 'saida';
    amount: string;
    percent: number;
}

interface DashboardCharts {
    period: PeriodKey;
    periodLabel: string;
    startDate: string;
    endDate: string;
    selectedYear: number;
    selectedMonth: number;
    selectedDay: string;
    availableYears: number[];
    series: ChartSeriesPoint[];
    byPayment: ChartSlice[];
    byCategory: ChartSlice[];
}

interface ActiveStayItem {
    apartmentNumber: string;
    roomType: string;
    guestName: string;
    enteredAt: string;
    chargesTotal: string;
    estimatedTotal: string;
}

interface MotelSummary {
    totalApartments: number;
    activeApartments: number;
    available: number;
    occupied: number;
    cleaning: number;
    maintenance: number;
    occupancyRate: number;
    roomTypesCount: number;
    checkinsToday: number;
    checkoutsToday: number;
    activeStays: ActiveStayItem[];
}

interface RegisterSnapshot {
    id: number;
    operator: string;
    initialBalance: string;
    expectedCash: string;
    totalEntries: string;
    totalExits: string;
}

interface UpcomingInstallment {
    id: number;
    kind: 'pagar' | 'receber';
    counterparty: string;
    description: string;
    dueDate: string;
    remainingAmount: string;
    overdue: boolean;
}

interface RecentMovement {
    id: number;
    date: string;
    kind: 'entrada' | 'saida';
    description: string;
    category: string;
    amount: string;
}

interface FinanceSummary {
    monthEntries: string;
    monthExits: string;
    monthBalance: string;
    payableOpen: string;
    payableOverdue: string;
    payableOverdueCount: number;
    receivableOpen: string;
    receivableOverdue: string;
    receivableOverdueCount: number;
    openRegister: RegisterSnapshot | null;
    upcoming: UpcomingInstallment[];
    recentMovements: RecentMovement[];
}

interface LowStockProduct {
    id: number;
    name: string;
    stock: string;
    minimum: string;
}

interface RecentStockMovement {
    id: number;
    productName: string;
    kind: string;
    quantity: string;
    createdAt: string;
}

interface StockSummary {
    totalProducts: number;
    activeProducts: number;
    suppliersCount: number;
    lowStockCount: number;
    inventoryValue: string;
    lowStockProducts: LowStockProduct[];
    recentMovements: RecentStockMovement[];
}

interface SystemSummary {
    establishmentName: string;
    usersCount: number;
    accessPlansCount: number;
    referenceDate: string;
}

interface Props {
    motel: MotelSummary;
    finance: FinanceSummary;
    charts: DashboardCharts;
    stock: StockSummary;
    system: SystemSummary;
}

const periodOptions: { key: PeriodKey; label: string }[] = [
    { key: 'dia', label: 'Dia' },
    { key: 'semana', label: 'Semana' },
    { key: 'mes', label: 'Mês' },
    { key: 'ano', label: 'Ano' },
];

const monthOptions = [
    { value: 1, label: 'Janeiro' },
    { value: 2, label: 'Fevereiro' },
    { value: 3, label: 'Março' },
    { value: 4, label: 'Abril' },
    { value: 5, label: 'Maio' },
    { value: 6, label: 'Junho' },
    { value: 7, label: 'Julho' },
    { value: 8, label: 'Agosto' },
    { value: 9, label: 'Setembro' },
    { value: 10, label: 'Outubro' },
    { value: 11, label: 'Novembro' },
    { value: 12, label: 'Dezembro' },
];

function formatDateBr(iso: string): string {
    const parts = iso.split('-');
    if (parts.length !== 3) {
        return iso;
    }
    return `${parts[2]}/${parts[1]}/${parts[0]}`;
}

export default function Dashboard({ motel, finance, charts, stock, system }: Props) {
    const [hoveredPoint, setHoveredPoint] = useState<ChartSeriesPoint | null>(null);
    const [selectedPoint, setSelectedPoint] = useState<ChartSeriesPoint | null>(null);

    function visitPeriod(next: { periodo?: PeriodKey; ano?: number; mes?: number; dia?: string }) {
        setSelectedPoint(null);
        setHoveredPoint(null);
        router.get(
            '/dashboard',
            {
                periodo: next.periodo ?? charts.period,
                ano: next.ano ?? charts.selectedYear,
                mes: next.mes ?? charts.selectedMonth,
                dia: next.dia ?? charts.selectedDay,
            },
            { preserveState: true, preserveScroll: true, replace: true },
        );
    }

    const maxSeriesValue = Math.max(
        1,
        ...charts.series.flatMap((point) => [
            Number.parseFloat(point.entries) || 0,
            Number.parseFloat(point.exits) || 0,
        ]),
    );
    const totalReadout: ChartSeriesPoint = {
        label: `Total (${charts.periodLabel})`,
        entries: finance.monthEntries,
        exits: finance.monthExits,
        balance: finance.monthBalance,
    };
    const activePoint = hoveredPoint ?? selectedPoint ?? totalReadout;

    return (
        <MotelLayout section="Visão geral" page="Dashboard">
            <section className="motel-page-heading">
                <div>
                    <p className="motel-eyebrow">{system.establishmentName.toUpperCase()}</p>
                    <h1>Dashboard</h1>
                    <p className="motel-page-description">
                        Painel gerencial ({charts.periodLabel}: {formatDateBr(charts.startDate)} até{' '}
                        {formatDateBr(charts.endDate)}).
                    </p>
                </div>
                <div className="dashboard-quick-actions no-print">
                    <Link href="/apartamentos" className="dashboard-action-btn">
                        Mapa de Apartamentos
                    </Link>
                    <Link href="/financeiro" className="dashboard-action-btn">
                        Fluxo de caixa
                    </Link>
                    <Link href="/financeiro/relatorios" className="dashboard-action-btn">
                        Relatórios
                    </Link>
                    <button className="dashboard-action-btn" type="button" onClick={() => window.print()}>
                        Imprimir resumo
                    </button>
                </div>
            </section>

            {/* SELETOR DE PERÍODO */}
            <nav className="dashboard-period-bar no-print" aria-label="Período dos gráficos">
                <span className="dashboard-period-caption">Período:</span>
                <div className="dashboard-period-tabs">
                    {periodOptions.map((option) => (
                        <button
                            key={option.key}
                            type="button"
                            className={
                                charts.period === option.key ? 'dashboard-period-btn is-active' : 'dashboard-period-btn'
                            }
                            onClick={() => visitPeriod({ periodo: option.key })}
                        >
                            {option.label}
                        </button>
                    ))}
                </div>

                <div className="dashboard-period-selects">
                    {(charts.period === 'ano' || charts.period === 'mes') && (
                        <select
                            aria-label="Escolher ano"
                            className="dashboard-period-select"
                            value={charts.selectedYear}
                            onChange={(event) =>
                                visitPeriod({ ano: Number.parseInt(event.target.value, 10) || charts.selectedYear })
                            }
                        >
                            {charts.availableYears.map((year) => (
                                <option key={year} value={year}>
                                    {year}
                                </option>
                            ))}
                        </select>
                    )}

                    {charts.period === 'mes' && (
                        <select
                            aria-label="Escolher mês"
                            className="dashboard-period-select"
                            value={charts.selectedMonth}
                            onChange={(event) =>
                                visitPeriod({ mes: Number.parseInt(event.target.value, 10) || charts.selectedMonth })
                            }
                        >
                            {monthOptions.map((month) => (
                                <option key={month.value} value={month.value}>
                                    {month.label}
                                </option>
                            ))}
                        </select>
                    )}

                    {charts.period === 'dia' && (
                        <input
                            aria-label="Escolher dia"
                            type="date"
                            className="dashboard-period-select"
                            value={charts.selectedDay}
                            onChange={(event) => {
                                if (event.target.value) {
                                    visitPeriod({ periodo: 'dia', dia: event.target.value });
                                }
                            }}
                        />
                    )}
                </div>
            </nav>

            {/* KPIs DO PERÍODO */}
            <section className="finance-kpis finance-kpis-five" aria-label="Indicadores financeiros do período">
                <article className="finance-kpi-card">
                    <span>Receitas ({charts.periodLabel})</span>
                    <strong>{formatMoney(finance.monthEntries)}</strong>
                    <small>Entradas efetivadas</small>
                </article>
                <article className="finance-kpi-card">
                    <span>Despesas ({charts.periodLabel})</span>
                    <strong>{formatMoney(finance.monthExits)}</strong>
                    <small>Saídas efetivadas</small>
                </article>
                <article className="finance-kpi-card is-highlight">
                    <span>Saldo ({charts.periodLabel})</span>
                    <strong>{formatMoney(finance.monthBalance)}</strong>
                    <small>Receitas menos despesas</small>
                </article>
                <article className="finance-kpi-card">
                    <span>A pagar em aberto</span>
                    <strong>{formatMoney(finance.payableOpen)}</strong>
                    <small>
                        {finance.payableOverdueCount > 0
                            ? `${finance.payableOverdueCount} vencida(s): ${formatMoney(finance.payableOverdue)}`
                            : 'Nenhuma parcela vencida'}
                    </small>
                </article>
                <article className="finance-kpi-card">
                    <span>A receber em aberto</span>
                    <strong>{formatMoney(finance.receivableOpen)}</strong>
                    <small>
                        {finance.receivableOverdueCount > 0
                            ? `${finance.receivableOverdueCount} vencida(s): ${formatMoney(finance.receivableOverdue)}`
                            : 'Nenhuma parcela vencida'}
                    </small>
                </article>
            </section>

            {/* GRÁFICOS PRINCIPAIS */}
            <section className="dashboard-charts-grid">
                <article className="finance-panel dashboard-chart-main">
                    <div className="finance-panel-heading">
                        <div>
                            <p className="motel-eyebrow">GRÁFICO FINANCEIRO · {charts.periodLabel.toUpperCase()}</p>
                            <h2>Receitas × Despesas</h2>
                        </div>
                        <div className="dashboard-chart-legend">
                            <span className="legend-dot is-entry">Entradas</span>
                            <span className="legend-dot is-exit">Saídas</span>
                        </div>
                    </div>

                    {activePoint && (
                        <div className="dashboard-chart-readout">
                            <strong>{activePoint.label}</strong>
                            <span>
                                Entradas: <strong>{formatMoney(activePoint.entries)}</strong>
                            </span>
                            <span>
                                Saídas: <strong>{formatMoney(activePoint.exits)}</strong>
                            </span>
                            <span>
                                Saldo: <strong>{formatMoney(activePoint.balance)}</strong>
                            </span>
                        </div>
                    )}

                    <div className="dashboard-bar-chart" role="img" aria-label="Gráfico de receitas e despesas">
                        {charts.series.map((point) => {
                            const entryVal = Number.parseFloat(point.entries) || 0;
                            const exitVal = Number.parseFloat(point.exits) || 0;
                            const entryHeight = Math.round((entryVal / maxSeriesValue) * 100);
                            const exitHeight = Math.round((exitVal / maxSeriesValue) * 100);

                            return (
                                <div
                                    key={point.label}
                                    className="dashboard-bar-group"
                                    onMouseEnter={() => setHoveredPoint(point)}
                                    onMouseLeave={() => setHoveredPoint(null)}
                                    onClick={() =>
                                        setSelectedPoint((current) => (current?.label === point.label ? null : point))
                                    }
                                >
                                    <div className="dashboard-bar-pair">
                                        <div
                                            className="dashboard-bar is-entry"
                                            style={{ height: `${Math.max(entryVal > 0 ? 6 : 2, entryHeight)}%` }}
                                            title={`${point.label} · Entradas: ${formatMoney(point.entries)}`}
                                        />
                                        <div
                                            className="dashboard-bar is-exit"
                                            style={{ height: `${Math.max(exitVal > 0 ? 6 : 2, exitHeight)}%` }}
                                            title={`${point.label} · Saídas: ${formatMoney(point.exits)}`}
                                        />
                                    </div>
                                    <span className="dashboard-bar-label">{point.label}</span>
                                </div>
                            );
                        })}
                    </div>
                </article>

                <article className="finance-panel">
                    <div className="finance-panel-heading">
                        <div>
                            <p className="motel-eyebrow">MOTEL · TEMPO REAL</p>
                            <h2>Ocupação</h2>
                        </div>
                        <Link href="/apartamentos" className="motel-secondary-button finance-small-button no-print">
                            Abrir mapa
                        </Link>
                    </div>
                    <OccupancyDonut motel={motel} />
                </article>
            </section>

            {/* GRÁFICOS DE BARRAS HORIZONTAIS: PAGAMENTOS E CATEGORIAS */}
            <section className="finance-summary-grid">
                <article className="finance-panel">
                    <div className="finance-panel-heading">
                        <div>
                            <p className="motel-eyebrow">ENTRADAS · {charts.periodLabel.toUpperCase()}</p>
                            <h2>Por forma de pagamento</h2>
                        </div>
                    </div>
                    {charts.byPayment.length === 0 ? (
                        <p className="finance-dialog-copy" style={{ marginTop: 14 }}>
                            Nenhuma entrada registrada neste período.
                        </p>
                    ) : (
                        <div className="dashboard-hbars">
                            {charts.byPayment.map((slice) => (
                                <div className="dashboard-hbar-row" key={slice.label}>
                                    <div className="dashboard-hbar-head">
                                        <strong>{slice.label}</strong>
                                        <span>
                                            {formatMoney(slice.amount)} ({slice.percent}%)
                                        </span>
                                    </div>
                                    <div className="dashboard-hbar-track">
                                        <div
                                            className="dashboard-hbar-fill is-entry"
                                            style={{ width: `${Math.max(4, slice.percent)}%` }}
                                        />
                                    </div>
                                </div>
                            ))}
                        </div>
                    )}
                </article>

                <article className="finance-panel">
                    <div className="finance-panel-heading">
                        <div>
                            <p className="motel-eyebrow">DISTRIBUIÇÃO · {charts.periodLabel.toUpperCase()}</p>
                            <h2>Principais categorias</h2>
                        </div>
                    </div>
                    {charts.byCategory.length === 0 ? (
                        <p className="finance-dialog-copy" style={{ marginTop: 14 }}>
                            Nenhuma movimentação categorizada neste período.
                        </p>
                    ) : (
                        <div className="dashboard-hbars">
                            {charts.byCategory.map((slice) => (
                                <div className="dashboard-hbar-row" key={`${slice.kind}-${slice.label}`}>
                                    <div className="dashboard-hbar-head">
                                        <strong>
                                            {slice.label}{' '}
                                            <small className="finance-subtext" style={{ display: 'inline' }}>
                                                ({slice.kind === 'entrada' ? 'Receita' : 'Despesa'})
                                            </small>
                                        </strong>
                                        <span>{formatMoney(slice.amount)}</span>
                                    </div>
                                    <div className="dashboard-hbar-track">
                                        <div
                                            className={`dashboard-hbar-fill is-${slice.kind === 'entrada' ? 'entry' : 'exit'}`}
                                            style={{ width: `${Math.max(4, slice.percent)}%` }}
                                        />
                                    </div>
                                </div>
                            ))}
                        </div>
                    )}
                </article>
            </section>

            {/* BLOCO 1: MOTEL / OPERAÇÃO */}
            <section className="finance-panel" aria-label="Resumo operacional do motel">
                <div className="finance-panel-heading">
                    <div>
                        <p className="motel-eyebrow">OPERAÇÃO · MOTEL</p>
                        <h2>Hospedagens ativas</h2>
                    </div>
                    <span className="finance-results-count">
                        {motel.checkinsToday} entrada(s) · {motel.checkoutsToday} saída(s) hoje
                    </span>
                </div>

                <div className="motel-table-wrap">
                    <table className="motel-table">
                        <thead>
                            <tr>
                                <th>APARTAMENTO</th>
                                <th>TIPO</th>
                                <th>HÓSPEDE</th>
                                <th>ENTRADA</th>
                                <th className="finance-amount-cell">CONSUMO</th>
                                <th className="finance-amount-cell">PARCIAL ATUAL</th>
                            </tr>
                        </thead>
                        <tbody>
                            {motel.activeStays.length === 0 ? (
                                <tr>
                                    <td colSpan={6}>Nenhum apartamento ocupado no momento.</td>
                                </tr>
                            ) : (
                                motel.activeStays.map((stay) => (
                                    <tr key={`${stay.apartmentNumber}-${stay.enteredAt}`}>
                                        <td>
                                            <strong>Apto {stay.apartmentNumber}</strong>
                                        </td>
                                        <td>{stay.roomType}</td>
                                        <td>{stay.guestName}</td>
                                        <td>{stay.enteredAt}</td>
                                        <td className="finance-amount-cell">{formatMoney(stay.chargesTotal)}</td>
                                        <td className="finance-amount-cell">
                                            <strong>{formatMoney(stay.estimatedTotal)}</strong>
                                        </td>
                                    </tr>
                                ))
                            )}
                        </tbody>
                    </table>
                </div>
            </section>

            {/* BLOCO 2: TURNO DE CAIXA */}
            <section
                className={finance.openRegister ? 'finance-register is-open' : 'finance-register'}
                aria-label="Turno de caixa"
            >
                <div className="finance-register-status">
                    <span className="finance-status-dot" aria-hidden="true" />
                    <div>
                        <p className="motel-eyebrow">FINANCEIRO · TURNO DE CAIXA</p>
                        <h2>{finance.openRegister ? 'Caixa aberto' : 'Nenhum turno aberto'}</h2>
                        <p>
                            {finance.openRegister
                                ? `Operador: ${finance.openRegister.operator} · Entradas: ${formatMoney(finance.openRegister.totalEntries)} · Saídas: ${formatMoney(finance.openRegister.totalExits)}`
                                : 'Abra um turno na tela de Fluxo de caixa para acompanhar o saldo em gaveta.'}
                        </p>
                    </div>
                </div>
                {finance.openRegister ? (
                    <>
                        <div className="finance-register-metric">
                            <span>Fundo inicial</span>
                            <strong>{formatMoney(finance.openRegister.initialBalance)}</strong>
                        </div>
                        <div className="finance-register-metric">
                            <span>Esperado em dinheiro</span>
                            <strong>{formatMoney(finance.openRegister.expectedCash)}</strong>
                        </div>
                        <Link href="/financeiro" className="motel-secondary-button no-print">
                            Gerenciar caixa
                        </Link>
                    </>
                ) : (
                    <Link href="/financeiro" className="motel-primary-button no-print">
                        Ir para Fluxo de caixa
                    </Link>
                )}
            </section>

            <section className="finance-summary-grid">
                <article className="finance-panel">
                    <div className="finance-panel-heading">
                        <div>
                            <p className="motel-eyebrow">FINANCEIRO</p>
                            <h2>Próximos vencimentos</h2>
                        </div>
                        <Link
                            href="/financeiro/contas-pagar"
                            className="motel-secondary-button finance-small-button no-print"
                        >
                            Ver contas
                        </Link>
                    </div>
                    <div className="motel-table-wrap">
                        <table className="motel-table">
                            <thead>
                                <tr>
                                    <th>TIPO</th>
                                    <th>DESCRIÇÃO</th>
                                    <th>VENCIMENTO</th>
                                    <th className="finance-amount-cell">SALDO</th>
                                </tr>
                            </thead>
                            <tbody>
                                {finance.upcoming.length === 0 ? (
                                    <tr>
                                        <td colSpan={4}>Nenhuma parcela em aberto.</td>
                                    </tr>
                                ) : (
                                    finance.upcoming.map((item) => (
                                        <tr key={item.id}>
                                            <td>
                                                <span
                                                    className={`finance-badge is-${item.kind === 'receber' ? 'entrada' : 'saida'}`}
                                                >
                                                    {item.kind === 'receber' ? 'Receber' : 'Pagar'}
                                                </span>
                                            </td>
                                            <td>
                                                <strong>{item.description}</strong>
                                                <small className="finance-subtext">{item.counterparty}</small>
                                            </td>
                                            <td>
                                                <span className={item.overdue ? 'finance-overdue-date' : undefined}>
                                                    {formatDateBr(item.dueDate)}
                                                </span>
                                            </td>
                                            <td className="finance-amount-cell">
                                                <strong>{formatMoney(item.remainingAmount)}</strong>
                                            </td>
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
                            <p className="motel-eyebrow">FINANCEIRO</p>
                            <h2>Últimas movimentações</h2>
                        </div>
                        <Link href="/financeiro" className="motel-secondary-button finance-small-button no-print">
                            Ver extrato
                        </Link>
                    </div>
                    <div className="motel-table-wrap">
                        <table className="motel-table">
                            <thead>
                                <tr>
                                    <th>DATA</th>
                                    <th>DESCRIÇÃO</th>
                                    <th>CATEGORIA</th>
                                    <th className="finance-amount-cell">VALOR</th>
                                </tr>
                            </thead>
                            <tbody>
                                {finance.recentMovements.length === 0 ? (
                                    <tr>
                                        <td colSpan={4}>Nenhuma movimentação registrada neste mês.</td>
                                    </tr>
                                ) : (
                                    finance.recentMovements.map((mv) => (
                                        <tr key={mv.id}>
                                            <td>{formatDateBr(mv.date)}</td>
                                            <td>
                                                <strong>{mv.description}</strong>
                                            </td>
                                            <td>{mv.category}</td>
                                            <td className="finance-amount-cell">
                                                <strong>
                                                    {mv.kind === 'saida' ? '- ' : '+ '}
                                                    {formatMoney(mv.amount)}
                                                </strong>
                                            </td>
                                        </tr>
                                    ))
                                )}
                            </tbody>
                        </table>
                    </div>
                </article>
            </section>

            {/* BLOCO 3: ESTOQUE */}
            <section className="finance-kpis finance-kpis-four" aria-label="Indicadores de estoque e sistema">
                <article className="finance-kpi-card">
                    <span>Produtos ativos</span>
                    <strong>{stock.activeProducts}</strong>
                    <small>{stock.totalProducts} cadastrado(s) no total</small>
                </article>
                <article className="finance-kpi-card">
                    <span>Alertas de estoque baixo</span>
                    <strong>{stock.lowStockCount}</strong>
                    <small>Abaixo ou igual ao mínimo</small>
                </article>
                <article className="finance-kpi-card">
                    <span>Valor em estoque</span>
                    <strong>{formatMoney(stock.inventoryValue)}</strong>
                    <small>{stock.suppliersCount} fornecedor(es) ativo(s)</small>
                </article>
                <article className="finance-kpi-card">
                    <span>Sistema e equipe</span>
                    <strong>{system.usersCount} usuário(s)</strong>
                    <small>{system.accessPlansCount} plano(s) de acesso</small>
                </article>
            </section>

            <section className="finance-summary-grid">
                <article className="finance-panel">
                    <div className="finance-panel-heading">
                        <div>
                            <p className="motel-eyebrow">ESTOQUE</p>
                            <h2>Produtos com estoque baixo</h2>
                        </div>
                        <Link href="/estoque/produtos" className="motel-secondary-button finance-small-button no-print">
                            Ver produtos
                        </Link>
                    </div>
                    <div className="motel-table-wrap">
                        <table className="motel-table">
                            <thead>
                                <tr>
                                    <th>PRODUTO</th>
                                    <th className="finance-amount-cell">ATUAL</th>
                                    <th className="finance-amount-cell">MÍNIMO</th>
                                </tr>
                            </thead>
                            <tbody>
                                {stock.lowStockProducts.length === 0 ? (
                                    <tr>
                                        <td colSpan={3}>Todos os produtos estão acima do estoque mínimo.</td>
                                    </tr>
                                ) : (
                                    stock.lowStockProducts.map((product) => (
                                        <tr key={product.id}>
                                            <td>
                                                <strong>{product.name}</strong>
                                            </td>
                                            <td className="finance-amount-cell">
                                                <span className="finance-overdue-date">
                                                    {formatQuantity(product.stock)}
                                                </span>
                                            </td>
                                            <td className="finance-amount-cell">{formatQuantity(product.minimum)}</td>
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
                            <p className="motel-eyebrow">ESTOQUE</p>
                            <h2>Últimas movimentações</h2>
                        </div>
                        <Link
                            href="/estoque/movimentacoes"
                            className="motel-secondary-button finance-small-button no-print"
                        >
                            Movimentações
                        </Link>
                    </div>
                    <div className="motel-table-wrap">
                        <table className="motel-table">
                            <thead>
                                <tr>
                                    <th>DATA</th>
                                    <th>PRODUTO</th>
                                    <th>TIPO</th>
                                    <th className="finance-amount-cell">QTD.</th>
                                </tr>
                            </thead>
                            <tbody>
                                {stock.recentMovements.length === 0 ? (
                                    <tr>
                                        <td colSpan={4}>Nenhuma movimentação de estoque registrada.</td>
                                    </tr>
                                ) : (
                                    stock.recentMovements.map((mv) => (
                                        <tr key={mv.id}>
                                            <td>{mv.createdAt}</td>
                                            <td>
                                                <strong>{mv.productName}</strong>
                                            </td>
                                            <td>{mv.kind}</td>
                                            <td className="finance-amount-cell">{formatQuantity(mv.quantity)}</td>
                                        </tr>
                                    ))
                                )}
                            </tbody>
                        </table>
                    </div>
                </article>
            </section>
        </MotelLayout>
    );
}

function OccupancyDonut({ motel }: { motel: MotelSummary }) {
    const total = Math.max(1, motel.totalApartments);
    const radius = 56;
    const circumference = 2 * Math.PI * radius;
    const segments = [
        { label: 'Ocupados', count: motel.occupied, color: '#b65b51' },
        { label: 'Disponíveis', count: motel.available, color: '#2e7d52' },
        { label: 'Limpeza', count: motel.cleaning, color: '#b98538' },
        { label: 'Manutenção', count: motel.maintenance, color: '#6b7280' },
    ];

    let offset = 0;
    return (
        <div className="dashboard-donut-wrap">
            <svg
                viewBox="0 0 150 150"
                className="dashboard-donut-svg"
                role="img"
                aria-label={`Ocupação ${motel.occupancyRate}%`}
            >
                <circle cx="75" cy="75" r={radius} fill="none" stroke="var(--motel-line)" strokeWidth="18" />
                {segments.map((seg) => {
                    const length = (seg.count / total) * circumference;
                    const dashOffset = -offset;
                    offset += length;
                    if (seg.count === 0) {
                        return null;
                    }
                    return (
                        <circle
                            key={seg.label}
                            cx="75"
                            cy="75"
                            r={radius}
                            fill="none"
                            stroke={seg.color}
                            strokeWidth="18"
                            strokeDasharray={`${length} ${circumference - length}`}
                            strokeDashoffset={dashOffset}
                            transform="rotate(-90 75 75)"
                        />
                    );
                })}
                <text x="75" y="72" textAnchor="middle" className="dashboard-donut-value">
                    {motel.occupancyRate}%
                </text>
                <text x="75" y="90" textAnchor="middle" className="dashboard-donut-caption">
                    ocupação
                </text>
            </svg>
            <ul className="dashboard-donut-legend">
                {segments.map((seg) => (
                    <li key={seg.label}>
                        <span>
                            <i style={{ background: seg.color }} />
                            {seg.label}
                        </span>
                        <strong>{seg.count}</strong>
                    </li>
                ))}
            </ul>
        </div>
    );
}
