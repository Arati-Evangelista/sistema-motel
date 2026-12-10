import { Form, router, usePage } from '@inertiajs/react';
import { useEffect, useState, type MouseEvent } from 'react';

import CatalogDialog from '@/components/CatalogDialog';
import MotelLayout from '@/layouts/MotelLayout';
import type { SharedProps } from '@/types/shared';
import { formatMoney, formatQuantity } from '@/lib/money';
import { maskCpf, maskPhone, maskPlate } from '@/lib/masks';

interface Charge {
    id: number;
    productName: string;
    quantity: string;
    unitPrice: string;
    total: string;
}

interface Stay {
    id: number;
    enteredAt: string;
    enteredAtInput: string;
    enteredAtEpoch: number;
    exitedAt: string | null;
    status: string;
    dailyRate: string;
    minutes: number;
    minutesToNextDaily: number;
    dailyAlert: boolean;
    chargesTotal: string;
    lodgingAmount: string;
    total: string;
    guestName: string;
    document: string;
    phone: string;
    plate: string | null;
    people: number;
    notes: string | null;
    paymentMethod: string | null;
    statementPrintedAt: string | null;
    printedExitAt: string | null;
    statementCurrent: boolean;
    charges: Charge[];
}

interface Apartment {
    id: number;
    number: string;
    typeName: string;
    typeDescription: string | null;
    status: ApartmentStatus;
    situation: 'ativo' | 'inativo';
    dailyRate: string;
    minutes: number;
    stay: Stay | null;
}

interface ProductOption {
    id: number;
    name: string;
    price: string;
    stock: string;
}

interface StatusBar {
    available: number;
    occupied: number;
    cleaning: number;
    maintenance: number;
    active: number;
    availableNumbers: string[];
    occupiedNumbers: string[];
    cleaningNumbers: string[];
    maintenanceNumbers: string[];
    activeNumbers: string[];
}

interface Props {
    apartments: Apartment[];
    products: ProductOption[];
    statusBar: StatusBar;
    clock: string;
    serverNowEpoch: number;
    dailyAlertMinutes: number;
}

type ApartmentStatus = 'disponivel' | 'ocupado' | 'limpeza' | 'manutencao';
type Filter = 'todos' | ApartmentStatus;
type Action = 'entrada' | 'saida' | 'lancamentos' | 'extrato' | 'limpeza';

function minutesUntilNextDaily(periodMinutes: number, elapsedMinutes: number): number {
    const period = Math.max(periodMinutes, 1);
    if (elapsedMinutes <= 0) {
        return period;
    }
    const periodos = Math.floor((elapsedMinutes + period - 1) / period);
    return periodos * period - elapsedMinutes;
}

