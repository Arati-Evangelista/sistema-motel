import { useEffect, type ReactNode } from 'react';

import { observeAppearance } from '@/lib/appearance';

export default function Appearance({ initialUser, children }: { initialUser: unknown; children: ReactNode }) {
    useEffect(() => observeAppearance(initialUser, window.matchMedia('(prefers-color-scheme: dark)')), [initialUser]);

    return children;
}
