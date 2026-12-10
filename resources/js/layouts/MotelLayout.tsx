import { Form, Link, usePage } from '@inertiajs/react';
import { useEffect, useState, type ReactNode } from 'react';

import PrintFooter from '@/components/PrintFooter';
import type { SharedProps } from '@/types/shared';

interface MotelLayoutProps {
    section: string;
    page: string;
    children: ReactNode;
}

type ModuleId = 'motel' | 'stock' | 'finance' | 'settings';

type ModuleLink = {
    href: string;
    label: string;
    permissionKey?: string;
};

const modules: { id: ModuleId; label: string; links: ModuleLink[] }[] = [
    {
        id: 'motel',
        label: 'Motel',
        links: [
            { href: '/apartamentos', label: 'Mapa de Apartamentos', permissionKey: 'motel.apartments' },
            { href: '/governanca', label: 'Governança', permissionKey: 'motel.governance' },
            { href: '/governanca/relatorio', label: 'Relatório de governança', permissionKey: 'motel.governance' },
            { href: '/cadastros/tipos-de-quartos', label: 'Tipos de quartos', permissionKey: 'motel.room_types' },
            { href: '/cadastros/apartamentos', label: 'Apartamentos', permissionKey: 'motel.apartment_catalog' },
        ],
    },
    {
        id: 'stock',
        label: 'Estoque',
        links: [
            { href: '/estoque/produtos', label: 'Produtos', permissionKey: 'stock.products' },
            { href: '/estoque/categorias', label: 'Categorias', permissionKey: 'stock.categories' },
            { href: '/estoque/movimentacoes', label: 'Movimentações', permissionKey: 'stock.movements' },
            { href: '/estoque/fornecedores', label: 'Fornecedores', permissionKey: 'stock.suppliers' },
        ],
    },
    {
        id: 'finance',
        label: 'Financeiro',
        links: [
            { href: '/financeiro', label: 'Fluxo de caixa', permissionKey: 'finance.cashflow' },
            { href: '/financeiro/contas-pagar', label: 'Contas a pagar', permissionKey: 'finance.expenses' },
            { href: '/financeiro/contas-receber', label: 'Contas a receber', permissionKey: 'finance.receivables' },
            { href: '/financeiro/categorias', label: 'Categorias', permissionKey: 'finance.categories' },
            { href: '/financeiro/relatorios', label: 'Relatórios', permissionKey: 'finance.reports' },
        ],
    },
    {
        id: 'settings',
        label: 'Configurações',
        links: [
            { href: '/cadastros/usuarios', label: 'Usuários', permissionKey: 'settings.users' },
            {
                href: '/configuracoes/planos-de-acesso',
                label: 'Planos de acesso',
                permissionKey: 'settings.access_plans',
            },
            { href: '/configuracoes/sistema', label: 'Dados da empresa', permissionKey: 'settings.system' },
            { href: '/configuracoes/aparencia', label: 'Configurações' },
        ],
    },
];