export default function Apartamentos({
    apartments,
    products,
    statusBar,
    clock,
    serverNowEpoch,
    dailyAlertMinutes,
}: Props) {
    const [filter, setFilter] = useState<Filter>('todos');
    const [elapsedSinceLoad, setElapsedSinceLoad] = useState(0);
    const [menu, setMenu] = useState<{ apartment: Apartment; x: number; y: number } | null>(null);
    const [hovered, setHovered] = useState<{ apartment: Apartment; x: number; y: number; placeBelow: boolean } | null>(
        null,
    );
    const [dialog, setDialog] = useState<{ action: Action; apartmentId: number } | null>(null);
    const dialogApartment = dialog ? apartments.find((apartment) => apartment.id === dialog.apartmentId) : undefined;
    const visible = filter === 'todos' ? apartments : apartments.filter((apartment) => apartment.status === filter);
    const liveNowEpoch = serverNowEpoch + elapsedSinceLoad;

    useEffect(() => {
        setElapsedSinceLoad(0);
        const interval = window.setInterval(() => {
            setElapsedSinceLoad((seconds) => seconds + 15);
        }, 15_000);
        return () => window.clearInterval(interval);
    }, [serverNowEpoch]);

    function remainingMinutesFor(apartment: Apartment): number | null {
        if (apartment.status !== 'ocupado' || !apartment.stay) {
            return null;
        }
        if (elapsedSinceLoad === 0) {
            return apartment.stay.minutesToNextDaily;
        }
        const elapsedMinutes = Math.floor((liveNowEpoch - apartment.stay.enteredAtEpoch) / 60);
        return minutesUntilNextDaily(apartment.stay.minutes, elapsedMinutes);
    }

    function isDailyAlertActive(apartment: Apartment): boolean {
        const remaining = remainingMinutesFor(apartment);
        return remaining !== null && dailyAlertMinutes > 0 && remaining <= dailyAlertMinutes;
    }

    useEffect(() => {
        function close() {
            setMenu(null);
            setHovered(null);
        }
        window.addEventListener('click', close);
        window.addEventListener('scroll', close, true);
        window.addEventListener('blur', close);
        return () => {
            window.removeEventListener('click', close);
            window.removeEventListener('scroll', close, true);
            window.removeEventListener('blur', close);
        };
    }, []);

    function openMenu(event: MouseEvent, apartment: Apartment) {
        event.preventDefault();
        event.stopPropagation();
        setHovered(null);
        setMenu({ apartment, x: event.clientX, y: event.clientY });
    }

    function choose(action: Action, apartment: Apartment) {
        setMenu(null);
        setHovered(null);
        setDialog({ action, apartmentId: apartment.id });
    }

    function showApartmentDetails(card: HTMLElement, apartment: Apartment) {
        if (menu || dialog) {
            return;
        }
        const rect = card.getBoundingClientRect();
        const tooltipWidth = 280;
        const x = Math.max(
            tooltipWidth / 2 + 8,
            Math.min(rect.left + rect.width / 2, window.innerWidth - tooltipWidth / 2 - 8),
        );
        const placeBelow = rect.bottom + 150 < window.innerHeight;
        const y = placeBelow ? rect.bottom + 8 : rect.top - 8;
        setHovered({ apartment, x, y, placeBelow });
    }

    return (
        <MotelLayout section="Operação" page="Apartamentos">
            <section className="motel-page-heading">
                <div>
                    <p className="motel-eyebrow">OPERAÇÃO</p>
                    <h1>Apartamentos</h1>
                    <p className="motel-page-description">
                        Acompanhe a quantidade em cada status e use o botão direito do mouse para entrada, saída,
                        lançamentos e extrato.
                    </p>
                </div>
            </section>

            <section className="apartment-status-bar" aria-label="Status dos apartamentos">
                <StatusChip
                    label="Disponíveis"
                    count={statusBar.available}
                    tone="disponivel"
                    selected={filter === 'disponivel'}
                    onClick={() => setFilter(filter === 'disponivel' ? 'todos' : 'disponivel')}
                />
                <StatusChip
                    label="Ocupados"
                    count={statusBar.occupied}
                    tone="ocupado"
                    selected={filter === 'ocupado'}
                    onClick={() => setFilter(filter === 'ocupado' ? 'todos' : 'ocupado')}
                />
                <StatusChip
                    label="Limpeza"
                    count={statusBar.cleaning}
                    tone="limpeza"
                    selected={filter === 'limpeza'}
                    onClick={() => setFilter(filter === 'limpeza' ? 'todos' : 'limpeza')}
                />
                <StatusChip
                    label="Manutenção"
                    count={statusBar.maintenance}
                    tone="manutencao"
                    selected={filter === 'manutencao'}
                    onClick={() => setFilter(filter === 'manutencao' ? 'todos' : 'manutencao')}
                />
            </section>

            {visible.length === 0 ? (
                <div className="motel-empty-state">
                    <h3>Nenhum apartamento neste status</h3>
                    <p>Cadastre apartamentos ou escolha outro status na barra.</p>
                </div>
            ) : (
                <div className="apartment-board-grid">
                    {visible.map((apartment) => {
                        const remaining = remainingMinutesFor(apartment);
                        const alerting = isDailyAlertActive(apartment);
                        return (
                            <article
                                className={`motel-room-card is-${apartment.status}${alerting ? ' is-daily-alert' : ''}`}
                                key={apartment.id}
                                onContextMenu={(event) => openMenu(event, apartment)}
                                onMouseEnter={(event) => showApartmentDetails(event.currentTarget, apartment)}
                                onMouseLeave={() => setHovered(null)}
                            >
                                <div className="apartment-card-header">
                                    <p className="motel-room-number">{apartment.number}</p>
                                    <svg
                                        className="apartment-door-icon"
                                        viewBox="0 0 32 32"
                                        fill="none"
                                        stroke="currentColor"
                                        strokeWidth="1.8"
                                        strokeLinecap="round"
                                        strokeLinejoin="round"
                                        role="img"
                                        aria-label={`Porta do apartamento ${apartment.number}; status ${apartment.status}`}
                                    >
                                        <path d="M8 29V5.8c0-.9.6-1.7 1.5-1.9l12-2.3A2 2 0 0 1 24 3.5V29" />
                                        <path d="M5 29h22M8 7H5v22M21 5v24" />
                                        <circle cx="17.5" cy="16" r="1.1" fill="currentColor" stroke="none" />
                                    </svg>
                                </div>
                                <p className="apartment-card-description">{apartment.typeName}</p>
                                {alerting && remaining !== null && (
                                    <p className="apartment-daily-alert-badge" role="status">
                                        {remaining <= 0 ? 'Diária vencendo!' : `Diária em ${remaining} min`}
                                    </p>
                                )}
                            </article>
                        );
                    })}
                </div>
            )}

            {hovered && !menu && !dialog && (
                <div
                    className="apartment-hover-tooltip"
                    role="tooltip"
                    style={{
                        left: hovered.x,
                        top: hovered.y,
                        transform: hovered.placeBelow ? 'translate(-50%, 0)' : 'translate(-50%, -100%)',
                    }}
                >
                    <strong>Apartamento {hovered.apartment.number}</strong>
                    <dl>
                        <div>
                            <dt>Tipo</dt>
                            <dd>{hovered.apartment.typeName}</dd>
                        </div>
                        <div>
                            <dt>Status</dt>
                            <dd>{apartmentStatusLabel(hovered.apartment.status)}</dd>
                        </div>
                        <div>
                            <dt>Situação</dt>
                            <dd>{hovered.apartment.situation === 'ativo' ? 'Ativo' : 'Inativo'}</dd>
                        </div>
                        <div>
                            <dt>Diária</dt>
                            <dd>{formatMoney(hovered.apartment.dailyRate)}</dd>
                        </div>
                        <div>
                            <dt>Período</dt>
                            <dd>{hovered.apartment.minutes} min</dd>
                        </div>
                        {hovered.apartment.status === 'ocupado' && hovered.apartment.stay && (
                            <>
                                {hovered.apartment.stay.guestName && (
                                    <div>
                                        <dt>Hóspede</dt>
                                        <dd>{hovered.apartment.stay.guestName}</dd>
                                    </div>
                                )}
                                <div>
                                    <dt>Entrada</dt>
                                    <dd>{hovered.apartment.stay.enteredAt}</dd>
                                </div>
                                {(() => {
                                    const remaining = remainingMinutesFor(hovered.apartment);
                                    return remaining !== null ? (
                                        <div>
                                            <dt>Próx. diária</dt>
                                            <dd>{remaining <= 0 ? 'Menos de 1 min' : `em ${remaining} min`}</dd>
                                        </div>
                                    ) : null;
                                })()}
                                <div>
                                    <dt>Total</dt>
                                    <dd>{formatMoney(hovered.apartment.stay.total)}</dd>
                                </div>
                            </>
                        )}
                    </dl>
                </div>
            )}

            {menu && (
                <div
                    className="apartment-context-menu"
                    style={{ top: menu.y, left: menu.x }}
                    role="menu"
                    onClick={(event) => event.stopPropagation()}
                >
                    <p>Apto {menu.apartment.number}</p>
                    <MenuButton
                        label="Entrada"
                        disabled={!canEnter(menu.apartment)}
                        onClick={() => choose('entrada', menu.apartment)}
                    />
                    <MenuButton
                        label="Saída"
                        disabled={!canExit(menu.apartment)}
                        onClick={() => choose('saida', menu.apartment)}
                    />
                    <MenuButton
                        label="Lançamentos"
                        disabled={!canExit(menu.apartment)}
                        onClick={() => choose('lancamentos', menu.apartment)}
                    />
                    <MenuButton label="Extrato" disabled={false} onClick={() => choose('extrato', menu.apartment)} />
                    <MenuButton
                        label="Concluir limpeza"
                        disabled={menu.apartment.status !== 'limpeza'}
                        onClick={() => choose('limpeza', menu.apartment)}
                    />
                </div>
            )}

            {dialog?.action === 'entrada' && dialogApartment && (
                <CatalogDialog title="Registro de entrada" onClose={() => setDialog(null)}>
                    <EntryForm apartment={dialogApartment} clock={clock} onCancel={() => setDialog(null)} />
                </CatalogDialog>
            )}
            {dialog?.action === 'saida' && dialogApartment?.stay && (
                <CatalogDialog title="Registro de recebimento" onClose={() => setDialog(null)}>
                    <ExitForm
                        apartment={dialogApartment}
                        stay={dialogApartment.stay}
                        clock={clock}
                        onCancel={() => setDialog(null)}
                        onOpenStatement={() => setDialog({ action: 'extrato', apartmentId: dialogApartment.id })}
                    />
                </CatalogDialog>
            )}
            {dialog?.action === 'limpeza' && dialogApartment && (
                <CatalogDialog title={`Limpeza do ${dialogApartment.number}`} onClose={() => setDialog(null)}>
                    <p>Concluir a limpeza e liberar o apartamento {dialogApartment.number}?</p>
                    <ConfirmForm
                        action={`/apartamentos/${dialogApartment.id}/limpezas`}
                        label="Concluir limpeza"
                        onCancel={() => setDialog(null)}
                    />
                </CatalogDialog>
            )}
            {dialog?.action === 'lancamentos' && dialogApartment && (
                <CatalogDialog title={`Lançamentos do ${dialogApartment.number}`} onClose={() => setDialog(null)}>
                    <ChargeForm
                        apartmentId={dialogApartment.id}
                        products={products}
                        charges={dialogApartment.stay?.charges ?? []}
                        onCancel={() => setDialog(null)}
                    />
                </CatalogDialog>
            )}
            {dialog?.action === 'extrato' && dialogApartment && (
                <CatalogDialog title={`Extrato do ${dialogApartment.number}`} onClose={() => setDialog(null)}>
                    <Statement apartment={dialogApartment} clock={clock} onCancel={() => setDialog(null)} />
                </CatalogDialog>
            )}
        </MotelLayout>
    );
}

