import { router } from '@inertiajs/react';
import { useState, type FormEvent } from 'react';

import PrintFooter from '@/components/PrintFooter';
import MotelLayout from '@/layouts/MotelLayout';

interface EstablishmentHeader {
    name: string;
    legalName: string | null;
    cnpj: string | null;
    phone: string | null;
    city: string | null;
}

interface GovernanceLogRow {
    id: number;
    apartmentNumber: string;
    roomType: string;
    kind: 'limpeza' | 'manutencao';
    kindLabel: string;
    day: string;
    startedTime: string;
    releasedDay: string | null;
    releasedTime: string | null;
    status: 'em_andamento' | 'liberado';
    statusLabel: string;
    durationMinutes: number;
    notes: string | null;
    startedBy: string | null;
    releasedBy: string | null;
}

interface DailySummaryRow {
    day: string;
    cleaningCount: number;
    cleaningMinutes: number;
    maintenanceCount: number;
    maintenanceMinutes: number;
    totalCount: number;
    totalMinutes: number;
}

interface GovernanceReportSummary {
    cleaningTotal: number;
    cleaningOpen: number;
    cleaningReleased: number;
    cleaningMinutes: number;
    cleaningAvgMinutes: number;
    maintenanceTotal: number;
    maintenanceOpen: number;
    maintenanceReleased: number;
    maintenanceMinutes: number;
    totalRecords: number;
    totalMinutes: number;
}

interface Filters {
    inicio: string;
    fim: string;
    tipo: string;
    situacao: string;
}

interface Props {
    establishment: EstablishmentHeader;
    generatedAt: string;
    generatedBy: string;
    summary: GovernanceReportSummary;
    rows: GovernanceLogRow[];
    dailySummary: DailySummaryRow[];
    filters: Filters;
}

function formatDateBr(iso: string): string {
    const parts = iso.split('-');
    if (parts.length !== 3) {
        return iso;
    }
    return `${parts[2]}/${parts[1]}/${parts[0]}`;
}

function formatMinutes(minutes: number): string {
    const safe = Math.max(0, Math.round(minutes));
    if (safe < 60) {
        return `${safe} min`;
    }
    const hours = Math.floor(safe / 60);
    const rem = safe % 60;
    return `${safe} min (${hours}h ${String(rem).padStart(2, '0')}m)`;
}