export default function MotelLayout({ section, page, children }: MotelLayoutProps) {
    const { url, props, flash } = usePage<SharedProps>();
    const flashStatus = flash?.status;
    const status = typeof flashStatus === 'string' && flashStatus !== '' ? flashStatus : props.status;
    const current = url.split('?')[0];
    const [expandedModules, setExpandedModules] = useState<Record<ModuleId, boolean>>({
        motel: true,
        stock: true,
        finance: true,
        settings: true,
    });
    const [sidebarCollapsed, setSidebarCollapsed] = useState(() => {
        if (typeof window === 'undefined') {
            return false;
        }
        return window.localStorage.getItem('motel-sidebar-collapsed') === 'true';
    });
    useEffect(() => {
        window.localStorage.setItem('motel-sidebar-collapsed', String(sidebarCollapsed));
    }, [sidebarCollapsed]);
    const errors = props.errors as Record<string, string> | undefined;
    const errorMessages = errors ? Object.values(errors).filter((message) => typeof message === 'string') : [];

    function toggleModule(moduleId: ModuleId) {
        setExpandedModules((expanded) => ({ ...expanded, [moduleId]: !expanded[moduleId] }));
    }

    return (
        <div className={sidebarCollapsed ? 'motel-shell is-sidebar-collapsed' : 'motel-shell'}>
            <aside className="motel-sidebar">
                <Link href="/apartamentos" className="motel-brand" aria-label="Motel, apartamentos">
                    <span className="motel-brand-mark" aria-hidden="true">
                        M
                    </span>
                    <span className="motel-brand-copy">
                        <strong>{props.establishmentName ?? 'Motel'}</strong>
                        <small>GESTÃO DE HOSPEDAGEM</small>
                    </span>
                </Link>
                <nav aria-label="Módulos">
                    <div className="motel-sidebar-section">
                        <Link
                            href="/dashboard"
                            className={current === '/dashboard' ? 'motel-nav-link is-current' : 'motel-nav-link'}
                            aria-current={current === '/dashboard' ? 'page' : undefined}
                        >
                            <span className="motel-nav-indicator" aria-hidden="true" />
                            Dashboard
                        </Link>
                    </div>
                    {modules.map((module) => {
                        const expanded = expandedModules[module.id];
                        const accessOptions = props.user?.accessOptions ?? [];
                        const visibleLinks = module.links.filter(
                            (link) => !link.permissionKey || accessOptions.includes(link.permissionKey),
                        );
                        const active = visibleLinks.some((link) => current === link.href);
                        const linksId = `sidebar-module-${module.id}`;

                        return (
                            <section className="motel-sidebar-section" key={module.id}>
                                <button
                                    className={active ? 'motel-module-toggle is-active' : 'motel-module-toggle'}
                                    type="button"
                                    aria-expanded={expanded}
                                    aria-controls={linksId}
                                    onClick={() => toggleModule(module.id)}
                                >
                                    <span>{module.label}</span>
                                    <span
                                        className={
                                            expanded ? 'motel-module-chevron is-expanded' : 'motel-module-chevron'
                                        }
                                        aria-hidden="true"
                                    />
                                </button>
                                <div className="motel-module-links" id={linksId} hidden={!expanded}>
                                    {module.links.length === 0 ? (
                                        <p className="motel-module-empty">Itens deste módulo serão adicionados aqui.</p>
                                    ) : visibleLinks.length === 0 ? (
                                        <p className="motel-module-empty">Sem opções de acesso neste módulo.</p>
                                    ) : (
                                        visibleLinks.map((link) => {
                                            const currentLink = current === link.href;

                                            return (
                                                <Link
                                                    key={link.href}
                                                    href={link.href}
                                                    className={
                                                        currentLink ? 'motel-nav-link is-current' : 'motel-nav-link'
                                                    }
                                                    aria-current={currentLink ? 'page' : undefined}
                                                >
                                                    <span className="motel-nav-indicator" aria-hidden="true" />
                                                    {link.label}
                                                </Link>
                                            );
                                        })
                                    )}
                                </div>
                            </section>
                        );
                    })}
                </nav>

                <div className="motel-sidebar-footer">
                    <Form action="/logout" method="post">
                        <button className="motel-logout" type="submit">
                            Sair
                        </button>
                    </Form>
                </div>
            </aside>

            <main className="motel-main">
                <header className="motel-topbar">
                    <div className="motel-topbar-left">
                        <button
                            className="motel-sidebar-toggle"
                            type="button"
                            aria-label={sidebarCollapsed ? 'Expandir menu' : 'Recolher menu'}
                            title={sidebarCollapsed ? 'Expandir menu' : 'Recolher menu'}
                            aria-expanded={!sidebarCollapsed}
                            onClick={() => setSidebarCollapsed((collapsed) => !collapsed)}
                        >
                            <svg className="motel-menu-icon" viewBox="0 0 24 24" fill="none" aria-hidden="true">
                                <path
                                    d="M4 6.5h16M4 12h16M4 17.5h16"
                                    stroke="currentColor"
                                    strokeWidth="1.8"
                                    strokeLinecap="round"
                                />
                            </svg>
                        </button>
                        <span className="motel-breadcrumb">
                            {section} <span>/</span> {page}
                        </span>
                    </div>
                </header>
                <div className="motel-content">
                    {typeof status === 'string' && status !== '' && (
                        <p className="motel-status" role="status">
                            {status}
                        </p>
                    )}
                    {errorMessages.length > 0 && (
                        <div className="motel-page-error" role="alert">
                            {errorMessages.map((message) => (
                                <p key={message}>{message}</p>
                            ))}
                        </div>
                    )}
                    {children}
                    {current !== '/financeiro/relatorios' && current !== '/governanca/relatorio' && <PrintFooter />}
                </div>
            </main>
        </div>
    );
}