function moneyCents(value: string) {
    const [whole, fraction = ''] = value.split('.');
    const sign = whole.startsWith('-') ? -1 : 1;
    const digits = `${whole.replace('-', '')}${fraction.padEnd(2, '0').slice(0, 2)}`;

    return sign * Number(digits || '0');
}

function centsToMoney(cents: number) {
    const sign = cents < 0 ? '-' : '';
    const absolute = Math.abs(cents).toString().padStart(3, '0');

    return `${sign}${absolute.slice(0, -2)}.${absolute.slice(-2)}`;
}

function lodgingQuote(stay: Stay, exitAt: string) {
    const elapsed = Math.floor((Date.parse(exitAt) - Date.parse(stay.enteredAtInput)) / 60000);
    if (!exitAt || Number.isNaN(elapsed) || elapsed <= 0 || stay.minutes < 1) {
        return null;
    }

    const periods = Math.max(1, Math.ceil(elapsed / stay.minutes));
    const lodgingCents = moneyCents(stay.dailyRate) * periods;

    return {
        periods,
        lodging: centsToMoney(lodgingCents),
        total: centsToMoney(lodgingCents + moneyCents(stay.chargesTotal)),
    };
}

function canEnter(apartment: Apartment) {
    return apartment.situation === 'ativo' && apartment.status === 'disponivel';
}

function canExit(apartment: Apartment) {
    return apartment.status === 'ocupado' && apartment.stay?.status === 'ativa';
}

function StatusChip({
    label,
    count,
    tone,
    selected,
    onClick,
}: {
    label: string;
    count: number;
    tone: ApartmentStatus;
    selected: boolean;
    onClick: () => void;
}) {
    return (
        <button
            className={`apartment-status-chip is-${tone}${selected ? ' is-selected' : ''}`}
            type="button"
            onClick={onClick}
        >
            <strong>{label}</strong>
            <span>{count}</span>
        </button>
    );
}

function MenuButton({ label, disabled, onClick }: { label: string; disabled: boolean; onClick: () => void }) {
    return (
        <button type="button" role="menuitem" disabled={disabled} onClick={onClick}>
            {label}
        </button>
    );
}

function EntryForm({ apartment, clock, onCancel }: { apartment: Apartment; clock: string; onCancel: () => void }) {
    return (
        <Form
            action={`/apartamentos/${apartment.id}/entradas`}
            method="post"
            className="apartment-entry-form"
            onSuccess={onCancel}
        >
            {({ errors, processing }) => (
                <>
                    <dl className="apartment-entry-summary">
                        <div>
                            <dt>APARTAMENTO</dt>
                            <dd>{apartment.number}</dd>
                        </div>
                        <div>
                            <dt>TIPO</dt>
                            <dd>{apartment.typeName}</dd>
                        </div>
                        <div>
                            <dt>DIÁRIA</dt>
                            <dd>
                                {formatMoney(apartment.dailyRate)} / {apartment.minutes} min
                            </dd>
                        </div>
                    </dl>
                    {errors.entrada && <p className="motel-field-error">{errors.entrada}</p>}
                    <div className="motel-field">
                        <label htmlFor="nome">Nome do hóspede (opcional)</label>
                        <input id="nome" name="nome" maxLength={120} />
                        {errors.nome && <p className="motel-field-error">{errors.nome}</p>}
                    </div>
                    <div className="motel-field">
                        <label htmlFor="documento">Documento (opcional)</label>
                        <input
                            id="documento"
                            name="documento"
                            maxLength={14}
                            onChange={(event) => {
                                event.target.value = maskCpf(event.target.value);
                            }}
                        />
                        {errors.documento && <p className="motel-field-error">{errors.documento}</p>}
                    </div>
                    <div className="motel-field">
                        <label htmlFor="telefone">Telefone (opcional)</label>
                        <input
                            id="telefone"
                            name="telefone"
                            maxLength={15}
                            onChange={(event) => {
                                event.target.value = maskPhone(event.target.value);
                            }}
                        />
                        {errors.telefone && <p className="motel-field-error">{errors.telefone}</p>}
                    </div>
                    <div className="motel-field">
                        <label htmlFor="placa">Placa do veículo (opcional)</label>
                        <input
                            id="placa"
                            name="placa"
                            maxLength={7}
                            onChange={(event) => {
                                event.target.value = maskPlate(event.target.value);
                            }}
                        />
                        {errors.placa && <p className="motel-field-error">{errors.placa}</p>}
                    </div>
                    <div className="motel-field">
                        <label htmlFor="data_entrada">Data e hora de entrada</label>
                        <input
                            id="data_entrada"
                            name="data_entrada"
                            type="datetime-local"
                            defaultValue={clock}
                            required
                        />
                        {errors.data_entrada && <p className="motel-field-error">{errors.data_entrada}</p>}
                    </div>
                    <div className="motel-field">
                        <label htmlFor="pessoas">Pessoas</label>
                        <input id="pessoas" name="pessoas" type="number" min="1" max="20" defaultValue="1" required />
                        {errors.pessoas && <p className="motel-field-error">{errors.pessoas}</p>}
                    </div>
                    <div className="motel-field is-wide">
                        <label htmlFor="observacoes">Observações</label>
                        <textarea id="observacoes" name="observacoes" maxLength={500} rows={3} />
                        {errors.observacoes && <p className="motel-field-error">{errors.observacoes}</p>}
                    </div>
                    <div className="motel-form-actions">
                        <button className="motel-secondary-button" type="button" onClick={onCancel}>
                            Cancelar
                        </button>
                        <button className="motel-primary-button" type="submit" disabled={processing}>
                            {processing ? 'Registrando...' : 'Registrar entrada'}
                        </button>
                    </div>
                </>
            )}
        </Form>
    );
}

