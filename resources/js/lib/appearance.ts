import { router } from '@inertiajs/react';

import type { ColorPalette, SharedUser } from '@/types/shared';

export type AppearancePreferences = Pick<SharedUser, 'appearanceTheme' | 'reduceMotion' | 'colorPlan' | 'colorPalette'>;

export interface ColorPlanPreset {
    key: 'floresta' | 'oceano' | 'terracota' | 'grafite' | 'vinho';
    name: string;
    description: string;
    palette: ColorPalette;
}

export const COLOR_PLANS: ColorPlanPreset[] = [
    {
        key: 'floresta',
        name: 'Floresta (Padrão)',
        description: 'Visual clássico do sistema em verde escuro com superfícies claras.',
        palette: {
            sidebarBg: '#ffffff',
            topbarBg: '#ffffff',
            pageBg: '#f7f8f5',
            surfaceBg: '#ffffff',
            accent: '#1b362d',
            text: '#192b27',
        },
    },
    {
        key: 'oceano',
        name: 'Oceano Executivo',
        description: 'Menu lateral azul petróleo profundo com fundo frio e botões oceano.',
        palette: {
            sidebarBg: '#0f2537',
            topbarBg: '#ffffff',
            pageBg: '#f2f6fa',
            surfaceBg: '#ffffff',
            accent: '#145374',
            text: '#12263a',
        },
    },
    {
        key: 'terracota',
        name: 'Terracota & Areia',
        description: 'Tons quentes acolhedores com destaque terracota e papel areia.',
        palette: {
            sidebarBg: '#fcf8f3',
            topbarBg: '#ffffff',
            pageBg: '#f7f1e8',
            surfaceBg: '#ffffff',
            accent: '#8c3b2b',
            text: '#2c1d18',
        },
    },
    {
        key: 'grafite',
        name: 'Grafite Moderno',
        description: 'Menu escuro grafite com contraste alto e estética minimalista.',
        palette: {
            sidebarBg: '#181c20',
            topbarBg: '#ffffff',
            pageBg: '#f3f4f6',
            surfaceBg: '#ffffff',
            accent: '#2f3e46',
            text: '#111827',
        },
    },
    {
        key: 'vinho',
        name: 'Vinho Clássico',
        description: 'Identidade sofisticada em bordô para recepção e gestão.',
        palette: {
            sidebarBg: '#2b141c',
            topbarBg: '#ffffff',
            pageBg: '#faf6f7',
            surfaceBg: '#ffffff',
            accent: '#6b1d3a',
            text: '#24141a',
        },
    },
];

export const DEFAULT_COLOR_PALETTE: ColorPalette = COLOR_PLANS[0].palette;

export function isDarkColor(hex: string): boolean {
    if (!/^#[0-9a-fA-F]{6}$/.test(hex)) {
        return false;
    }
    const r = Number.parseInt(hex.slice(1, 3), 16);
    const g = Number.parseInt(hex.slice(3, 5), 16);
    const b = Number.parseInt(hex.slice(5, 7), 16);
    const luminance = (0.299 * r + 0.587 * g + 0.114 * b) / 255;
    return luminance < 0.5;
}

export function resolveColorPalette(user: AppearancePreferences | null | undefined): ColorPalette {
    if (user?.colorPalette && isValidPalette(user.colorPalette)) {
        return user.colorPalette;
    }
    const preset = COLOR_PLANS.find((plan) => plan.key === user?.colorPlan);
    return preset ? preset.palette : DEFAULT_COLOR_PALETTE;
}

