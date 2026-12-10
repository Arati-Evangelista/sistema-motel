import { Form, usePage } from '@inertiajs/react';
import { useEffect, useState } from 'react';

import MotelLayout from '@/layouts/MotelLayout';
import {
    COLOR_PLANS,
    DEFAULT_COLOR_PALETTE,
    applyColorPalette,
    resolveColorPalette,
    resolvedTheme,
} from '@/lib/appearance';
import type { ColorPalette, SharedProps } from '@/types/shared';

const sectorFields: { key: keyof ColorPalette; label: string; description: string }[] = [
    { key: 'sidebarBg', label: 'Menu lateral', description: 'Cor de fundo da barra de navegação à esquerda.' },
    { key: 'topbarBg', label: 'Barra superior', description: 'Cor de fundo do cabeçalho superior da página.' },
    { key: 'pageBg', label: 'Fundo da página', description: 'Cor de fundo geral da área de conteúdo.' },
    { key: 'surfaceBg', label: 'Cartões e tabelas', description: 'Fundo dos painéis, cartões KPI e tabelas.' },
    { key: 'accent', label: 'Cor principal', description: 'Botões primários, itens ativos e destaques.' },
    { key: 'text', label: 'Textos e títulos', description: 'Cor principal dos títulos e textos da tela.' },
];