function ExitForm({
    apartment,
    stay,
    clock,
    onCancel,
    onOpenStatement,
}: {
    apartment: Apartment;
    stay: Stay;
    clock: string;
    onCancel: () => void;
    onOpenStatement: () => void;
}) {
    const exitAt = stay.printedExitAt || clock;
    const quote = lodgingQuote(stay, exitAt);
    const totalStr = quote ? quote.total : stay.total;
    const totalCents = moneyCents(totalStr);
    const canRegister = Boolean(stay.statementCurrent && stay.printedExitAt);

    const [payments, setPayments] = useState<
        { forma_pagamento: string; valor: string; modalidade_credito: 'a_vista' | 'parcelado'; parcelas: number }[]
    >([
        {
            forma_pagamento: stay.paymentMethod || 'dinheiro',
            valor: totalStr,
            modalidade_credito: 'a_vista',
            parcelas: 2,
        },
    ]);
    const [diffAction, setDiffAction] = useState<'completar' | 'desconto' | 'conta_receber'>('completar');
    const [diffReason, setDiffReason] = useState(stay.guestName || '');
    const [remainingDueDate, setRemainingDueDate] = useState(clock.slice(0, 10));
    const [step, setStep] = useState<'form' | 'receipt'>('form');
    const [receiptPrinted, setReceiptPrinted] = useState(false);
    const [printingReceipt, setPrintingReceipt] = useState(false);
    const [submitting, setSubmitting] = useState(false);
    const [submitErrors, setSubmitErrors] = useState<Record<string, string>>({});
    const [receiptTime, setReceiptTime] = useState(() => `${clock.slice(11, 16) || '00:00'}:00`);
    const { name: appName, establishmentName } = usePage<SharedProps>().props;

    useEffect(() => {
        setReceiptTime(formatTimeHms(new Date()));
        const timer = window.setInterval(() => {
            setReceiptTime(formatTimeHms(new Date()));
        }, 1000);
        return () => window.clearInterval(timer);
    }, []);

    useEffect(() => {
        setPayments([
            {
                forma_pagamento: stay.paymentMethod || 'dinheiro',
                valor: totalStr,
                modalidade_credito: 'a_vista',
                parcelas: 2,
            },
        ]);
    }, [totalStr, stay.paymentMethod]);

    const paidCents = payments.reduce((sum, item) => {
        const parsed = Number.parseFloat(item.valor);
        return sum + (Number.isFinite(parsed) && parsed > 0 ? Math.round(parsed * 100) : 0);
    }, 0);
    const cashCents = payments.reduce((sum, item) => {
        if (item.forma_pagamento !== 'dinheiro') {
            return sum;
        }
        const parsed = Number.parseFloat(item.valor);
        return sum + (Number.isFinite(parsed) && parsed > 0 ? Math.round(parsed * 100) : 0);
    }, 0);

    const diffCents = totalCents - paidCents;
    const changeCents = paidCents > totalCents ? paidCents - totalCents : 0;
    const missingCents = diffCents > 0 ? diffCents : 0;
    const validChange = changeCents === 0 || cashCents >= changeCents;

    const paymentResolved =
        paidCents > 0 &&
        validChange &&
        (missingCents === 0 ||
            diffAction === 'desconto' ||
            (diffAction === 'conta_receber' && diffReason.trim() !== ''));

    const serializedPayments = JSON.stringify(
        payments
            .map((item) => ({
                forma_pagamento: item.forma_pagamento,
                valor: (Number.isFinite(Number.parseFloat(item.valor)) ? Number.parseFloat(item.valor) : 0).toFixed(2),
                modalidade_credito: item.forma_pagamento === 'credito' ? item.modalidade_credito : undefined,
                parcelas:
                    item.forma_pagamento === 'credito'
                        ? item.modalidade_credito === 'parcelado'
                            ? item.parcelas
                            : 1
                        : undefined,
            }))
            .filter((item) => Number.parseFloat(item.valor) > 0),
    );

    function updatePayment(
        index: number,
        patch: Partial<{
            forma_pagamento: string;
            valor: string;
            modalidade_credito: 'a_vista' | 'parcelado';
            parcelas: number;
        }>,
    ) {
        setPayments((current) => current.map((item, idx) => (idx === index ? { ...item, ...patch } : item)));
    }

    function addRemainingPayment() {
        const used = new Set(payments.map((item) => item.forma_pagamento));
        const nextMethod = paymentOptions.find((opt) => !used.has(opt.value))?.value ?? 'dinheiro';
        setPayments((current) => [
            ...current,
            {
                forma_pagamento: nextMethod,
                valor: centsToMoney(Math.max(0, missingCents)),
                modalidade_credito: 'a_vista',
                parcelas: 2,
            },
        ]);
        setDiffAction('completar');
    }

    function removePayment(index: number) {
        setPayments((current) => current.filter((_, idx) => idx !== index));
    }

    function handlePrintReceipt() {
        setPrintingReceipt(true);
        let finished = false;
        const finish = () => {
            if (finished) {
                return;
            }
            finished = true;
            document.body.classList.remove('is-printing-receipt');
            window.removeEventListener('afterprint', finish);
            setPrintingReceipt(false);
            setReceiptPrinted(true);
        };
        document.body.classList.add('is-printing-receipt');
        window.addEventListener('afterprint', finish);
        const media = window.matchMedia('print');
        const onMedia = (event: MediaQueryListEvent) => {
            if (!event.matches) {
                media.removeEventListener('change', onMedia);
                finish();
            }
        };
        media.addEventListener('change', onMedia);
        const started = performance.now();
        window.print();
        if (!finished && performance.now() - started > 250) {
            finish();
        }
    }

    function confirmReceiptAndExit() {
        setSubmitting(true);
        setSubmitErrors({});
        router.post(
            `/apartamentos/${apartment.id}/saidas`,
            {
                data_saida: exitAt.slice(0, 16),
                forma_pagamento: payments[0]?.forma_pagamento || 'dinheiro',
                pagamentos_json: serializedPayments,
                ...(missingCents > 0 && diffAction !== 'completar'
                    ? {
                          diferenca_acao: diffAction,
                          diferenca_motivo: diffReason,
                          ...(diffAction === 'conta_receber' ? { vencimento_restante: remainingDueDate } : {}),
                      }
                    : {}),
            },
            {
                preserveScroll: true,
                onError: (errors) => {
                    setSubmitErrors(errors);
                    setStep('form');
                },
                onSuccess: () => {
                    onCancel();
                },
                onFinish: () => {
                    setSubmitting(false);
                },
            },
        );
    }

    const companyName =
        typeof establishmentName === 'string' && establishmentName.trim() !== '' ? establishmentName : 'Motel';
    const projectName = typeof appName === 'string' && appName.trim() !== '' ? appName : 'Motel';
    const paymentLabelOf = (value: string) => paymentOptions.find((option) => option.value === value)?.label ?? value;

    if (step === 'receipt') {
        const netTotal =
            missingCents > 0 && diffAction === 'desconto'
                ? centsToMoney(Math.max(0, totalCents - missingCents))
                : totalStr;

        return (
            <div className="apartment-statement">
                <article className="statement-sheet receipt-sheet" id="receipt-sheet">
                    <header>
                        <p className="statement-company-name">{companyName}</p>
                        <h3>Recibo de pagamento</h3>
                        <small>
                            Apartamento {apartment.number} · {apartment.typeName}
                        </small>
                    </header>
                    <dl>
                        {stay.guestName.trim() !== '' && (
                            <div>
                                <dt>Hóspede</dt>
                                <dd>{stay.guestName}</dd>
                            </div>
                        )}
                        {stay.document.trim() !== '' && (
                            <div>
                                <dt>Documento</dt>
                                <dd>{stay.document}</dd>
                            </div>
                        )}
                        {stay.plate && stay.plate.trim() !== '' && (
                            <div>
                                <dt>Placa</dt>
                                <dd>{stay.plate}</dd>
                            </div>
                        )}
                        <div className="statement-dates-row">
                            <div>
                                <dt>Entrada</dt>
                                <dd>{stay.enteredAt}</dd>
                            </div>
                            <div>
                                <dt>Saída</dt>
                                <dd>{exitAt.replace('T', ' ')}</dd>
                            </div>
                        </div>
                    </dl>
                    <table>
                        <thead>
                            <tr>
                                <th>Descrição</th>
                                <th>Qtd.</th>
                                <th>Valor</th>
                            </tr>
                        </thead>
                        <tbody>
                            <tr>
                                <td>
                                    Diária · {formatMoney(stay.dailyRate)} / {stay.minutes} min · {quote?.periods ?? 1}{' '}
                                    período{(quote?.periods ?? 1) > 1 ? 's' : ''}
                                </td>
                                <td>{quote?.periods ?? 1}</td>
                                <td>{formatMoney(quote ? quote.lodging : stay.lodgingAmount)}</td>
                            </tr>
                            {stay.charges.map((charge) => (
                                <tr key={charge.id}>
                                    <td>{charge.productName}</td>
                                    <td>{formatQuantity(charge.quantity)}</td>
                                    <td>{formatMoney(charge.total)}</td>
                                </tr>
                            ))}
                        </tbody>
                        <tfoot>
                            <tr>
                                <th colSpan={2}>Total</th>
                                <td>{formatMoney(netTotal)}</td>
                            </tr>
                        </tfoot>
                    </table>
                    <div className="receipt-payment-summary">
                        <p className="receipt-section-title">Pagamento recebido</p>
                        <ul>
                            {payments
                                .filter((item) => Number.parseFloat(item.valor) > 0)
                                .map((item, index) => (
                                    <li key={index}>
                                        <span>
                                            {paymentLabelOf(item.forma_pagamento)}
                                            {item.forma_pagamento === 'credito'
                                                ? item.modalidade_credito === 'parcelado'
                                                    ? ` (${item.parcelas}x)`
                                                    : ' (À vista)'
                                                : ''}
                                        </span>
                                        <strong>{formatMoney(Number.parseFloat(item.valor).toFixed(2))}</strong>
                                    </li>
                                ))}
                            {changeCents > 0 && (
                                <li>
                                    <span>Troco devolvido</span>
                                    <strong>{formatMoney(centsToMoney(changeCents))}</strong>
                                </li>
                            )}
                            {missingCents > 0 && diffAction === 'desconto' && (
                                <li>
                                    <span>Desconto concedido{diffReason.trim() ? ` (${diffReason.trim()})` : ''}</span>
                                    <strong>- {formatMoney(centsToMoney(missingCents))}</strong>
                                </li>
                            )}
                            {missingCents > 0 && diffAction === 'conta_receber' && (
                                <li>
                                    <span>Saldo em Contas a Receber ({diffReason.trim()})</span>
                                    <strong>{formatMoney(centsToMoney(missingCents))}</strong>
                                </li>
                            )}
                        </ul>
                    </div>
                    <footer className="statement-footer">
                        <span className="statement-footer-project">{projectName}</span>
                        <span className="statement-footer-meta">01/01 {receiptTime}</span>
                    </footer>
                </article>

                {!receiptPrinted ? (
                    <p className="statement-hint">
                        Imprima o recibo para liberar a confirmação de recebimento e concluir a saída.
                    </p>
                ) : (
                    <p className="statement-hint">
                        Recibo impresso. Clique em <strong>Confirmar recebimento</strong> para finalizar a saída.
                    </p>
                )}

                <div className="motel-form-actions">
                    <button
                        className="motel-secondary-button"
                        type="button"
                        disabled={submitting || printingReceipt}
                        onClick={() => {
                            setStep('form');
                            setReceiptPrinted(false);
                        }}
                    >
                        Voltar
                    </button>
                    <button
                        className="motel-secondary-button"
                        type="button"
                        disabled={submitting || printingReceipt}
                        onClick={handlePrintReceipt}
                    >
                        {printingReceipt ? 'Imprimindo...' : receiptPrinted ? 'Reimprimir recibo' : 'Imprimir recibo'}
                    </button>
                    <button
                        className="motel-primary-button"
                        type="button"
                        disabled={!receiptPrinted || submitting || printingReceipt}
                        onClick={confirmReceiptAndExit}
                    >
                        {submitting ? 'Confirmando...' : 'Confirmar recebimento'}
                    </button>
                </div>
            </div>
        );
    }

    const errors = submitErrors;

    return (
        <div className="apartment-entry-form">
            <>
                <dl className="apartment-entry-summary">
                    <div>
                        <dt>APARTAMENTO</dt>
                        <dd>{apartment.number}</dd>
                    </div>
                    <div>
                        <dt>TIPO</dt>
                        <dd>{apartment.typeName}</dd>
                    </div>
                    <div>
                        <dt>DIÁRIA</dt>
                        <dd>
                            {formatMoney(stay.dailyRate)} / {stay.minutes} min
                        </dd>
                    </div>
                </dl>
                {errors.saida && <p className="motel-field-error">{errors.saida}</p>}
                <div className="motel-field">
                    <label htmlFor="saida-nome">Nome do hóspede</label>
                    <input id="saida-nome" defaultValue={stay.guestName} readOnly />
                </div>
                <div className="motel-field">
                    <label htmlFor="saida-documento">Documento</label>
                    <input id="saida-documento" defaultValue={stay.document} readOnly />
                </div>
                <div className="motel-field">
                    <label htmlFor="saida-telefone">Telefone</label>
                    <input id="saida-telefone" defaultValue={stay.phone} readOnly />
                </div>
                <div className="motel-field">
                    <label htmlFor="saida-placa">Placa do veículo</label>
                    <input id="saida-placa" defaultValue={stay.plate || ''} readOnly />
                </div>
                <div className="motel-field">
                    <label htmlFor="saida-pessoas">Pessoas</label>
                    <input id="saida-pessoas" defaultValue={stay.people} readOnly />
                </div>
                <div className="motel-field">
                    <label htmlFor="saida-entrada">Data e hora de entrada</label>
                    <input id="saida-entrada" type="datetime-local" defaultValue={stay.enteredAtInput} readOnly />
                </div>
                <div className="motel-field is-wide">
                    <label htmlFor="saida-observacoes">Observações</label>
                    <textarea id="saida-observacoes" defaultValue={stay.notes || ''} readOnly rows={2} />
                </div>
                <div className="motel-field is-wide">
                    <label htmlFor="data_saida">Data e hora de saída (definida no extrato)</label>
                    <input id="data_saida" name="data_saida" type="datetime-local" value={exitAt} readOnly />
                    {errors.data_saida && <p className="motel-field-error">{errors.data_saida}</p>}
                </div>

                <dl className="apartment-exit-totals">
                    <div>
                        <dt>DIÁRIA</dt>
                        <dd>
                            {quote
                                ? `${formatMoney(quote.lodging)} · ${quote.periods} período${quote.periods > 1 ? 's' : ''}`
                                : '—'}
                        </dd>
                    </div>
                    <div>
                        <dt>CONSUMO</dt>
                        <dd>{formatMoney(stay.chargesTotal)}</dd>
                    </div>
                    <div>
                        <dt>TOTAL</dt>
                        <dd>{formatMoney(totalStr)}</dd>
                    </div>
                </dl>

                <input type="hidden" name="forma_pagamento" value={payments[0]?.forma_pagamento || 'dinheiro'} />
                <input type="hidden" name="pagamentos_json" value={serializedPayments} />
                {missingCents > 0 && diffAction !== 'completar' && (
                    <input type="hidden" name="diferenca_acao" value={diffAction} />
                )}

                <div className="motel-field is-wide">
                    <label>Recebimento (forma de pagamento e valor)</label>
                    <div className="exit-payments-list">
                        {payments.map((item, index) => {
                            const parsedValue = Number.parseFloat(item.valor);
                            const parcelPreview =
                                item.forma_pagamento === 'credito' &&
                                item.modalidade_credito === 'parcelado' &&
                                Number.isFinite(parsedValue) &&
                                parsedValue > 0
                                    ? (parsedValue / item.parcelas).toFixed(2)
                                    : null;

                            return (
                                <div className="exit-payment-block" key={index}>
                                    <div className="exit-payment-row">
                                        <select
                                            aria-label={`Forma de pagamento ${index + 1}`}
                                            value={item.forma_pagamento}
                                            onChange={(event) =>
                                                updatePayment(index, { forma_pagamento: event.target.value })
                                            }
                                        >
                                            {paymentOptions.map((option) => (
                                                <option key={option.value} value={option.value}>
                                                    {option.label}
                                                </option>
                                            ))}
                                        </select>
                                        <input
                                            aria-label={`Valor pago ${index + 1}`}
                                            type="number"
                                            min="0"
                                            step="0.01"
                                            value={item.valor}
                                            onChange={(event) => updatePayment(index, { valor: event.target.value })}
                                            required
                                        />
                                        {payments.length > 1 && (
                                            <button
                                                type="button"
                                                className="motel-secondary-button finance-small-button"
                                                onClick={() => removePayment(index)}
                                            >
                                                Remover
                                            </button>
                                        )}
                                    </div>
                                    {item.forma_pagamento === 'credito' && (
                                        <div className="exit-credit-options">
                                            <select
                                                aria-label={`Modalidade crédito ${index + 1}`}
                                                value={item.modalidade_credito}
                                                onChange={(event) =>
                                                    updatePayment(index, {
                                                        modalidade_credito: event.target.value as
                                                            | 'a_vista'
                                                            | 'parcelado',
                                                    })
                                                }
                                            >
                                                <option value="a_vista">Crédito à vista (1x)</option>
                                                <option value="parcelado">Crédito parcelado</option>
                                            </select>
                                            {item.modalidade_credito === 'parcelado' && (
                                                <select
                                                    aria-label={`Parcelas crédito ${index + 1}`}
                                                    value={item.parcelas}
                                                    onChange={(event) =>
                                                        updatePayment(index, {
                                                            parcelas: Number.parseInt(event.target.value, 10) || 2,
                                                        })
                                                    }
                                                >
                                                    {Array.from({ length: 11 }, (_, idx) => idx + 2).map((n) => (
                                                        <option key={n} value={n}>
                                                            {n}x
                                                            {Number.isFinite(parsedValue) && parsedValue > 0
                                                                ? ` de ${formatMoney((parsedValue / n).toFixed(2))}`
                                                                : ''}
                                                        </option>
                                                    ))}
                                                </select>
                                            )}
                                            {parcelPreview && (
                                                <small className="finance-subtext">
                                                    {item.parcelas}x de {formatMoney(parcelPreview)}
                                                </small>
                                            )}
                                        </div>
                                    )}
                                </div>
                            );
                        })}
                    </div>
                    {errors.forma_pagamento && <p className="motel-field-error">{errors.forma_pagamento}</p>}
                    {errors.valor_pago && <p className="motel-field-error">{errors.valor_pago}</p>}
                </div>

                {changeCents > 0 && validChange && (
                    <div className="exit-payment-banner is-change is-wide">
                        <strong>Troco a devolver: {formatMoney(centsToMoney(changeCents))}</strong>
                        <span>Valor efetivo lançado no caixa: {formatMoney(totalStr)}</span>
                    </div>
                )}

                {changeCents > 0 && !validChange && (
                    <div className="exit-payment-banner is-warning is-wide">
                        <strong>
                            Valor excede o total em {formatMoney(centsToMoney(changeCents))}. Troco só é permitido em
                            Dinheiro.
                        </strong>
                        <span>Ajuste o valor pago para liberar o registro de saída.</span>
                    </div>
                )}

                {missingCents > 0 && (
                    <div className="exit-payment-banner is-missing is-wide">
                        <div>
                            <strong>Falta receber: {formatMoney(centsToMoney(missingCents))}</strong>
                            <span>Escolha como tratar a diferença para liberar o registro de saída:</span>
                        </div>
                        <div className="exit-diff-options">
                            <button
                                type="button"
                                className="motel-secondary-button finance-small-button"
                                onClick={addRemainingPayment}
                            >
                                + Adicionar outra forma ({formatMoney(centsToMoney(missingCents))})
                            </button>
                            <label className="finance-checkbox">
                                <input
                                    type="radio"
                                    name="diff_choice_ui"
                                    checked={diffAction === 'desconto'}
                                    onChange={() => setDiffAction('desconto')}
                                />
                                <span>Conceder desconto de {formatMoney(centsToMoney(missingCents))}</span>
                            </label>
                            <label className="finance-checkbox">
                                <input
                                    type="radio"
                                    name="diff_choice_ui"
                                    checked={diffAction === 'conta_receber'}
                                    onChange={() => setDiffAction('conta_receber')}
                                />
                                <span>Lançar {formatMoney(centsToMoney(missingCents))} em Contas a Receber</span>
                            </label>
                        </div>
                        {diffAction === 'desconto' && (
                            <div className="motel-field" style={{ marginTop: 8 }}>
                                <label htmlFor="diferenca_motivo">Motivo do desconto (opcional)</label>
                                <input
                                    id="diferenca_motivo"
                                    name="diferenca_motivo"
                                    value={diffReason}
                                    onChange={(event) => setDiffReason(event.target.value)}
                                    placeholder="Ex.: Cortesia ou desconto autorizado"
                                    maxLength={255}
                                />
                            </div>
                        )}
                        {diffAction === 'conta_receber' && (
                            <div className="exit-receivable-fields">
                                <div className="motel-field">
                                    <label htmlFor="diferenca_motivo">Cliente / Pagador (obrigatório)</label>
                                    <input
                                        id="diferenca_motivo"
                                        name="diferenca_motivo"
                                        value={diffReason}
                                        onChange={(event) => setDiffReason(event.target.value)}
                                        placeholder="Nome do responsável pelo saldo"
                                        maxLength={255}
                                        required
                                    />
                                    {errors.diferenca_motivo && (
                                        <p className="motel-field-error">{errors.diferenca_motivo}</p>
                                    )}
                                </div>
                                <div className="motel-field">
                                    <label htmlFor="vencimento_restante">Vencimento do saldo</label>
                                    <input
                                        id="vencimento_restante"
                                        name="vencimento_restante"
                                        type="date"
                                        value={remainingDueDate}
                                        onChange={(event) => setRemainingDueDate(event.target.value)}
                                        required
                                    />
                                </div>
                            </div>
                        )}
                    </div>
                )}

                <div className="motel-form-actions">
                    <button className="motel-secondary-button" type="button" onClick={onCancel}>
                        Cancelar
                    </button>
                    {!canRegister && (
                        <p className="motel-field-error">
                            {!stay.statementPrintedAt
                                ? 'Imprima o extrato antes de registrar a saída.'
                                : 'A diária ou os lançamentos mudaram depois da impressão. Imprima o extrato novamente.'}
                        </p>
                    )}
                    {!canRegister && (
                        <button className="motel-secondary-button" type="button" onClick={onOpenStatement}>
                            Abrir extrato
                        </button>
                    )}
                    <button
                        className="motel-primary-button"
                        type="button"
                        disabled={!canRegister || !paymentResolved}
                        onClick={() => {
                            setReceiptPrinted(false);
                            setStep('receipt');
                        }}
                    >
                        Registrar saída
                    </button>
                </div>
            </>
        </div>
    );
}

