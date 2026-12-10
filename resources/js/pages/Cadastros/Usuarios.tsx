import { Form, router } from '@inertiajs/react';
import { useState, type FormEvent } from 'react';

import CatalogDialog from '@/components/CatalogDialog';
import TableActionButton from '@/components/TableActionButton';
import CatalogPagination from '@/components/CatalogPagination';
import MotelLayout from '@/layouts/MotelLayout';
import { emailPattern } from '@/lib/masks';

interface User {
    id: number;
    name: string;
    email: string;
    accessPlanId: number;
    accessPlanName: string;
}

interface AccessPlan {
    id: number;
    name: string;
    isAdmin: boolean;
}

interface Pagination {
    currentPage: number;
    lastPage: number;
    total: number;
    perPage: number;
}

interface Props {
    users: User[];
    pagination: Pagination;
    search: string;
    currentUserId: number;
    accessPlans: AccessPlan[];
}

type DialogState = { mode: 'create' } | { mode: 'view' | 'edit' | 'delete'; user: User } | null;

export default function Usuarios({ users, pagination, search, currentUserId, accessPlans }: Props) {
    const [term, setTerm] = useState(search);
    const [dialog, setDialog] = useState<DialogState>(null);

    function submitSearch(event: FormEvent) {
        event.preventDefault();
        router.get('/cadastros/usuarios', { search: term }, { preserveState: true, replace: true });
    }

    return (
        <MotelLayout section="Cadastros" page="Usuários">
            <section className="motel-page-heading">
                <div>
                    <p className="motel-eyebrow">CADASTROS</p>
                    <h1>Usuários</h1>
                    <p className="motel-page-description">Cadastre quem pode entrar no painel e mantenha nome, e-mail e senha.</p>
                </div>
                <div className="motel-toolbar">
                    <form className="motel-search" onSubmit={submitSearch}>
                        <label className="sr-only" htmlFor="user-search">
                            Buscar usuário
                        </label>
                        <input
                            id="user-search"
                            value={term}
                            onChange={(event) => setTerm(event.target.value)}
                            placeholder="Buscar por nome ou e-mail"
                        />
                    </form>
                    <button className="motel-primary-button" type="button" onClick={() => setDialog({ mode: 'create' })}>
                        Novo usuário
                    </button>
                </div>
            </section>

            <div className="motel-table-wrap">
                <table className="motel-table">
                    <thead>
                        <tr>
                            <th>NOME</th>
                            <th>E-MAIL</th>
                            <th>PLANO DE ACESSO</th>
                            <th />
                        </tr>
                    </thead>
                    <tbody>
                        {users.length === 0 ? (
                            <tr>
                                <td colSpan={4}>Nenhum usuário encontrado.</td>
                            </tr>
                        ) : (
                            users.map((user) => (
                                <tr key={user.id}>
                                    <td>
                                        <strong>{user.name}</strong>
                                        {user.id === currentUserId && <small className="motel-current-user"> Você</small>}
                                    </td>
                                    <td>{user.email}</td>
                                    <td>{user.accessPlanName}</td>
                                    <td>
                                        <div className="motel-table-actions">
                                            <TableActionButton action="view" onClick={() => setDialog({ mode: 'view', user })} />
                                            <TableActionButton action="edit" onClick={() => setDialog({ mode: 'edit', user })} />
                                            <TableActionButton action="delete" onClick={() => setDialog({ mode: 'delete', user })} />
                                        </div>
                                    </td>
                                </tr>
                            ))
                        )}
                    </tbody>
                </table>
            </div>
            <CatalogPagination path="/cadastros/usuarios" search={search} pagination={pagination} />

            {dialog?.mode === 'create' && (
                <CatalogDialog title="Novo usuário" onClose={() => setDialog(null)}>
                    <UserForm
                        action="/cadastros/usuarios"
                        method="post"
                        accessPlans={accessPlans}
                        onCancel={() => setDialog(null)}
                    />
                </CatalogDialog>
            )}
            {dialog?.mode === 'edit' && (
                <CatalogDialog title="Editar usuário" onClose={() => setDialog(null)}>
                    <UserForm
                        action={`/cadastros/usuarios/${dialog.user.id}`}
                        method="put"
                        user={dialog.user}
                        accessPlans={accessPlans}
                        onCancel={() => setDialog(null)}
                    />
                </CatalogDialog>
            )}
            {dialog?.mode === 'view' && (
                <CatalogDialog title="Usuário" onClose={() => setDialog(null)}>
                    <dl className="motel-detail-list">
                        <div>
                            <dt>NOME</dt>
                            <dd>{dialog.user.name}</dd>
                        </div>
                        <div>
                            <dt>E-MAIL</dt>
                            <dd>{dialog.user.email}</dd>
                        </div>
                        <div>
                            <dt>PLANO DE ACESSO</dt>
                            <dd>{dialog.user.accessPlanName}</dd>
                        </div>
                    </dl>
                </CatalogDialog>
            )}
            {dialog?.mode === 'delete' && (
                <CatalogDialog title="Excluir usuário" onClose={() => setDialog(null)}>
                    {dialog.user.id === currentUserId ? (
                        <p>Você não pode excluir o próprio usuário.</p>
                    ) : (
                        <>
                            <p>Excluir o usuário {dialog.user.name}? Esta ação não pode ser desfeita.</p>
                            <Form action={`/cadastros/usuarios/${dialog.user.id}`} method="delete" className="motel-form-actions" onSuccess={() => setDialog(null)}>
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
                        </>
                    )}
                </CatalogDialog>
            )}
        </MotelLayout>
    );
}

