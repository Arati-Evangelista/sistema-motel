import assert from 'node:assert/strict';
import { test } from 'node:test';

import { observeAppearance, resolvedTheme } from '../../resources/js/lib/appearance.ts';

test('tema acompanha o sistema somente quando essa opção é escolhida', () => {
    assert.equal(resolvedTheme('system', true), 'dark');
    assert.equal(resolvedTheme('system', false), 'light');
    assert.equal(resolvedTheme('light', true), 'light');
    assert.equal(resolvedTheme('dark', false), 'dark');
});

test('salvar na mesma página aplica as preferências retornadas pelo servidor', (t) => {
    const document = new EventTarget();
    document.documentElement = { dataset: {} };
    const previousDocument = globalThis.document;
    const previousWindow = globalThis.window;
    globalThis.document = document;
    globalThis.window = {};
    t.after(() => {
        if (previousDocument === undefined) delete globalThis.document;
        else globalThis.document = previousDocument;
        if (previousWindow === undefined) delete globalThis.window;
        else globalThis.window = previousWindow;
    });

    const media = new EventTarget();
    media.matches = false;
    const stop = observeAppearance({ appearanceTheme: 'light', reduceMotion: false }, media);
    assert.equal(document.documentElement.dataset.theme, 'light');

    document.dispatchEvent(
        new CustomEvent('inertia:success', {
            detail: { page: { props: { user: { appearanceTheme: 'dark', reduceMotion: true } } } },
        }),
    );
    assert.equal(document.documentElement.dataset.theme, 'dark');
    assert.equal(document.documentElement.dataset.reduceMotion, 'true');

    document.dispatchEvent(
        new CustomEvent('inertia:success', {
            detail: { page: { props: { user: { appearanceTheme: 'system', reduceMotion: false } } } },
        }),
    );
    assert.equal(document.documentElement.dataset.theme, 'light');
    media.matches = true;
    media.dispatchEvent(new Event('change'));
    assert.equal(document.documentElement.dataset.theme, 'dark');
    assert.equal(document.documentElement.dataset.reduceMotion, 'false');

    document.dispatchEvent(
        new CustomEvent('inertia:error', {
            detail: { errors: { appearanceTheme: 'Inválido' } },
        }),
    );
    assert.equal(document.documentElement.dataset.theme, 'dark');

    document.dispatchEvent(
        new CustomEvent('inertia:navigate', {
            detail: { page: { props: { user: null } } },
        }),
    );
    assert.equal(document.documentElement.dataset.theme, 'light');

    stop();
    media.dispatchEvent(new Event('change'));
    document.dispatchEvent(
        new CustomEvent('inertia:success', {
            detail: { page: { props: { user: { appearanceTheme: 'dark', reduceMotion: true } } } },
        }),
    );
    assert.equal(document.documentElement.dataset.theme, 'light');
    assert.equal(document.documentElement.dataset.reduceMotion, 'false');
});