function ConfirmForm({ action, label, onCancel }: { action: string; label: string; onCancel: () => void }) {
    return (
        <Form action={action} method="post" className="motel-form-actions" onSuccess={onCancel}>
            {({ processing }) => (
                <>
                    <button className="motel-secondary-button" type="button" onClick={onCancel}>
                        Cancelar
                    </button>
                    <button className="motel-primary-button" type="submit" disabled={processing}>
                        {processing ? 'Salvando...' : label}
                    </button>
                </>
            )}
        </Form>
    );
}

function ChargeForm({
    apartmentId,
    products,
    charges,
    onCancel,
}: {
    apartmentId: number;
    products: ProductOption[];
    charges: Charge[];
    onCancel: () => void;
}) {
    return (
        <div className="motel-form-grid">
            <Form
                action={`/apartamentos/${apartmentId}/lancamentos`}
                method="post"
                className="motel-form-grid"
                resetOnSuccess
                options={{ preserveScroll: true }}
            >
                {({ errors, processing }) => (
                    <>
                        <div className="motel-field">
                            <label htmlFor="product_id">Produto</label>
                            <select id="product_id" name="product_id" defaultValue="" required>
                                <option value="">Selecione</option>
                                {products.map((product) => (
                                    <option key={product.id} value={product.id}>
                                        {product.name} · {formatMoney(product.price)} · estoque{' '}
                                        {formatQuantity(product.stock)}
                                    </option>
                                ))}
                            </select>
                            {errors.product_id && <p className="motel-field-error">{errors.product_id}</p>}
                        </div>
                        <div className="motel-field">
                            <label htmlFor="quantidade">Quantidade</label>
                            <input
                                id="quantidade"
                                name="quantidade"
                                type="number"
                                min="0.001"
                                step="0.001"
                                defaultValue="1"
                                required
                            />
                            {errors.quantidade && <p className="motel-field-error">{errors.quantidade}</p>}
                        </div>
                        <div className="motel-form-actions">
                            <button className="motel-secondary-button" type="button" onClick={onCancel}>
                                Cancelar
                            </button>
                            <button
                                className="motel-primary-button"
                                type="submit"
                                disabled={processing || products.length === 0}
                            >
                                {processing ? 'Lançando...' : 'Lançar'}
                            </button>
                        </div>
                    </>
                )}
            </Form>

            {charges.length > 0 && (
                <div className="finance-settlement-history">
                    <h3>Consumos lançados ({charges.length})</h3>
                    <table className="motel-table">
                        <thead>
                            <tr>
                                <th>PRODUTO</th>
                                <th>QTD.</th>
                                <th className="finance-amount-cell">TOTAL</th>
                            </tr>
                        </thead>
                        <tbody>
                            {charges.map((charge) => (
                                <tr key={charge.id}>
                                    <td>{charge.productName}</td>
                                    <td>{formatQuantity(charge.quantity)}</td>
                                    <td className="finance-amount-cell">{formatMoney(charge.total)}</td>
                                </tr>
                            ))}
                        </tbody>
                    </table>
                </div>
            )}
        </div>
    );
}