function UserForm({
    action,
    method,
    user,
    accessPlans,
    onCancel,
}: {
    action: string;
    method: 'post' | 'put';
    user?: User;
    accessPlans: AccessPlan[];
    onCancel: () => void;
}) {
    return (
        <Form action={action} method={method} className="motel-form-grid" onSuccess={onCancel}>
            {({ errors, processing }) => (
                <>
                    <div className="motel-field">
                        <label htmlFor="name">Nome</label>
                        <input id="name" name="name" defaultValue={user?.name ?? ''} required maxLength={255} />
                        {errors.name && <p className="motel-field-error">{errors.name}</p>}
                    </div>
                    <div className="motel-field">
                        <label htmlFor="email">E-mail</label>
                        <input
                            id="email"
                            name="email"
                            type="email"
                            defaultValue={user?.email ?? ''}
                            required
                            maxLength={255}
                            pattern={emailPattern}
                        />
                        {errors.email && <p className="motel-field-error">{errors.email}</p>}
                    </div>
                    <div className="motel-field">
                        <label htmlFor="access_plan_id">Plano de acesso</label>
                        <select
                            id="access_plan_id"
                            name="access_plan_id"
                            defaultValue={String(
                                user?.accessPlanId ?? accessPlans.find((plan) => plan.isAdmin)?.id ?? accessPlans[0]?.id ?? '',
                            )}
                            required
                        >
                            <option value="" disabled>
                                Selecione um plano
                            </option>
                            {accessPlans.map((plan) => (
                                <option key={plan.id} value={plan.id}>
                                    {plan.name}
                                </option>
                            ))}
                        </select>
                        {errors.access_plan_id && <p className="motel-field-error">{errors.access_plan_id}</p>}
                    </div>
                    <div className="motel-field">
                        <label htmlFor="password">{user ? 'Nova senha' : 'Senha'}</label>
                        <input
                            id="password"
                            name="password"
                            type="password"
                            autoComplete="new-password"
                            required={!user}
                            minLength={user ? undefined : 8}
                        />
                        {user && <p className="motel-field-hint">Deixe em branco para manter a senha atual.</p>}
                        {errors.password && <p className="motel-field-error">{errors.password}</p>}
                    </div>
                    <div className="motel-field">
                        <label htmlFor="password_confirmation">Confirmar senha</label>
                        <input
                            id="password_confirmation"
                            name="password_confirmation"
                            type="password"
                            autoComplete="new-password"
                            required={!user}
                            minLength={user ? undefined : 8}
                        />
                        {errors.password_confirmation && <p className="motel-field-error">{errors.password_confirmation}</p>}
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
