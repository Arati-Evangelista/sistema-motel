import { Form, router } from '@inertiajs/react';
import { useState, type FormEvent } from 'react';

import CatalogDialog from '@/components/CatalogDialog';
import CatalogPagination from '@/components/CatalogPagination';
import TableActionButton from '@/components/TableActionButton';
import MotelLayout from '@/layouts/MotelLayout';
import { formatMoney } from '@/lib/money';

export interface SettlementRow {
    id: number;
    amount: string;
    paymentMethod: string;
    date: string;
    paidAt: string;
    notes: string | null;
}

export interface InstallmentRow {
    id: number;
    titleId: number;
    number: number;
    totalInstallments: number;
    counterparty: string;
    description: string;
    documentNumber: string | null;
    categoryId: number;
    categoryName: string;
    supplierId: number | null;
    originalAmount: string;
    paidAmount: string;
    remainingAmount: string;
    dueDate: string;
    status: 'pendente' | 'parcial' | 'pago' | 'cancelado';
    overdue: boolean;
    notes: string | null;
    settlements: SettlementRow[];
}

export interface TitleSummary {
    totalOriginal: string;
    totalPaid: string;
    totalOpen: string;
    totalOverdue: string;
    countOpen: number;
    countOverdue: number;
}

export interface CategoryOption {
    id: number;
    name: string;
}

export interface SupplierOption {
    id: number;
    name: string;
}

export interface Pagination {
    currentPage: number;
    lastPage: number;
    total: number;
    perPage: number;
}

export interface TitleFiltersState {
    search: string;
    status: string;
    categoryId: string;
    inicio: string;
    fim: string;
}

export interface FinancialTitlesPageProps {
    mode: 'pagar' | 'receber';
    basePath: string;
    pageTitle: string;
    pageDescription: string;
    counterpartyLabel: string;
    newButtonLabel: string;
    settleActionLabel: string;
    paidLabel: string;
    installments: InstallmentRow[];
    pagination: Pagination;
    summary: TitleSummary;
    categories: CategoryOption[];
    suppliers: SupplierOption[];
    hasOpenRegister: boolean;
    today: string;
    filters: TitleFiltersState;
}

type DialogState = { mode: 'create' } | { mode: 'view' | 'edit' | 'delete' | 'settle'; item: InstallmentRow } | null;

