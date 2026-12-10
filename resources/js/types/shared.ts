import type { PageProps } from '@inertiajs/core';

export interface ColorPalette {
    sidebarBg: string;
    topbarBg: string;
    pageBg: string;
    surfaceBg: string;
    accent: string;
    text: string;
}

export interface SharedUser {
    id: number;
    name: string;
    email: string;
    accessOptions: string[];
    appearanceTheme: 'light' | 'dark' | 'system';
    reduceMotion: boolean;
    colorPlan?: string;
    colorPalette?: ColorPalette | null;
    dailyAlertMinutes?: number;
}

export interface SharedProps extends PageProps {
    name: string;
    establishmentName?: string;
    status?: string | null;
    user?: SharedUser | null;
}