const paymentOptions = [
    { value: 'dinheiro', label: 'Dinheiro' },
    { value: 'pix', label: 'Pix' },
    { value: 'debito', label: 'Cartão de débito' },
    { value: 'credito', label: 'Cartão de crédito' },
    { value: 'transferencia', label: 'Transferência' },
];

function apartmentStatusLabel(status: ApartmentStatus) {
    const labels: Record<ApartmentStatus, string> = {
        disponivel: 'Disponível',
        ocupado: 'Ocupado',
        limpeza: 'Limpeza',
        manutencao: 'Manutenção',
    };
    return labels[status];
}

function printStatement() {
    document.body.classList.add('is-printing-statement');
    const finish = () => {
        document.body.classList.remove('is-printing-statement');
        window.removeEventListener('afterprint', finish);
    };
    window.addEventListener('afterprint', finish);
    window.print();
}

function sameMinute(left: string | null, right: string) {
    return left !== null && left.slice(0, 16) === right.slice(0, 16);
}

function printAndSave(apartmentId: number, exitAt: string, onDone: (message: string | null) => void) {
    let saved = false;
    const save = () => {
        if (saved) {
            return;
        }
        saved = true;
        document.body.classList.remove('is-printing-statement');
        window.removeEventListener('afterprint', save);
        window.setTimeout(() => {
            let failed = false;
            router.post(
                `/apartamentos/${apartmentId}/extratos`,
                { data_saida: exitAt.slice(0, 16) },
                {
                    preserveScroll: true,
                    preserveState: true,
                    onError: (errors) => {
                        failed = true;
                        onDone(
                            errors.data_saida || errors.extrato || 'Não foi possível registrar a impressão do extrato.',
                        );
                    },
                    onFinish: () => {
                        if (!failed) {
                            onDone(null);
                        }
                    },
                },
            );
        }, 0);
    };

    document.body.classList.add('is-printing-statement');
    window.addEventListener('afterprint', save);
    const media = window.matchMedia('print');
    const onMedia = (event: MediaQueryListEvent) => {
        if (!event.matches) {
            media.removeEventListener('change', onMedia);
            save();
        }
    };
    media.addEventListener('change', onMedia);
    const started = performance.now();
    window.print();
    if (!saved && performance.now() - started > 250) {
        save();
    }
}