const statusLabels: Record<InstallmentRow['status'], string> = {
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

export default function FinancialTitlesPage({
    mode,
    basePath,
    pageTitle,
    pageDescription,
    counterpartyLabel,
    newButtonLabel,
    settleActionLabel,
    paidLabel,
    installments,
    pagination,
    summary,
    categories,
    suppliers,
    hasOpenRegister,
    today,
    filters,
}: FinancialTitlesPageProps) {
    const [search, setSearch] = useState(filters.search);
    const [status, setStatus] = useState(filters.status);
    const [categoryId, setCategoryId] = useState(filters.categoryId);
    const [inicio, setInicio] = useState(filters.inicio);
    const [fim, setFim] = useState(filters.fim);
    const [dialog, setDialog] = useState<DialogState>(null);

    function applyFilters(event: FormEvent) {
        event.preventDefault();
        router.get(
            basePath,
            {
                search,
                status,
                category_id: categoryId,
                inicio,
                fim,
            },
            { preserveState: true, replace: true },
        );
    }

    function clearFilters() {
        setSearch('');
        setStatus('');
        setCategoryId('');
        setInicio('');
        setFim('');
        router.get(basePath, {}, { preserveState: true, replace: true });
    }

    return (
        <MotelLayout section="Financeiro" page={pageTitle}>
            <section className="motel-page-heading">
                <div>
                    <p className="motel-eyebrow">FINANCEIRO</p>
                    <h1>{pageTitle}</h1>
                    <p className="motel-page-description">{pageDescription}</p>
                </div>
                <div className="motel-toolbar no-print">
                    <form className="motel-search" onSubmit={applyFilters}>
                        <label className="sr-only" htmlFor={`search-${mode}`}>
                            Buscar {pageTitle.toLowerCase()}
                        </label>
                        <input
                            id={`search-${mode}`}
                            value={search}
                            onChange={(event) => setSearch(event.target.value)}
                            placeholder={`Buscar por ${counterpartyLabel.toLowerCase()}, descrição ou documento`}
                        />
                    </form>
                    <button className="motel-secondary-button" type="button" onClick={() => window.print()}>
                        Imprimir
                    </button>
                    <button
                        className="motel-primary-button"
                        type="button"
                        onClick={() => setDialog({ mode: 'create' })}
                    >
                        {newButtonLabel}
                    </button>
                </div>
            </section>

            <section className="finance-kpis finance-kpis-four" aria-label="Resumo">
                <article className="finance-kpi-card">
                    <span>Total previsto</span>
                    <strong>{formatMoney(summary.totalOriginal)}</strong>
                    <small>Parcelas ativas no filtro</small>
                </article>
                <article className="finance-kpi-card">
                    <span>{paidLabel}</span>
                    <strong>{formatMoney(summary.totalPaid)}</strong>
                    <small>Baixas já efetivadas</small>
                </article>
                <article className="finance-kpi-card is-highlight">
                    <span>Em aberto</span>
                    <strong>{formatMoney(summary.totalOpen)}</strong>
                    <small>{summary.countOpen} parcela(s) pendente(s)</small>
                </article>
                <article className="finance-kpi-card">
                    <span>Vencidas</span>
                    <strong>{formatMoney(summary.totalOverdue)}</strong>
                    <small>{summary.countOverdue} parcela(s) em atraso</small>
                </article>
            </section>

            <form className="motel-finance-filters no-print" onSubmit={applyFilters}>
                <div className="motel-field">
                    <label htmlFor={`status-${mode}`}>Situação</label>
                    <select id={`status-${mode}`} value={status} onChange={(event) => setStatus(event.target.value)}>
                        <option value="">Todas</option>
                        <option value="em_aberto">Em aberto (pendentes e parciais)</option>
                        <option value="pendente">Pendente</option>
                        <option value="parcial">Parcial</option>
                        <option value="vencido">Vencidas</option>
                        <option value="pago">Quitadas</option>
                        <option value="cancelado">Canceladas</option>
                    </select>
                </div>
                <div className="motel-field">
                    <label htmlFor={`category-${mode}`}>Categoria</label>
                    <select
                        id={`category-${mode}`}
                        value={categoryId}
                        onChange={(event) => setCategoryId(event.target.value)}
                    >
                        <option value="">Todas</option>
                        {categories.map((category) => (
                            <option key={category.id} value={category.id}>
                                {category.name}
                            </option>
                        ))}
                    </select>
                </div>
                <div className="motel-field">
                    <label htmlFor={`start-${mode}`}>Vencimento inicial</label>
                    <input
                        id={`start-${mode}`}
                        type="date"
                        value={inicio}
                        onChange={(event) => setInicio(event.target.value)}
                    />
                </div>
                <div className="motel-field">
                    <label htmlFor={`end-${mode}`}>Vencimento final</label>
                    <input
                        id={`end-${mode}`}
                        type="date"
                        value={fim}
                        onChange={(event) => setFim(event.target.value)}
                    />
                </div>
                <div className="motel-form-actions">
                    <button className="motel-primary-button" type="submit">
                        Filtrar
                    </button>
                    <button className="motel-secondary-button" type="button" onClick={clearFilters}>
                        Limpar
                    </button>
                </div>
            </form>

            <div className="motel-table-wrap">
                <table className="motel-table">
                    <thead>
                        <tr>
                            <th>{counterpartyLabel.toUpperCase()}</th>
                            <th>DESCRIÇÃO</th>
                            <th>CATEGORIA</th>
                            <th>PARCELA</th>
                            <th>VENCIMENTO</th>
                            <th className="finance-amount-cell">VALOR</th>
                            <th className="finance-amount-cell">EM ABERTO</th>
                            <th>SITUAÇÃO</th>
                            <th className="no-print" />
                        </tr>
                    </thead>
                    <tbody>
                        {installments.length === 0 ? (
                            <tr>
                                <td colSpan={9}>Nenhuma parcela encontrada para os filtros selecionados.</td>
                            </tr>
                        ) : (
                            installments.map((item) => {
                                const canSettle = item.status === 'pendente' || item.status === 'parcial';

                                return (
                                    <tr key={item.id}>
                                        <td>
                                            <strong>{item.counterparty}</strong>
                                            {item.documentNumber && (
                                                <small className="finance-subtext">Doc: {item.documentNumber}</small>
                                            )}
                                        </td>
                                        <td>{item.description}</td>
                                        <td>{item.categoryName}</td>
                                        <td>
                                            {item.number}/{item.totalInstallments}
                                        </td>
                                        <td>
                                            <span className={item.overdue ? 'finance-overdue-date' : undefined}>
                                                {formatDateBr(item.dueDate)}
                                            </span>
                                        </td>
                                        <td className="finance-amount-cell">{formatMoney(item.originalAmount)}</td>
                                        <td className="finance-amount-cell">
                                            <strong>{formatMoney(item.remainingAmount)}</strong>
                                        </td>
                                        <td>
                                            <span
                                                className={`finance-badge is-${item.overdue ? 'vencido' : item.status}`}
                                            >
                                                {item.overdue ? 'Vencida' : statusLabels[item.status]}
                                            </span>
                                        </td>
                                        <td className="no-print">
                                            <div className="motel-table-actions">
                                                {canSettle && (
                                                    <button
                                                        className="motel-primary-button finance-small-button"
                                                        type="button"
                                                        onClick={() => setDialog({ mode: 'settle', item })}
                                                    >
                                                        {settleActionLabel}
                                                    </button>
                                                )}
                                                <TableActionButton
                                                    action="view"
                                                    onClick={() => setDialog({ mode: 'view', item })}
                                                />
                                                <TableActionButton
                                                    action="edit"
                                                    onClick={() => setDialog({ mode: 'edit', item })}
                                                />
                                                <TableActionButton
                                                    action="delete"
                                                    onClick={() => setDialog({ mode: 'delete', item })}
                                                />
                                            </div>
                                        </td>
                                    </tr>
                                );
                            })
                        )}
                    </tbody>
                </table>
            </div>

            <div className="no-print">
                <CatalogPagination
                    path={basePath}
                    search={filters.search}
                    params={{
                        status: filters.status,
                        category_id: filters.categoryId,
                        inicio: filters.inicio,
                        fim: filters.fim,
                    }}
                    pagination={pagination}
                />
            </div>

            {dialog?.mode === 'create' && (
                <CatalogDialog title={newButtonLabel} onClose={() => setDialog(null)}>
                    <CreateTitleForm
                        action={basePath}
                        mode={mode}
                        counterpartyLabel={counterpartyLabel}
                        categories={categories}
                        suppliers={suppliers}
                        today={today}
                        onCancel={() => setDialog(null)}
                    />
                </CatalogDialog>
            )}

            {dialog?.mode === 'edit' && (
                <CatalogDialog title={`Editar ${pageTitle.toLowerCase()}`} onClose={() => setDialog(null)}>
                    <EditInstallmentForm
                        action={`${basePath}/${dialog.item.id}`}
                        mode={mode}
                        counterpartyLabel={counterpartyLabel}
                        categories={categories}
                        suppliers={suppliers}
                        item={dialog.item}
                        onCancel={() => setDialog(null)}
                    />
                </CatalogDialog>
            )}

            {dialog?.mode === 'view' && (
                <CatalogDialog
                    title={`Detalhes da parcela ${dialog.item.number}/${dialog.item.totalInstallments}`}
                    onClose={() => setDialog(null)}
                >
                    <dl className="motel-detail-list">
                        <div>
                            <dt>{counterpartyLabel.toUpperCase()}</dt>
                            <dd>{dialog.item.counterparty}</dd>
                        </div>
                        <div>
                            <dt>DESCRIÇÃO</dt>
                            <dd>{dialog.item.description}</dd>
                        </div>
                        <div>
                            <dt>CATEGORIA</dt>
                            <dd>{dialog.item.categoryName}</dd>
                        </div>
                        <div>
                            <dt>DOCUMENTO</dt>
                            <dd>{dialog.item.documentNumber ?? '—'}</dd>
                        </div>
                        <div>
                            <dt>VENCIMENTO</dt>
                            <dd>{formatDateBr(dialog.item.dueDate)}</dd>
                        </div>
                        <div>
                            <dt>VALORES</dt>
                            <dd>
                                Original: {formatMoney(dialog.item.originalAmount)} • {paidLabel}:{' '}
                                {formatMoney(dialog.item.paidAmount)} • Em aberto:{' '}
                                <strong>{formatMoney(dialog.item.remainingAmount)}</strong>
                            </dd>
                        </div>
                        <div>
                            <dt>SITUAÇÃO</dt>
                            <dd>{dialog.item.overdue ? 'Vencida' : statusLabels[dialog.item.status]}</dd>
                        </div>
                        {dialog.item.notes && (
                            <div>
                                <dt>OBSERVAÇÕES</dt>
                                <dd>{dialog.item.notes}</dd>
                            </div>
                        )}
                    </dl>

                    <div className="finance-settlement-history">
                        <h3>Histórico de baixas</h3>
                        {dialog.item.settlements.length === 0 ? (
                            <p className="finance-dialog-copy">Nenhuma baixa registrada nesta parcela.</p>
                        ) : (
                            <table className="motel-table">
                                <thead>
                                    <tr>
                                        <th>DATA</th>
                                        <th>FORMA</th>
                                        <th className="finance-amount-cell">VALOR</th>
                                        <th>OBS.</th>
                                    </tr>
                                </thead>
                                <tbody>
                                    {dialog.item.settlements.map((settlement) => (
                                        <tr key={settlement.id}>
                                            <td>{formatDateBr(settlement.date)}</td>
                                            <td>{settlement.paymentMethod}</td>
                                            <td className="finance-amount-cell">{formatMoney(settlement.amount)}</td>
                                            <td>{settlement.notes ?? '—'}</td>
                                        </tr>
                                    ))}
                                </tbody>
                            </table>
                        )}
                    </div>
                </CatalogDialog>
            )}

            {dialog?.mode === 'settle' && (
                <CatalogDialog
                    title={`${settleActionLabel} parcela ${dialog.item.number}/${dialog.item.totalInstallments}`}
                    onClose={() => setDialog(null)}
                >
                    <p className="finance-dialog-copy" style={{ marginBottom: 14 }}>
                        <strong>{dialog.item.counterparty}</strong> — {dialog.item.description}. Saldo em aberto:{' '}
                        <strong>{formatMoney(dialog.item.remainingAmount)}</strong>. Informe um valor menor para baixa
                        parcial ou o saldo total para quitar.
                    </p>
                    <Form
                        action={`${basePath}/parcelas/${dialog.item.id}/baixar`}
                        method="post"
                        className="motel-form-grid"
                        onSuccess={() => setDialog(null)}
                    >
                        {({ errors, processing }) => (
                            <>
                                <div className="motel-field">
                                    <label htmlFor="settle-amount">Valor da baixa</label>
                                    <input
                                        id="settle-amount"
                                        name="valor"
                                        type="number"
                                        min="0.01"
                                        max={dialog.item.remainingAmount}
                                        step="0.01"
                                        defaultValue={dialog.item.remainingAmount}
                                        required
                                    />
                                    {errors.valor && <p className="motel-field-error">{errors.valor}</p>}
                                </div>
                                <div className="motel-field">
                                    <label htmlFor="settle-payment">Forma de pagamento</label>
                                    <select id="settle-payment" name="forma_pagamento" defaultValue="pix" required>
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
                                    <label htmlFor="settle-date">Data da baixa</label>
                                    <input
                                        id="settle-date"
                                        name="data_pagamento"
                                        type="date"
                                        defaultValue={today}
                                        required
                                    />
                                    {errors.data_pagamento && (
                                        <p className="motel-field-error">{errors.data_pagamento}</p>
                                    )}
                                </div>
                                <div className="motel-field">
                                    <label htmlFor="settle-notes">Observação</label>
                                    <input id="settle-notes" name="observacoes" maxLength={500} />
                                </div>
                                {hasOpenRegister && (
                                    <label className="finance-checkbox">
                                        <input
                                            type="checkbox"
                                            name="movimentar_caixa_aberto"
                                            value="1"
                                            defaultChecked
                                        />
                                        <span>Vincular movimentação ao turno de caixa aberto</span>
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
                                        {processing ? 'Registrando...' : `Confirmar ${settleActionLabel.toLowerCase()}`}
                                    </button>
                                </div>
                            </>
                        )}
                    </Form>
                </CatalogDialog>
            )}

            {dialog?.mode === 'delete' && (
                <CatalogDialog title={`Excluir ${pageTitle.toLowerCase()}`} onClose={() => setDialog(null)}>
                    <p>
                        Excluir a parcela {dialog.item.number}/{dialog.item.totalInstallments} de{' '}
                        <strong>{dialog.item.description}</strong> ({dialog.item.counterparty})? Esta ação não pode ser
                        desfeita.
                    </p>
                    <Form
                        action={`${basePath}/${dialog.item.id}`}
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

function CreateTitleForm({
    action,
    mode,
    counterpartyLabel,
    categories,
    suppliers,
    today,
    onCancel,
}: {
    action: string;
    mode: 'pagar' | 'receber';
    counterpartyLabel: string;
    categories: CategoryOption[];
    suppliers: SupplierOption[];
    today: string;
    onCancel: () => void;
}) {
    const [counterparty, setCounterparty] = useState('');
    const [totalValue, setTotalValue] = useState('');
    const [installmentCount, setInstallmentCount] = useState('1');

    const numericTotal = Number.parseFloat(totalValue);
    const numericCount = Math.max(1, Number.parseInt(installmentCount || '1', 10));
    const parcelPreview =
        Number.isFinite(numericTotal) && numericTotal > 0 ? (numericTotal / numericCount).toFixed(2) : null;

    return (
        <Form action={action} method="post" className="motel-form-grid" onSuccess={onCancel}>
            {({ errors, processing }) => (
                <>
                    {mode === 'pagar' && suppliers.length > 0 && (
                        <div className="motel-field">
                            <label htmlFor="title-supplier">Fornecedor cadastrado (opcional)</label>
                            <select
                                id="title-supplier"
                                name="supplier_id"
                                defaultValue=""
                                onChange={(event) => {
                                    const selected = suppliers.find((s) => String(s.id) === event.target.value);
                                    if (selected) {
                                        setCounterparty(selected.name);
                                    }
                                }}
                            >
                                <option value="">Informar manualmente</option>
                                {suppliers.map((supplier) => (
                                    <option key={supplier.id} value={supplier.id}>
                                        {supplier.name}
                                    </option>
                                ))}
                            </select>
                        </div>
                    )}
                    <div className="motel-field">
                        <label htmlFor="title-counterparty">{counterpartyLabel}</label>
                        <input
                            id="title-counterparty"
                            name="contraparte"
                            value={counterparty}
                            onChange={(event) => setCounterparty(event.target.value)}
                            required
                            maxLength={255}
                        />
                        {errors.contraparte && <p className="motel-field-error">{errors.contraparte}</p>}
                    </div>
                    <div className="motel-field">
                        <label htmlFor="title-category">Categoria</label>
                        <select id="title-category" name="financial_category_id" required defaultValue="">
                            <option value="">Selecione</option>
                            {categories.map((category) => (
                                <option key={category.id} value={category.id}>
                                    {category.name}
                                </option>
                            ))}
                        </select>
                        {errors.financial_category_id && (
                            <p className="motel-field-error">{errors.financial_category_id}</p>
                        )}
                    </div>
                    <div className="motel-field">
                        <label htmlFor="title-description">Descrição</label>
                        <input id="title-description" name="descricao" required maxLength={255} />
                        {errors.descricao && <p className="motel-field-error">{errors.descricao}</p>}
                    </div>
                    <div className="motel-field">
                        <label htmlFor="title-document">Nº do documento / NF (opcional)</label>
                        <input id="title-document" name="numero_documento" maxLength={80} />
                        {errors.numero_documento && <p className="motel-field-error">{errors.numero_documento}</p>}
                    </div>
                    <div className="motel-field">
                        <label htmlFor="title-total">Valor total</label>
                        <input
                            id="title-total"
                            name="valor_total"
                            type="number"
                            min="0.01"
                            step="0.01"
                            value={totalValue}
                            onChange={(event) => setTotalValue(event.target.value)}
                            required
                        />
                        {errors.valor_total && <p className="motel-field-error">{errors.valor_total}</p>}
                    </div>
                    <div className="motel-field">
                        <label htmlFor="title-parcels">Parcelas mensais</label>
                        <input
                            id="title-parcels"
                            name="quantidade_parcelas"
                            type="number"
                            min="1"
                            max="120"
                            step="1"
                            value={installmentCount}
                            onChange={(event) => setInstallmentCount(event.target.value)}
                            required
                        />
                        {parcelPreview && numericCount > 1 && (
                            <small className="finance-subtext">
                                {numericCount}x de aproximadamente {formatMoney(parcelPreview)}
                            </small>
                        )}
                        {errors.quantidade_parcelas && (
                            <p className="motel-field-error">{errors.quantidade_parcelas}</p>
                        )}
                    </div>
                    <div className="motel-field">
                        <label htmlFor="title-due-date">1º vencimento</label>
                        <input
                            id="title-due-date"
                            name="primeiro_vencimento"
                            type="date"
                            defaultValue={today}
                            required
                        />
                        {errors.primeiro_vencimento && (
                            <p className="motel-field-error">{errors.primeiro_vencimento}</p>
                        )}
                    </div>
                    <div className="motel-field">
                        <label htmlFor="title-notes">Observações</label>
                        <input id="title-notes" name="observacoes" maxLength={500} />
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

function EditInstallmentForm({
    action,
    mode,
    counterpartyLabel,
    categories,
    suppliers,
    item,
    onCancel,
}: {
    action: string;
    mode: 'pagar' | 'receber';
    counterpartyLabel: string;
    categories: CategoryOption[];
    suppliers: SupplierOption[];
    item: InstallmentRow;
    onCancel: () => void;
}) {
    return (
        <Form action={action} method="put" className="motel-form-grid" onSuccess={onCancel}>
            {({ errors, processing }) => (
                <>
                    {mode === 'pagar' && suppliers.length > 0 && (
                        <div className="motel-field">
                            <label htmlFor="edit-supplier">Fornecedor cadastrado</label>
                            <select
                                id="edit-supplier"
                                name="supplier_id"
                                defaultValue={item.supplierId ? String(item.supplierId) : ''}
                            >
                                <option value="">Sem vínculo</option>
                                {suppliers.map((supplier) => (
                                    <option key={supplier.id} value={supplier.id}>
                                        {supplier.name}
                                    </option>
                                ))}
                            </select>
                        </div>
                    )}
                    <div className="motel-field">
                        <label htmlFor="edit-counterparty">{counterpartyLabel}</label>
                        <input
                            id="edit-counterparty"
                            name="contraparte"
                            defaultValue={item.counterparty}
                            required
                            maxLength={255}
                        />
                        {errors.contraparte && <p className="motel-field-error">{errors.contraparte}</p>}
                    </div>
                    <div className="motel-field">
                        <label htmlFor="edit-category">Categoria</label>
                        <select
                            id="edit-category"
                            name="financial_category_id"
                            defaultValue={String(item.categoryId)}
                            required
                        >
                            {categories.map((category) => (
                                <option key={category.id} value={category.id}>
                                    {category.name}
                                </option>
                            ))}
                        </select>
                        {errors.financial_category_id && (
                            <p className="motel-field-error">{errors.financial_category_id}</p>
                        )}
                    </div>
                    <div className="motel-field">
                        <label htmlFor="edit-description">Descrição</label>
                        <input
                            id="edit-description"
                            name="descricao"
                            defaultValue={item.description}
                            required
                            maxLength={255}
                        />
                        {errors.descricao && <p className="motel-field-error">{errors.descricao}</p>}
                    </div>
                    <div className="motel-field">
                        <label htmlFor="edit-document">Nº do documento</label>
                        <input
                            id="edit-document"
                            name="numero_documento"
                            defaultValue={item.documentNumber ?? ''}
                            maxLength={80}
                        />
                    </div>
                    <div className="motel-field">
                        <label htmlFor="edit-amount">Valor da parcela</label>
                        <input
                            id="edit-amount"
                            name="valor_original"
                            type="number"
                            min="0.01"
                            step="0.01"
                            defaultValue={item.originalAmount}
                            required
                        />
                        {errors.valor_original && <p className="motel-field-error">{errors.valor_original}</p>}
                    </div>
                    <div className="motel-field">
                        <label htmlFor="edit-due-date">Vencimento</label>
                        <input
                            id="edit-due-date"
                            name="data_vencimento"
                            type="date"
                            defaultValue={item.dueDate}
                            required
                        />
                    </div>
                    {(item.status === 'pendente' || item.status === 'cancelado') && (
                        <div className="motel-field">
                            <label htmlFor="edit-status">Situação</label>
                            <select id="edit-status" name="status" defaultValue={item.status}>
                                <option value="pendente">Pendente</option>
                                <option value="cancelado">Cancelada</option>
                            </select>
                            {errors.status && <p className="motel-field-error">{errors.status}</p>}
                        </div>
                    )}
                    <div className="motel-field">
                        <label htmlFor="edit-notes">Observações</label>
                        <input id="edit-notes" name="observacoes" defaultValue={item.notes ?? ''} maxLength={500} />
                    </div>
                    <div className="motel-form-actions">
                        <button className="motel-secondary-button" type="button" onClick={onCancel}>
                            Cancelar
                        </button>
                        <button className="motel-primary-button" type="submit" disabled={processing}>
                            {processing ? 'Salvando...' : 'Salvar alterações'}
                        </button>
                    </div>
                </>
            )}
        </Form>
    );
}
