import { Form, usePage } from '@inertiajs/react';

import TerrainBackground from '@/components/TerrainBackground';
import { emailPattern } from '@/lib/masks';
import type { SharedProps } from '@/types/shared';

export default function Login() {
    const { status, establishmentName } = usePage<SharedProps>().props;

    return (
        <main className="motel-entry has-terrain-bg">
            <TerrainBackground />
            <section className="motel-entry-card" aria-label="Acesso ao sistema">
                <div className="motel-entry-brand">
                    <span className="motel-brand-mark" aria-hidden="true">
                        M
                    </span>
                    <span className="motel-brand-copy">
                        <strong>{establishmentName ?? 'motel'}</strong>
                        <small>GESTÃO DE HOSPEDAGEM</small>
                    </span>
                </div>

                {typeof status === 'string' && status !== '' && (
                    <p className="motel-entry-status" role="status">
                        {status}
                    </p>
                )}

                <Form action="/login" method="post" className="motel-entry-form">
                    {({ errors, processing }) => (
                        <>
                            <div className="motel-field">
                                <label htmlFor="email">E-mail</label>
                                <input
                                    id="email"
                                    name="email"
                                    type="email"
                                    autoComplete="username"
                                    required
                                    maxLength={255}
                                    pattern={emailPattern}
                                    autoFocus
                                />
                                {errors.email && <p className="motel-field-error">{errors.email}</p>}
                            </div>

                            <div className="motel-field">
                                <label htmlFor="password">Senha</label>
                                <input
                                    id="password"
                                    name="password"
                                    type="password"
                                    autoComplete="current-password"
                                    required
                                />
                                {errors.password && <p className="motel-field-error">{errors.password}</p>}
                            </div>

                            <label className="motel-remember" htmlFor="remember">
                                <input id="remember" name="remember" type="checkbox" value="1" />
                                Manter conectado neste dispositivo
                            </label>

                            <button className="motel-entry-submit" type="submit" disabled={processing}>
                                {processing ? 'Entrando...' : 'Entrar'}
                            </button>
                        </>
                    )}
                </Form>
            </section>
        </main>
    );
}
