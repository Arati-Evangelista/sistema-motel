import { Form, router } from '@inertiajs/react';
import { useState, type FormEvent } from 'react';

import CatalogDialog from '@/components/CatalogDialog';
import CatalogPagination from '@/components/CatalogPagination';
import TableActionButton from '@/components/TableActionButton';
import MotelLayout from '@/layouts/MotelLayout';

interface PermissionOption {
    key: string;
    label: string;
}

interface PermissionModule {
    key: string;
    label: string;
    options: PermissionOption[];
}

interface AccessPlan {
    id: number;
    name: string;
    description: string | null;
    isAdmin: boolean;
    optionKeys: string[];
    usersCount: number;
}

interface Pagination {
    currentPage: number;
    lastPage: number;
    total: number;
    perPage: number;
}

interface Props {
    plans: AccessPlan[];
    pagination: Pagination;
    search: string;
    modules: PermissionModule[];
}

type DialogState = { mode: 'create' } | { mode: 'view' | 'edit' | 'delete'; plan: AccessPlan } | null;

export default function PlanosDeAcesso({ plans, pagination, search, modules }: Props) {
    const [term, setTerm] = useState(search);
    const [dialog, setDialog] = useState<DialogState>(null);

    function submitSearch(event: FormEvent) {
        event.preventDefault();
        router.get('/configuracoes/planos-de-acesso', { search: term }, { preserveState: true, replace: true });
    }

    return (
        <MotelLayout section="Configurações" page="Planos de acesso">
            <section className="motel-page-heading">
                <div>
                    <p className="motel-eyebrow">CONFIGURAÇÕES</p>
                    <h1>Planos de acesso</h1>
                    <p className="motel-page-description">
                        Defina quais módulos e opções cada plano pode acessar.
                    </p>
                </div>
                <div className="motel-toolbar">
                    <form className="motel-search" onSubmit={submitSearch}>
                        <label className="sr-only" htmlFor="access-plan-search">
                            Buscar plano de acesso
                        </label>
                        <input
                            id="access-plan-search"
                            value={term}
                            onChange={(event) => setTerm(event.target.value)}
                            placeholder="Buscar plano"
                        />
                    </form>
                    <button className="motel-primary-button" type="button" onClick={() => setDialog({ mode: 'create' })}>
                        Novo plano
                    </button>
                </div>
            </section>

            <div className="motel-table-wrap">
                <table className="motel-table">
                    <thead>
                        <tr>
                            <th>PLANO</th>
                            <th>OPÇÕES DE ACESSO</th>
                            <th>USUÁRIOS</th>
                            <th />
                        </tr>
                    </thead>
                    <tbody>
                        {plans.length === 0 ? (
                            <tr>
                                <td colSpan={4}>Nenhum plano de acesso encontrado.</td>
                            </tr>
                        ) : (
                            plans.map((plan) => (
                                <tr key={plan.id}>
                                    <td>
                                        <strong>{plan.name}</strong>
                                        {plan.isAdmin && <small className="motel-current-user"> Administrador</small>}
                                        {plan.description && <small className="motel-plan-description">{plan.description}</small>}
                                    </td>
                                    <td>{plan.isAdmin ? 'Acesso total' : plan.optionKeys.length}</td>
                                    <td>{plan.usersCount}</td>
                                    <td>
                                        <div className="motel-table-actions">
                                            <TableActionButton
                                                action="view"
                                                onClick={() => setDialog({ mode: 'view', plan })}
                                            />
                                            {!plan.isAdmin && (
                                                <>
                                                    <TableActionButton
                                                        action="edit"
                                                        onClick={() => setDialog({ mode: 'edit', plan })}
                                                    />
                                                    {plan.usersCount === 0 && (
                                                        <TableActionButton
                                                            action="delete"
                                                            onClick={() => setDialog({ mode: 'delete', plan })}
                                                        />
                                                    )}
                                                </>
                                            )}
                                        </div>
                                    </td>
                                </tr>
                            ))
                        )}
                    </tbody>
                </table>
            </div>
            <CatalogPagination
                path="/configuracoes/planos-de-acesso"
                search={search}
                pagination={pagination}
            />

            {dialog?.mode === 'create' && (
                <CatalogDialog title="Novo plano de acesso" onClose={() => setDialog(null)}>
                    <AccessPlanForm
                        action="/configuracoes/planos-de-acesso"
                        method="post"
                        modules={modules}
                        onCancel={() => setDialog(null)}
                    />
                </CatalogDialog>
            )}
            {dialog?.mode === 'edit' && (
                <CatalogDialog title="Editar plano de acesso" onClose={() => setDialog(null)}>
                    <AccessPlanForm
                        action={`/configuracoes/planos-de-acesso/${dialog.plan.id}`}
                        method="put"
                        plan={dialog.plan}
                        modules={modules}
                        onCancel={() => setDialog(null)}
                    />
                </CatalogDialog>
            )}
            {dialog?.mode === 'view' && (
                <CatalogDialog title="Plano de acesso" onClose={() => setDialog(null)}>
                    <dl className="motel-detail-list">
                        <div>
                            <dt>NOME</dt>
                            <dd>{dialog.plan.name}</dd>
                        </div>
                        <div>
                            <dt>DESCRIÇÃO</dt>
                            <dd>{dialog.plan.description || 'Sem descrição.'}</dd>
                        </div>
                        <div>
                            <dt>USUÁRIOS</dt>
                            <dd>{dialog.plan.usersCount}</dd>
                        </div>
                    </dl>
                    <section className="motel-permission-summary">
                        <h3>Opções permitidas</h3>
                        {dialog.plan.isAdmin ? (
                            <p>Acesso total a todos os módulos e opções.</p>
                        ) : (
                            <ul>
                                {dialog.plan.optionKeys.map((key) => (
                                    <li key={key}>{permissionLabel(key, modules)}</li>
                                ))}
                            </ul>
                        )}
                    </section>
                </CatalogDialog>
            )}
            {dialog?.mode === 'delete' && (
                <CatalogDialog title="Excluir plano de acesso" onClose={() => setDialog(null)}>
                    <p>Excluir o plano {dialog.plan.name}? Esta ação não pode ser desfeita.</p>
                    <Form
                        action={`/configuracoes/planos-de-acesso/${dialog.plan.id}`}
                        method="delete"
                        className="motel-form-actions"
                        onSuccess={() => setDialog(null)}
                    >
                        {({ processing }) => (
                            <>
                                <button className="motel-secondary-button" type="button" onClick={() => setDialog(null)}>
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

function AccessPlanForm({
    action,
    method,
    plan,
    modules,
    onCancel,
}: {
    action: string;
    method: 'post' | 'put';
    plan?: AccessPlan;
    modules: PermissionModule[];
    onCancel: () => void;
}) {
    const [selected, setSelected] = useState(plan?.optionKeys ?? []);

    function toggleOption(key: string) {
        setSelected((current) =>
            current.includes(key) ? current.filter((value) => value !== key) : [...current, key],
        );
    }

    function toggleModule(module: PermissionModule) {
        const keys = module.options.map((option) => `${module.key}.${option.key}`);
        setSelected((current) => {
            const allSelected = keys.every((key) => current.includes(key));
            return allSelected
                ? current.filter((key) => !keys.includes(key))
                : [...new Set([...current, ...keys])];
        });
    }

    return (
        <Form action={action} method={method} className="motel-form-grid" onSuccess={onCancel}>
            {({ errors, processing }) => (
                <>
                    <div className="motel-field">
                        <label htmlFor="access-plan-name">Nome do plano</label>
                        <input
                            id="access-plan-name"
                            name="name"
                            defaultValue={plan?.name ?? ''}
                            required
                            maxLength={255}
                        />
                        {errors.name && <p className="motel-field-error">{errors.name}</p>}
                    </div>
                    <div className="motel-field">
                        <label htmlFor="access-plan-description">Descrição</label>
                        <textarea
                            id="access-plan-description"
                            name="description"
                            defaultValue={plan?.description ?? ''}
                            maxLength={1000}
                        />
                        {errors.description && <p className="motel-field-error">{errors.description}</p>}
                    </div>
                    <fieldset className="motel-permission-fieldset">
                        <legend>Permissões por módulo e opção</legend>
                        {modules.map((module) => {
                            const moduleKeys = module.options.map((option) => `${module.key}.${option.key}`);
                            const selectedCount = moduleKeys.filter((key) => selected.includes(key)).length;

                            return (
                                <section className="motel-permission-module" key={module.key}>
                                    <div className="motel-permission-module-heading">
                                        <strong>{module.label}</strong>
                                        {moduleKeys.length > 0 && (
                                            <button type="button" onClick={() => toggleModule(module)}>
                                                {selectedCount === moduleKeys.length ? 'Desmarcar módulo' : 'Selecionar módulo'}
                                            </button>
                                        )}
                                    </div>
                                    {module.options.length === 0 ? (
                                        <p className="motel-field-hint">Opções serão adicionadas quando este módulo estiver disponível.</p>
                                    ) : (
                                        <div className="motel-permission-options">
                                            {module.options.map((option) => {
                                                const key = `${module.key}.${option.key}`;

                                                return (
                                                    <label key={key}>
                                                        <input
                                                            type="checkbox"
                                                            checked={selected.includes(key)}
                                                            onChange={() => toggleOption(key)}
                                                        />
                                                        <span>{option.label}</span>
                                                    </label>
                                                );
                                            })}
                                        </div>
                                    )}
                                </section>
                            );
                        })}
                        <input type="hidden" name="option_keys" value={selected.join(',')} />
                        {errors.option_keys && <p className="motel-field-error">{errors.option_keys}</p>}
                    </fieldset>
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

function permissionLabel(key: string, modules: PermissionModule[]) {
    const [moduleKey, optionKey] = key.split('.');
    const module = modules.find((item) => item.key === moduleKey);
    const option = module?.options.find((item) => item.key === optionKey);

    return module && option ? `${module.label} — ${option.label}` : key;
}