function isValidPalette(value: unknown): value is ColorPalette {
    if (typeof value !== 'object' || value === null) {
        return false;
    }
    const record = value as Record<string, unknown>;
    const keys: (keyof ColorPalette)[] = ['sidebarBg', 'topbarBg', 'pageBg', 'surfaceBg', 'accent', 'text'];
    return keys.every((key) => typeof record[key] === 'string' && /^#[0-9a-fA-F]{6}$/.test(record[key] as string));
}

export function applyColorPalette(palette: ColorPalette | null, theme: 'light' | 'dark'): void {
    const root = document.documentElement;
    if (!root.style) {
        return;
    }

    const vars = [
        '--motel-sidebar-bg',
        '--motel-topbar-bg',
        '--motel-paper',
        '--motel-surface-bg',
        '--motel-green',
        '--motel-green-soft',
        '--motel-ink',
    ];

    if (!palette) {
        vars.forEach((name) => root.style.removeProperty(name));
        delete root.dataset.sidebarDark;
        delete root.dataset.topbarDark;
        delete root.dataset.surfaceDark;
        return;
    }

    if (theme === 'dark') {
        vars.forEach((name) => root.style.removeProperty(name));
        root.style.setProperty('--motel-green', palette.accent);
        root.style.setProperty('--motel-green-soft', `color-mix(in srgb, ${palette.accent} 24%, transparent)`);
        delete root.dataset.sidebarDark;
        delete root.dataset.topbarDark;
        delete root.dataset.surfaceDark;
        return;
    }

    root.style.setProperty('--motel-sidebar-bg', palette.sidebarBg);
    root.style.setProperty('--motel-topbar-bg', palette.topbarBg);
    root.style.setProperty('--motel-paper', palette.pageBg);
    root.style.setProperty('--motel-surface-bg', palette.surfaceBg);
    root.style.setProperty('--motel-green', palette.accent);
    root.style.setProperty('--motel-green-soft', `color-mix(in srgb, ${palette.accent} 14%, transparent)`);
    root.style.setProperty('--motel-ink', palette.text);

    root.dataset.sidebarDark = isDarkColor(palette.sidebarBg) ? 'true' : 'false';
    root.dataset.topbarDark = isDarkColor(palette.topbarBg) ? 'true' : 'false';
    root.dataset.surfaceDark = isDarkColor(palette.surfaceBg) ? 'true' : 'false';
}

export function resolvedTheme(theme: AppearancePreferences['appearanceTheme'], prefersDark: boolean): 'light' | 'dark' {
    return theme === 'system' ? (prefersDark ? 'dark' : 'light') : theme;
}

export function applyAppearance(user: AppearancePreferences | null | undefined, prefersDark: boolean): void {
    const root = document.documentElement;
    const theme = resolvedTheme(user?.appearanceTheme ?? 'light', prefersDark);
    root.dataset.theme = theme;
    root.dataset.reduceMotion = user?.reduceMotion ? 'true' : 'false';

    const hasCustom = Boolean(user?.colorPalette || (user?.colorPlan && user.colorPlan !== 'floresta'));
    applyColorPalette(hasCustom ? resolveColorPalette(user) : null, theme);
}

function preferences(value: unknown): AppearancePreferences | null {
    if (
        typeof value === 'object' &&
        value !== null &&
        'appearanceTheme' in value &&
        (value.appearanceTheme === 'light' || value.appearanceTheme === 'dark' || value.appearanceTheme === 'system') &&
        'reduceMotion' in value &&
        typeof value.reduceMotion === 'boolean'
    ) {
        const record = value as Record<string, unknown>;
        return {
            appearanceTheme: value.appearanceTheme,
            reduceMotion: value.reduceMotion,
            colorPlan: typeof record.colorPlan === 'string' ? record.colorPlan : 'floresta',
            colorPalette: isValidPalette(record.colorPalette) ? record.colorPalette : null,
        };
    }

    return null;
}

export function observeAppearance(initialUser: unknown, media: MediaQueryList): () => void {
    let current = preferences(initialUser);
    const apply = () => applyAppearance(current, media.matches);
    const update = (user: unknown) => {
        current = preferences(user);
        apply();
    };
    const removeNavigate = router.on('navigate', (event) => update(event.detail.page.props.user));
    const removeSuccess = router.on('success', (event) => update(event.detail.page.props.user));

    apply();
    media.addEventListener('change', apply);
    return () => {
        removeNavigate();
        removeSuccess();
        media.removeEventListener('change', apply);
    };
}
