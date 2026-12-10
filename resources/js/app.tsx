import '../css/app.css';
import { createInertiaApp, router } from '@inertiajs/react';

import Appearance from '@/components/Appearance';
import { applyAppearance } from '@/lib/appearance';
import type { SharedProps } from '@/types/shared';

void createInertiaApp<SharedProps>({
    serverHead: true,
    progress: {
        color: '#F53003',
    },
    withApp: (app, { page, ssr }) => {
        if (!ssr) {
            applyAppearance(page.props.user, window.matchMedia('(prefers-color-scheme: dark)').matches);
        }
        return <Appearance initialUser={page.props.user}>{app}</Appearance>;
    },
});

function capitalizeText(value: string) {
    return value.replace(/(^|[\s-])([a-záàâãéêíóôõúç])/g, (_match, separator: string, letter: string) => (
        `${separator}${letter.toLocaleUpperCase('pt-BR')}`
    ));
}

if (typeof document !== 'undefined') {
    document.addEventListener('input', (event) => {
        const target = event.target;
        if (!(target instanceof HTMLInputElement) && !(target instanceof HTMLTextAreaElement)) {
            return;
        }
        if (target instanceof HTMLInputElement) {
            const ignoredTypes = new Set(['email', 'password', 'number', 'date', 'datetime-local', 'time', 'url', 'search']);
            if (ignoredTypes.has(target.type)) {
                return;
            }
        }

        const selectionStart = target.selectionStart;
        const selectionEnd = target.selectionEnd;
        const nextValue = capitalizeText(target.value);
        if (nextValue !== target.value) {
            target.value = nextValue;
            if (selectionStart !== null && selectionEnd !== null) {
                target.setSelectionRange(selectionStart, selectionEnd);
            }
        }
    });
}

if (import.meta.env.DEV && typeof document !== 'undefined') {
    document.addEventListener('laravel:restarted', (event) => {
        event.preventDefault();
        router.reload();
    });
}
