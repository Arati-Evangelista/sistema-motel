import { Form } from '@inertiajs/react';
import { useEffect, useRef, useState, type ChangeEventHandler } from 'react';

import MotelLayout from '@/layouts/MotelLayout';
import { lookupCep, mergeCepAddress, type CepAddress } from '@/lib/cep';
import { emailPattern, maskCep, maskCnpj, maskPhone } from '@/lib/masks';

interface SystemSettings {
    nome: string;
    razaoSocial: string | null;
    cnpj: string | null;
    telefone: string | null;
    email: string | null;
    cep: string | null;
    logradouro: string | null;
    numero: string | null;
    complemento: string | null;
    bairro: string | null;
    cidade: string | null;
    uf: string | null;
    observacao: string | null;
}

interface Props {
    settings: SystemSettings;
}

export default function Sistema({ settings }: Props) {
    const [cep, setCep] = useState(settings.cep ?? '');
    const [address, setAddress] = useState<CepAddress>({
        logradouro: settings.logradouro ?? '',
        bairro: settings.bairro ?? '',
        cidade: settings.cidade ?? '',
        uf: settings.uf ?? '',
    });
    const [lookupStatus, setLookupStatus] = useState<'idle' | 'loading' | 'not-found' | 'error'>('idle');
    const activeLookup = useRef<AbortController | null>(null);

    useEffect(() => () => activeLookup.current?.abort(), []);

    function updateAddress(field: keyof CepAddress, value: string) {
        setAddress((current) => ({ ...current, [field]: value }));
    }

    async function searchCep(value: string) {
        activeLookup.current?.abort();
        activeLookup.current = null;
        if (!/^\d{5}-?\d{3}$/.test(value)) {
            setLookupStatus('idle');
            return;
        }

        const controller = new AbortController();
        activeLookup.current = controller;
        const previousAddress = address;
        setLookupStatus('loading');
        const timeout = setTimeout(() => {
            if (activeLookup.current === controller) {
                controller.abort();
                activeLookup.current = null;
                setLookupStatus('error');
            }
        }, 10000);

        try {
            const result = await lookupCep(value.replace('-', ''), controller.signal);
            if (activeLookup.current !== controller || controller.signal.aborted) return;
            if (result === null) {
                setLookupStatus('not-found');
                return;
            }
            setAddress((current) => mergeCepAddress(current, previousAddress, result));
            setLookupStatus('idle');
        } catch {
            if (activeLookup.current === controller && !controller.signal.aborted) {
                setLookupStatus('error');
            }
        } finally {
            clearTimeout(timeout);
            if (activeLookup.current === controller) activeLookup.current = null;
        }
    }

    return (
        <MotelLayout section="Configurações" page="Dados da empresa">
            <section className="motel-page-heading">
                <div>
                    <p className="motel-eyebrow">CONFIGURAÇÕES</p>
                    <h1>Dados da empresa</h1>
                    <p className="motel-page-description">
                        Dados básicos do estabelecimento usados na identificação do sistema.
                    </p>
                </div>
            </section>

            <Form action="/configuracoes/sistema" method="put" className="motel-settings">
                {({ errors, processing }) => (
                    <>
                        <section className="motel-settings-section">
                            <h2>Identificação</h2>
                            <div className="motel-settings-grid">
                                <Field
                                    id="nome"
                                    name="nome"
                                    label="Nome do estabelecimento"
                                    defaultValue={settings.nome}
                                    required
                                    maxLength={255}
                                    error={errors.nome}
                                />
                                <Field
                                    id="razao_social"
                                    name="razao_social"
                                    label="Razão social"
                                    defaultValue={settings.razaoSocial ?? ''}
                                    maxLength={255}
                                    error={errors.razao_social}
                                />
                                <Field
                                    id="cnpj"
                                    name="cnpj"
                                    label="CNPJ"
                                    defaultValue={settings.cnpj ?? ''}
                                    maxLength={18}
                                    placeholder="00.000.000/0000-00"
                                    error={errors.cnpj}
                                    onChange={(event) => {
                                        event.target.value = maskCnpj(event.target.value);
                                    }}
                                />
                                <Field
                                    id="telefone"
                                    name="telefone"
                                    label="Telefone"
                                    defaultValue={settings.telefone ?? ''}
                                    maxLength={20}
                                    error={errors.telefone}
                                    onChange={(event) => {
                                        event.target.value = maskPhone(event.target.value);
                                    }}
                                />
                                <Field
                                    id="email"
                                    name="email"
                                    label="E-mail"
                                    type="email"
                                    defaultValue={settings.email ?? ''}
                                    maxLength={255}
                                    error={errors.email}
                                    pattern={emailPattern}
                                />
                            </div>
                        </section>

                        <section className="motel-settings-section">
                            <h2>Endereço</h2>
                            <div className="motel-settings-grid">
                                <Field
                                    id="cep"
                                    name="cep"
                                    label="CEP"
                                    value={cep}
                                    onChange={(event) => {
                                        const masked = maskCep(event.target.value);
                                        setCep(masked);
                                        void searchCep(masked);
                                    }}
                                    maxLength={9}
                                    placeholder="00000-000"
                                    error={errors.cep}
                                />
                                <div className="motel-settings-span" aria-live="polite">
                                    {lookupStatus === 'loading' && (
                                        <p className="motel-field-hint">Consultando CEP...</p>
                                    )}
                                    {lookupStatus === 'not-found' && (
                                        <p className="motel-field-error">
                                            CEP não encontrado. Preencha o endereço manualmente.
                                        </p>
                                    )}
                                    {lookupStatus === 'error' && (
                                        <p className="motel-field-error">
                                            Não foi possível consultar o CEP. Preencha o endereço manualmente ou{' '}
                                            <button type="button" onClick={() => void searchCep(cep)}>
                                                tente novamente
                                            </button>
                                            .
                                        </p>
                                    )}
                                    <p className="motel-field-hint">A consulta do CEP é realizada pelo ViaCEP.</p>
                                </div>
                                <Field
                                    id="logradouro"
                                    name="logradouro"
                                    label="Logradouro"
                                    value={address.logradouro}
                                    onChange={(event) => updateAddress('logradouro', event.target.value)}
                                    maxLength={255}
                                    error={errors.logradouro}
                                    className="motel-settings-span"
                                />
                                <Field
                                    id="numero"
                                    name="numero"
                                    label="Número"
                                    defaultValue={settings.numero ?? ''}
                                    maxLength={20}
                                    error={errors.numero}
                                />
                                <Field
                                    id="complemento"
                                    name="complemento"
                                    label="Complemento"
                                    defaultValue={settings.complemento ?? ''}
                                    maxLength={255}
                                    error={errors.complemento}
                                />
                                <Field
                                    id="bairro"
                                    name="bairro"
                                    label="Bairro"
                                    value={address.bairro}
                                    onChange={(event) => updateAddress('bairro', event.target.value)}
                                    maxLength={255}
                                    error={errors.bairro}
                                />
                                <Field
                                    id="cidade"
                                    name="cidade"
                                    label="Cidade"
                                    value={address.cidade}
                                    onChange={(event) => updateAddress('cidade', event.target.value)}
                                    maxLength={255}
                                    error={errors.cidade}
                                />
                                <Field
                                    id="uf"
                                    name="uf"
                                    label="UF"
                                    value={address.uf}
                                    onChange={(event) => updateAddress('uf', event.target.value)}
                                    maxLength={2}
                                    error={errors.uf}
                                />
                            </div>
                        </section>

                        <section className="motel-settings-section">
                            <h2>Documentos</h2>
                            <div className="motel-field motel-settings-span">
                                <label htmlFor="observacao">Observação</label>
                                <textarea
                                    id="observacao"
                                    name="observacao"
                                    defaultValue={settings.observacao ?? ''}
                                    maxLength={1000}
                                    rows={4}
                                />
                                <p className="motel-field-hint">Texto opcional para extratos e documentos.</p>
                                {errors.observacao && <p className="motel-field-error">{errors.observacao}</p>}
                            </div>
                            <div className="motel-form-actions">
                                <button className="motel-primary-button" type="submit" disabled={processing}>
                                    {processing ? 'Salvando...' : 'Salvar'}
                                </button>
                            </div>
                        </section>
                    </>
                )}
            </Form>
        </MotelLayout>
    );
}

function Field({
    id,
    name,
    label,
    defaultValue,
    value,
    onChange,
    error,
    type = 'text',
    required = false,
    maxLength,
    placeholder,
    className,
    pattern,
}: {
    id: string;
    name: string;
    label: string;
    defaultValue?: string;
    value?: string;
    onChange?: ChangeEventHandler<HTMLInputElement>;
    error?: string;
    type?: string;
    required?: boolean;
    maxLength?: number;
    placeholder?: string;
    className?: string;
    pattern?: string;
}) {
    return (
        <div className={className ? `motel-field ${className}` : 'motel-field'}>
            <label htmlFor={id}>{label}</label>
            <input
                id={id}
                name={name}
                type={type}
                {...(value === undefined ? { defaultValue } : { value, onChange })}
                required={required}
                maxLength={maxLength}
                placeholder={placeholder}
                pattern={pattern}
            />
            {error && <p className="motel-field-error">{error}</p>}
        </div>
    );
}