function formatTimeHms(date: Date) {
    const hours = String(date.getHours()).padStart(2, '0');
    const minutes = String(date.getMinutes()).padStart(2, '0');
    const seconds = String(date.getSeconds()).padStart(2, '0');
    return `${hours}:${minutes}:${seconds}`;
}

function Statement({ apartment, clock, onCancel }: { apartment: Apartment; clock: string; onCancel: () => void }) {
    const stay = apartment.stay;
    const { name: appName, establishmentName } = usePage<SharedProps>().props;
    const [exitAt, setExitAt] = useState(stay?.printedExitAt || clock);
    const [printError, setPrintError] = useState<string | null>(null);
    const [printing, setPrinting] = useState(false);
    const [printedTime, setPrintedTime] = useState(() => `${clock.slice(11, 16) || '00:00'}:00`);

    useEffect(() => {
        setPrintedTime(formatTimeHms(new Date()));
        const timer = window.setInterval(() => {
            setPrintedTime(formatTimeHms(new Date()));
        }, 1000);
        return () => window.clearInterval(timer);
    }, []);

    if (!stay) {
        return <p>Nenhuma hospedagem registrada neste apartamento.</p>;
    }

    const quote = stay.status === 'ativa' ? lodgingQuote(stay, exitAt) : null;
    const lodging = quote ? quote.lodging : stay.lodgingAmount;
    const total = quote ? quote.total : stay.total;
    const periods = quote?.periods ?? 1;
    const printed = stay.statementCurrent && sameMinute(stay.printedExitAt, exitAt) && stay.status === 'ativa';
    const companyName =
        typeof establishmentName === 'string' && establishmentName.trim() !== '' ? establishmentName : 'Motel';
    const projectName = typeof appName === 'string' && appName.trim() !== '' ? appName : 'Motel';

    return (
        <div className="apartment-statement">
            <article className="statement-sheet" id="statement-sheet">
                <header>
                    <p className="statement-company-name">{companyName}</p>
                    <h3>Extrato de hospedagem</h3>
                    <small>
                        Apartamento {apartment.number} · {apartment.typeName}
                    </small>
                </header>
                <dl>
                    {stay.guestName.trim() !== '' && (
                        <div>
                            <dt>Hóspede</dt>
                            <dd>{stay.guestName}</dd>
                        </div>
                    )}
                    {stay.document.trim() !== '' && (
                        <div>
                            <dt>Documento</dt>
                            <dd>{stay.document}</dd>
                        </div>
                    )}
                    {stay.plate && stay.plate.trim() !== '' && (
                        <div>
                            <dt>Placa</dt>
                            <dd>{stay.plate}</dd>
                        </div>
                    )}
                    <div className="statement-dates-row">
                        <div>
                            <dt>Entrada</dt>
                            <dd>{stay.enteredAt}</dd>
                        </div>
                        <div>
                            <dt>Saída</dt>
                            <dd>{stay.exitedAt || exitAt.replace('T', ' ')}</dd>
                        </div>
                    </div>
                </dl>
                <table>
                    <thead>
                        <tr>
                            <th>Descrição</th>
                            <th>Qtd.</th>
                            <th>Valor</th>
                        </tr>
                    </thead>
                    <tbody>
                        <tr>
                            <td>
                                Diária · {formatMoney(stay.dailyRate)} / {stay.minutes} min · {periods} período
                                {periods > 1 ? 's' : ''}
                            </td>
                            <td>{periods}</td>
                            <td>{formatMoney(lodging)}</td>
                        </tr>
                        {stay.charges.map((charge) => (
                            <tr key={charge.id}>
                                <td>{charge.productName}</td>
                                <td>{formatQuantity(charge.quantity)}</td>
                                <td>{formatMoney(charge.total)}</td>
                            </tr>
                        ))}
                    </tbody>
                    <tfoot>
                        <tr>
                            <th colSpan={2}>Total</th>
                            <td>{formatMoney(total)}</td>
                        </tr>
                    </tfoot>
                </table>
                <footer className="statement-footer">
                    <span className="statement-footer-project">{projectName}</span>
                    <span className="statement-footer-meta">01/01 {printedTime}</span>
                </footer>
            </article>
            {stay.status === 'ativa' && (
                <>
                    <div className="motel-field">
                        <label htmlFor="extrato-saida">Data e hora de saída</label>
                        <input
                            id="extrato-saida"
                            type="datetime-local"
                            value={exitAt}
                            onChange={(event) => setExitAt(event.target.value)}
                            required
                        />
                    </div>
                    <Form
                        action={`/apartamentos/${apartment.id}/extratos`}
                        method="post"
                        className="motel-form-grid statement-actions"
                    >
                        {({ errors, processing }) => (
                            <>
                                <input type="hidden" name="data_saida" value={exitAt} />
                                {(errors.data_saida || errors.extrato || printError) && (
                                    <div className="motel-field">
                                        {errors.data_saida && <p className="motel-field-error">{errors.data_saida}</p>}
                                        {errors.extrato && <p className="motel-field-error">{errors.extrato}</p>}
                                        {printError && <p className="motel-field-error">{printError}</p>}
                                    </div>
                                )}
                                <div className="motel-form-actions">
                                    <button
                                        className="motel-secondary-button"
                                        type="button"
                                        disabled={processing || printing}
                                        onClick={onCancel}
                                    >
                                        Cancelar
                                    </button>
                                    <button
                                        className="motel-primary-button"
                                        type="button"
                                        disabled={processing || printing}
                                        onClick={() => {
                                            setPrinting(true);
                                            setPrintError(null);
                                            printAndSave(apartment.id, exitAt, (message) => {
                                                setPrinting(false);
                                                if (message) {
                                                    setPrintError(message);
                                                    return;
                                                }
                                                onCancel();
                                            });
                                        }}
                                    >
                                        {printing
                                            ? 'Imprimindo...'
                                            : stay.statementPrintedAt
                                              ? 'Reimprimir'
                                              : 'Imprimir extrato'}
                                    </button>
                                </div>
                            </>
                        )}
                    </Form>
                    {!printed && (
                        <p className="statement-hint">
                            {stay.statementPrintedAt && !stay.statementCurrent
                                ? 'A diária ou os lançamentos mudaram depois da impressão. Imprima o extrato novamente para liberar a saída.'
                                : 'Imprima o extrato para liberar o registro de saída. Se alterar a saída, a diária ou os lançamentos, imprima novamente.'}
                        </p>
                    )}
                </>
            )}
            {stay.status !== 'ativa' && (
                <div className="motel-form-actions statement-actions">
                    <button className="motel-secondary-button" type="button" onClick={onCancel}>
                        Cancelar
                    </button>
                    <button className="motel-primary-button" type="button" onClick={printStatement}>
                        Reimprimir
                    </button>
                </div>
            )}
        </div>
    );
}
