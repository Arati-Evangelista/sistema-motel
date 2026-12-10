import { Form } from '@inertiajs/react';
import { useState } from 'react';

import CatalogDialog from '@/components/CatalogDialog';
import CatalogPagination from '@/components/CatalogPagination';
import TableActionButton from '@/components/TableActionButton';
import MotelLayout from '@/layouts/MotelLayout';
import { emailPattern, maskCpfCnpj, maskPhone } from '@/lib/masks';

interface Supplier {
    id: number;
    name: string;
    cpfCnpj: string | null;
    phone: string | null;
    email: string | null;
    notes: string | null;
    active: boolean;
}

interface Props {
    suppliers: Supplier[];
    pagination: Pagination;
    search: string;
}

interface Pagination {
    currentPage: number;
    lastPage: number;
    total: number;
    perPage: number;
}

type DialogState =
    | { mode: 'create' }
    | { mode: 'view' | 'edit' | 'delete'; supplier: Supplier }
    | null;

export default function Fornecedores({ suppliers, pagination, search }: Props) {
    const [dialog, setDialog] = useState<DialogState>(null);

    return (
        <MotelLayout section="Estoque" page="Fornecedores">
            <section className="motel-page-heading">
                <div>
                    <p className="motel-eyebrow">ESTOQUE</p>
                    <h1>Fornecedores</h1>
                    <p className="motel-page-description">Cadastre e mantenha os fornecedores de produtos.</p>
                </div>
                <CatalogPagination path="/estoque/fornecedores" search={search} pagination={pagination} />
                <button className="motel-primary-button" type="button" onClick={() => setDialog({ mode: 'create' })}>
                    Novo fornecedor
                </button>
            </section>

            <div className="motel-table-wrap">
                <table className="motel-table">
                    <thead>
                        <tr><th>NOME</th><th>CPF/CNPJ</th><th>TELEFONE</th><th>E-MAIL</th><th>SITUAÇÃO</th><th /></tr>
                    </thead>
                    <tbody>
                        {suppliers.length === 0 ? (
                            <tr><td colSpan={6}>Nenhum fornecedor cadastrado.</td></tr>
                        ) : suppliers.map((supplier) => (
                            <tr key={supplier.id}>
                                <td><strong>{supplier.name}</strong></td>
                                <td>{supplier.cpfCnpj ?? '—'}</td>
                                <td>{supplier.phone ?? '—'}</td>
                                <td>{supplier.email ?? '—'}</td>
                                <td>{supplier.active ? 'Ativo' : 'Inativo'}</td>
                                <td>
                                    <div className="motel-table-actions">
                                        <TableActionButton action="view" onClick={() => setDialog({ mode: 'view', supplier })} />
                                        <TableActionButton action="edit" onClick={() => setDialog({ mode: 'edit', supplier })} />
                                        <TableActionButton action="delete" onClick={() => setDialog({ mode: 'delete', supplier })} />
                                    </div>
                                </td>
                            </tr>
                        ))}
                    </tbody>
                </table>
            </div>

            {dialog?.mode === 'create' && (
                <CatalogDialog title="Novo fornecedor" onClose={() => setDialog(null)}>
                    <SupplierForm action="/estoque/fornecedores" method="post" onCancel={() => setDialog(null)} />
                </CatalogDialog>
            )}
            {dialog?.mode === 'edit' && (
                <CatalogDialog title="Editar fornecedor" onClose={() => setDialog(null)}>
                    <SupplierForm action={`/estoque/fornecedores/${dialog.supplier.id}`} method="put" supplier={dialog.supplier} onCancel={() => setDialog(null)} />
                </CatalogDialog>
            )}
            {dialog?.mode === 'view' && (
                <CatalogDialog title="Fornecedor" onClose={() => setDialog(null)}>
                    <dl className="motel-detail-list">
                        <div><dt>NOME</dt><dd>{dialog.supplier.name}</dd></div>
                        <div><dt>CPF/CNPJ</dt><dd>{dialog.supplier.cpfCnpj ?? '—'}</dd></div>
                        <div><dt>TELEFONE</dt><dd>{dialog.supplier.phone ?? '—'}</dd></div>
                        <div><dt>E-MAIL</dt><dd>{dialog.supplier.email ?? '—'}</dd></div>
                        <div><dt>OBSERVAÇÕES</dt><dd>{dialog.supplier.notes ?? '—'}</dd></div>
                        <div><dt>SITUAÇÃO</dt><dd>{dialog.supplier.active ? 'Ativo' : 'Inativo'}</dd></div>
                    </dl>
                </CatalogDialog>
            )}
            {dialog?.mode === 'delete' && (
                <CatalogDialog title="Excluir fornecedor" onClose={() => setDialog(null)}>
                    <p>Excluir o fornecedor {dialog.supplier.name}? Esta ação não pode ser desfeita.</p>
                    <Form action={`/estoque/fornecedores/${dialog.supplier.id}`} method="delete" className="motel-form-actions" onSuccess={() => setDialog(null)}>
                        {({ processing }) => (
                            <>
                                <button className="motel-secondary-button" type="button" onClick={() => setDialog(null)}>Cancelar</button>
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

function SupplierForm({ action, method, supplier, onCancel }: {
    action: string;
    method: 'post' | 'put';
    supplier?: Supplier;
    onCancel: () => void;
}) {
    const [documentType, setDocumentType] = useState<'CPF' | 'CNPJ'>(
        supplier?.cpfCnpj && supplier.cpfCnpj.replace(/\D/g, '').length > 11 ? 'CNPJ' : 'CPF',
    );

    return (
        <Form action={action} method={method} className="motel-form-grid" onSuccess={onCancel}>
            {({ errors, processing }) => (
                <>
                    <div className="motel-field">
                        <label htmlFor="supplier-name">Nome</label>
                        <input id="supplier-name" name="nome" defaultValue={supplier?.name ?? ''} required maxLength={255} />
                        {errors.nome && <p className="motel-field-error">{errors.nome}</p>}
                    </div>
                    <div className="motel-field">
                        <label htmlFor="supplier-cpf-cnpj">{documentType}</label>
                        <input
                            id="supplier-cpf-cnpj"
                            name="cpf_cnpj"
                            defaultValue={supplier?.cpfCnpj ?? ''}
                            required
                            maxLength={18}
                            placeholder={documentType === 'CPF' ? '000.000.000-00' : '00.000.000/0000-00'}
                            onChange={(event) => {
                                const masked = maskCpfCnpj(event.target.value);
                                const digits = masked.replace(/\D/g, '');
                                setDocumentType(digits.length > 11 ? 'CNPJ' : 'CPF');
                                event.target.value = masked;
                            }}
                        />
                        {errors.cpf_cnpj && <p className="motel-field-error">{errors.cpf_cnpj}</p>}
                    </div>
                    <div className="motel-field">
                        <label htmlFor="supplier-phone">Telefone</label>
                        <input
                            id="supplier-phone"
                            name="telefone"
                            defaultValue={supplier?.phone ?? ''}
                            maxLength={15}
                            onChange={(event) => {
                                event.target.value = maskPhone(event.target.value);
                            }}
                        />
                    </div>
                    <div className="motel-field">
                        <label htmlFor="supplier-email">E-mail</label>
                        <input
                            id="supplier-email"
                            name="email"
                            type="email"
                            defaultValue={supplier?.email ?? ''}
                            required
                            maxLength={255}
                            pattern={emailPattern}
                        />
                        {errors.email && <p className="motel-field-error">{errors.email}</p>}
                    </div>
                    <div className="motel-field">
                        <label htmlFor="supplier-active">Situação</label>
                        <select id="supplier-active" name="ativo" defaultValue={supplier?.active === false ? '0' : '1'}>
                            <option value="1">Ativo</option>
                            <option value="0">Inativo</option>
                        </select>
                    </div>
                    <div className="motel-field">
                        <label htmlFor="supplier-notes">Observações</label>
                        <input id="supplier-notes" name="observacoes" defaultValue={supplier?.notes ?? ''} maxLength={1000} />
                    </div>
                    <div className="motel-form-actions">
                        <button className="motel-secondary-button" type="button" onClick={onCancel}>Cancelar</button>
                        <button className="motel-primary-button" type="submit" disabled={processing}>
                            {processing ? 'Salvando...' : 'Salvar'}
                        </button>
                    </div>
                </>
            )}
        </Form>
    );
}