export default function RelatorioGovernanca({
    establishment,
    generatedAt,
    generatedBy,
    summary,
    rows,
    dailySummary,
    filters,
}: Props) {
    const [inicio, setInicio] = useState(filters.inicio);
    const [fim, setFim] = useState(filters.fim);
    const [tipo, setTipo] = useState<'limpeza' | 'manutencao'>(
        filters.tipo === 'manutencao' ? 'manutencao' : 'limpeza',
    );
    const [situacao, setSituacao] = useState(filters.situacao);
    const [orientation, setOrientation] = useState<'portrait' | 'landscape'>('portrait');
    const [includeSummary, setIncludeSummary] = useState(true);
    const [includeSignature, setIncludeSignature] = useState(true);

    const isMaintenance = tipo === 'manutencao';

    function visit(next: Partial<Filters>) {
        router.get(
            '/governanca/relatorio',
            {
                inicio: next.inicio ?? inicio,
                fim: next.fim ?? fim,
                tipo: next.tipo ?? tipo,
                situacao: next.situacao ?? situacao,
            },
            { preserveState: true, replace: true },
        );
    }

    function applyFilters(event: FormEvent) {
        event.preventDefault();
        visit({});
    }

    function switchReport(nextType: 'limpeza' | 'manutencao') {
        setTipo(nextType);
        visit({ tipo: nextType });
    }

    function triggerPrint(targetOrientation: 'portrait' | 'landscape' = orientation) {
        setOrientation(targetOrientation);
        window.setTimeout(() => window.print(), 50);
    }

    const reportTitle = isMaintenance ? 'Relatório de Manutenção' : 'Relatório de Limpeza';

    return (
        <MotelLayout section="Motel" page={reportTitle}>
            <style>{`@media print { @page { size: A4 ${orientation}; margin: 12mm; } }`}</style>

            <section className="motel-page-heading no-print">
                <div>
                    <p className="motel-eyebrow">MOTEL · GOVERNANÇA</p>
                    <h1>{reportTitle}</h1>
                    <p className="motel-page-description">
                        {isMaintenance
                            ? 'Acompanhe apartamentos em manutenção, observações registradas, data/hora de entrada, liberação e duração em minutos.'
                            : 'Acompanhe entradas para limpeza, liberações para livre e o total em minutos de cada limpeza.'}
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

            <nav className="finance-report-tabs no-print" aria-label="Tipo de relatório de governança">
                <button
                    type="button"
                    className={!isMaintenance ? 'finance-report-tab is-active' : 'finance-report-tab'}
                    onClick={() => switchReport('limpeza')}
                >
                    Relatório de Limpeza
                </button>
                <button
                    type="button"
                    className={isMaintenance ? 'finance-report-tab is-active' : 'finance-report-tab'}
                    onClick={() => switchReport('manutencao')}
                >
                    Relatório de Manutenção
                </button>
            </nav>

            <form className="motel-finance-filters no-print" onSubmit={applyFilters}>
                <div className="motel-field">
                    <label htmlFor="gov-start">Período inicial</label>
                    <input
                        id="gov-start"
                        type="date"
                        value={inicio}
                        onChange={(event) => setInicio(event.target.value)}
                    />
                </div>
                <div className="motel-field">
                    <label htmlFor="gov-end">Período final</label>
                    <input id="gov-end" type="date" value={fim} onChange={(event) => setFim(event.target.value)} />
                </div>
                <div className="motel-field">
                    <label htmlFor="gov-status">Situação</label>
                    <select id="gov-status" value={situacao} onChange={(event) => setSituacao(event.target.value)}>
                        <option value="">Todas</option>
                        <option value="em_andamento">{isMaintenance ? 'Em manutenção' : 'Em limpeza'}</option>
                        <option value="liberado">Liberado para uso</option>
                    </select>
                </div>
                <div className="motel-form-actions">
                    <button className="motel-primary-button" type="submit">
                        Filtrar período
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
            </section>

            <header className="finance-print-header">
                <div>
                    <p className="motel-eyebrow">RELATÓRIO DE GOVERNANÇA</p>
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
                    <strong>{reportTitle}</strong>
                    <span>
                        Período: {formatDateBr(inicio)} até {formatDateBr(fim)}
                    </span>
                    <span>
                        Emitido em {generatedAt.replace('T', ' ')} por {generatedBy}
                    </span>
                </div>
            </header>

            {includeSummary && (
                <section className="finance-kpis" aria-label="Indicadores de governança">
                    <article className="finance-kpi-card">
                        <span>{isMaintenance ? 'Total de manutenções' : 'Total de limpezas'}</span>
                        <strong>{isMaintenance ? summary.maintenanceTotal : summary.cleaningTotal}</strong>
                        <small>
                            {isMaintenance
                                ? `${summary.maintenanceReleased} liberada(s) · ${summary.maintenanceOpen} em andamento`
                                : `${summary.cleaningReleased} liberada(s) · ${summary.cleaningOpen} em andamento`}
                        </small>
                    </article>
                    <article className="finance-kpi-card">
                        <span>Média por atendimento</span>
                        <strong>
                            {isMaintenance
                                ? `${summary.maintenanceTotal > 0 ? Math.round(summary.maintenanceMinutes / summary.maintenanceTotal) : 0} min`
                                : `${summary.cleaningAvgMinutes} min`}
                        </strong>
                        <small>Tempo médio entre entrada e liberação</small>
                    </article>
                    <article className="finance-kpi-card is-highlight">
                        <span>Total de minutos no período</span>
                        <strong>
                            {formatMinutes(isMaintenance ? summary.maintenanceMinutes : summary.cleaningMinutes)}
                        </strong>
                        <small>{summary.totalRecords} registro(s) no período</small>
                    </article>
                </section>
            )}

            <section className="finance-panel">
                <div className="finance-panel-heading">
                    <div>
                        <p className="motel-eyebrow">DETALHAMENTO POR DATA E HORÁRIO</p>
                        <h2>
                            {isMaintenance
                                ? 'Apartamentos em manutenção e liberados'
                                : 'Apartamentos em limpeza e liberados'}
                        </h2>
                    </div>
                    <span className="finance-results-count">{rows.length} registro(s)</span>
                </div>
                <div className="motel-table-wrap">
                    <table className="motel-table">
                        <thead>
                            <tr>
                                <th>APARTAMENTO</th>
                                {isMaintenance && <th>OBSERVAÇÃO</th>}
                                <th>ENTRADA (DATA / HORA)</th>
                                <th>SAÍDA / LIBERAÇÃO</th>
                                <th>SITUAÇÃO</th>
                                <th className="finance-amount-cell">TOTAL (MIN)</th>
                            </tr>
                        </thead>
                        <tbody>
                            {rows.length === 0 ? (
                                <tr>
                                    <td colSpan={isMaintenance ? 6 : 5}>
                                        Nenhum registro de {isMaintenance ? 'manutenção' : 'limpeza'} encontrado no
                                        período selecionado.
                                    </td>
                                </tr>
                            ) : (
                                rows.map((row) => (
                                    <tr key={row.id}>
                                        <td>
                                            <strong>Apto {row.apartmentNumber}</strong>
                                            <small className="finance-subtext">{row.roomType}</small>
                                        </td>
                                        {isMaintenance && <td>{row.notes ?? '—'}</td>}
                                        <td>
                                            <strong>
                                                {formatDateBr(row.day)} {row.startedTime}
                                            </strong>
                                            {row.startedBy && (
                                                <small className="finance-subtext">{row.startedBy}</small>
                                            )}
                                        </td>
                                        <td>
                                            {row.releasedTime ? (
                                                <>
                                                    <strong>
                                                        {formatDateBr(row.releasedDay ?? row.day)} {row.releasedTime}
                                                    </strong>
                                                    {row.releasedBy && (
                                                        <small className="finance-subtext">{row.releasedBy}</small>
                                                    )}
                                                </>
                                            ) : (
                                                'Em andamento'
                                            )}
                                        </td>
                                        <td>
                                            <span
                                                className={`finance-badge is-${row.status === 'liberado' ? 'pago' : 'vencido'}`}
                                            >
                                                {row.statusLabel}
                                            </span>
                                        </td>
                                        <td className="finance-amount-cell">
                                            <strong>{formatMinutes(row.durationMinutes)}</strong>
                                        </td>
                                    </tr>
                                ))
                            )}
                        </tbody>
                    </table>
                </div>
            </section>

            <section className="finance-panel">
                <div className="finance-panel-heading">
                    <div>
                        <p className="motel-eyebrow">CONSOLIDAÇÃO</p>
                        <h2>Total de minutos por dia</h2>
                    </div>
                    <span className="finance-results-count">{dailySummary.length} dia(s)</span>
                </div>
                <div className="motel-table-wrap">
                    <table className="motel-table">
                        <thead>
                            <tr>
                                <th>DIA</th>
                                <th>QUANTIDADE</th>
                                <th className="finance-amount-cell">TOTAL DE MINUTOS</th>
                            </tr>
                        </thead>
                        <tbody>
                            {dailySummary.length === 0 ? (
                                <tr>
                                    <td colSpan={3}>Sem registros no período.</td>
                                </tr>
                            ) : (
                                dailySummary.map((item) => (
                                    <tr key={item.day}>
                                        <td>
                                            <strong>{formatDateBr(item.day)}</strong>
                                        </td>
                                        <td>{isMaintenance ? item.maintenanceCount : item.cleaningCount}</td>
                                        <td className="finance-amount-cell">
                                            <strong>
                                                {formatMinutes(
                                                    isMaintenance ? item.maintenanceMinutes : item.cleaningMinutes,
                                                )}
                                            </strong>
                                        </td>
                                    </tr>
                                ))
                            )}
                        </tbody>
                    </table>
                </div>
            </section>

            {includeSignature && (
                <footer className="finance-print-signatures">
                    <div>
                        <span className="finance-signature-line" />
                        <small>Responsável pela governança</small>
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