export default function Aparencia() {
    const { user } = usePage<SharedProps>().props;
    const [activeTab, setActiveTab] = useState<'tema' | 'avisos'>('tema');
    const [theme, setTheme] = useState<'light' | 'dark' | 'system'>(user?.appearanceTheme ?? 'light');
    const [colorPlan, setColorPlan] = useState<string>(user?.colorPlan ?? 'floresta');
    const [palette, setPalette] = useState<ColorPalette>(() => resolveColorPalette(user));
    const [dailyAlertMinutes, setDailyAlertMinutes] = useState<string>(String(user?.dailyAlertMinutes ?? 15));

    useEffect(() => {
        if (typeof window === 'undefined') {
            return;
        }
        const prefersDark = window.matchMedia('(prefers-color-scheme: dark)').matches;
        const activeTheme = resolvedTheme(theme, prefersDark);
        document.documentElement.dataset.theme = activeTheme;
        applyColorPalette(palette, activeTheme);
    }, [theme, palette]);

    function selectPlan(planKey: (typeof COLOR_PLANS)[number]['key']) {
        const preset = COLOR_PLANS.find((plan) => plan.key === planKey);
        if (!preset) {
            return;
        }
        setColorPlan(preset.key);
        setPalette({ ...preset.palette });
    }

    function updateSectorColor(key: keyof ColorPalette, value: string) {
        setColorPlan('personalizado');
        setPalette((current) => ({ ...current, [key]: value }));
    }

    function restoreDefault() {
        setTheme('light');
        setColorPlan('floresta');
        setPalette({ ...DEFAULT_COLOR_PALETTE });
        setDailyAlertMinutes('15');
    }

    return (
        <MotelLayout section="Configurações" page="Configurações">
            <section className="motel-page-heading">
                <div>
                    <p className="motel-eyebrow">CONFIGURAÇÕES</p>
                    <h1>Configurações</h1>
                    <p className="motel-page-description">
                        Configure a aparência do sistema e os avisos operacionais do Mapa de Apartamentos.
                    </p>
                </div>
            </section>

            <nav className="finance-report-tabs" role="tablist" aria-label="Abas de configurações">
                <button
                    type="button"
                    role="tab"
                    aria-selected={activeTab === 'tema'}
                    className={activeTab === 'tema' ? 'finance-report-tab is-active' : 'finance-report-tab'}
                    onClick={() => setActiveTab('tema')}
                >
                    Tema
                </button>
                <button
                    type="button"
                    role="tab"
                    aria-selected={activeTab === 'avisos'}
                    className={activeTab === 'avisos' ? 'finance-report-tab is-active' : 'finance-report-tab'}
                    onClick={() => setActiveTab('avisos')}
                >
                    Avisos
                </button>
            </nav>

            <Form action="/configuracoes/aparencia" method="put" className="motel-settings">
                {({ errors, processing }) => (
                    <section className="motel-settings-section">
                        <input type="hidden" name="color_plan" value={colorPlan} />
                        <input type="hidden" name="color_palette" value={JSON.stringify(palette)} />

                        <div role="tabpanel" hidden={activeTab !== 'tema'}>
                            <fieldset className="motel-appearance-options">
                                <legend>Tema</legend>
                                <p className="motel-field-hint">Escolha como as telas do sistema serão exibidas.</p>
                                <div className="motel-theme-row">
                                    <label>
                                        <input
                                            type="radio"
                                            name="appearance_theme"
                                            value="light"
                                            checked={theme === 'light'}
                                            onChange={() => setTheme('light')}
                                        />
                                        <span>
                                            <strong>Claro</strong>
                                            <small>Usar cores claras e plano personalizado por setor.</small>
                                        </span>
                                    </label>
                                    <label>
                                        <input
                                            type="radio"
                                            name="appearance_theme"
                                            value="dark"
                                            checked={theme === 'dark'}
                                            onChange={() => setTheme('dark')}
                                        />
                                        <span>
                                            <strong>Escuro</strong>
                                            <small>Usar cores escuras com a cor principal escolhida.</small>
                                        </span>
                                    </label>
                                    <label>
                                        <input
                                            type="radio"
                                            name="appearance_theme"
                                            value="system"
                                            checked={theme === 'system'}
                                            onChange={() => setTheme('system')}
                                        />
                                        <span>
                                            <strong>Seguir o sistema</strong>
                                            <small>Acompanhar a configuração do dispositivo.</small>
                                        </span>
                                    </label>
                                </div>
                                {errors.appearance_theme && (
                                    <p className="motel-field-error">{errors.appearance_theme}</p>
                                )}
                            </fieldset>

                        <fieldset className="motel-appearance-options color-plan-fieldset">
                            <legend>Planos de cores</legend>
                            <p className="motel-field-hint">
                                Selecione um plano pronto para aplicar instantaneamente ou ajuste cada setor abaixo.
                            </p>
                            <div className="color-plans-grid">
                                {COLOR_PLANS.map((plan) => (
                                    <button
                                        key={plan.key}
                                        type="button"
                                        className={
                                            colorPlan === plan.key ? 'color-plan-card is-selected' : 'color-plan-card'
                                        }
                                        onClick={() => selectPlan(plan.key)}
                                    >
                                        <div className="color-plan-swatches" aria-hidden="true">
                                            <span style={{ background: plan.palette.sidebarBg }} />
                                            <span style={{ background: plan.palette.pageBg }} />
                                            <span style={{ background: plan.palette.accent }} />
                                            <span style={{ background: plan.palette.text }} />
                                        </div>
                                        <strong>{plan.name}</strong>
                                        <small>{plan.description}</small>
                                    </button>
                                ))}
                            </div>
                            {errors.color_plan && <p className="motel-field-error">{errors.color_plan}</p>}
                        </fieldset>

                        <fieldset className="motel-appearance-options color-plan-fieldset">
                            <legend>
                                Cores por setor da página{' '}
                                {colorPlan === 'personalizado' && (
                                    <span className="finance-badge is-parcial">Personalizado</span>
                                )}
                            </legend>
                            <p className="motel-field-hint">
                                Clique na cor de qualquer setor para visualizar imediatamente como a página vai ficar.
                            </p>
                            <div className="color-sectors-grid">
                                {sectorFields.map((sector) => (
                                    <label className="color-sector-item" key={sector.key}>
                                        <div className="color-sector-copy">
                                            <strong>{sector.label}</strong>
                                            <small>{sector.description}</small>
                                        </div>
                                        <div className="color-sector-picker">
                                            <input
                                                type="color"
                                                value={palette[sector.key]}
                                                aria-label={sector.label}
                                                onChange={(event) => updateSectorColor(sector.key, event.target.value)}
                                            />
                                            <code>{palette[sector.key].toUpperCase()}</code>
                                        </div>
                                    </label>
                                ))}
                            </div>
                            {errors.color_palette && <p className="motel-field-error">{errors.color_palette}</p>}
                        </fieldset>

                            <fieldset className="motel-appearance-options motel-appearance-motion">
                                <legend>Movimento</legend>
                                <label>
                                    <input
                                        type="checkbox"
                                        name="reduce_motion"
                                        value="1"
                                        defaultChecked={user?.reduceMotion}
                                    />
                                    <span>
                                        <strong>Reduzir animações</strong>
                                        <small>Minimizar transições e efeitos de movimento.</small>
                                    </span>
                                </label>
                            </fieldset>
                        </div>

                        <div role="tabpanel" hidden={activeTab !== 'avisos'}>
                            <fieldset className="motel-appearance-options">
                                <legend>Aviso de virada de diária</legend>
                                <p className="motel-field-hint">
                                    Define com quantos minutos de antecedência o cartão do apartamento ocupado deve
                                    piscar no Mapa de Apartamentos para avisar o hóspede antes de gerar uma nova
                                    diária. Informe 0 para desativar.
                                </p>
                                <div className="motel-field motel-alert-setting-field">
                                    <label htmlFor="daily_alert_minutes">Avisar quando faltarem (minutos)</label>
                                    <input
                                        id="daily_alert_minutes"
                                        type="number"
                                        name="daily_alert_minutes"
                                        min={0}
                                        max={1440}
                                        step={1}
                                        value={dailyAlertMinutes}
                                        onChange={(event) => setDailyAlertMinutes(event.target.value)}
                                    />
                                    {errors.daily_alert_minutes && (
                                        <p className="motel-field-error">{errors.daily_alert_minutes}</p>
                                    )}
                                </div>
                            </fieldset>
                        </div>

                        <div className="motel-form-actions">
                            <button className="motel-secondary-button" type="button" onClick={restoreDefault}>
                                Restaurar padrão
                            </button>
                            <button className="motel-primary-button" type="submit" disabled={processing}>
                                {processing ? 'Salvando...' : 'Salvar preferências'}
                            </button>
                        </div>
                    </section>
                )}
            </Form>
        </MotelLayout>
    );
}
