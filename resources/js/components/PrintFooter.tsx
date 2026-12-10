import { usePage } from '@inertiajs/react';
import { useEffect, useState } from 'react';

import type { SharedProps } from '@/types/shared';

function formatHms(date: Date): string {
    const hours = String(date.getHours()).padStart(2, '0');
    const minutes = String(date.getMinutes()).padStart(2, '0');
    const seconds = String(date.getSeconds()).padStart(2, '0');
    return `${hours}:${minutes}:${seconds}`;
}

export default function PrintFooter({ alwaysVisible = false }: { alwaysVisible?: boolean }) {
    const { name } = usePage<SharedProps>().props;
    const [time, setTime] = useState('00:00:00');

    useEffect(() => {
        setTime(formatHms(new Date()));
        const timer = window.setInterval(() => {
            setTime(formatHms(new Date()));
        }, 1000);
        return () => window.clearInterval(timer);
    }, []);

    const systemName = typeof name === 'string' && name.trim() !== '' ? name : 'Motel';

    return (
        <footer className={alwaysVisible ? 'motel-print-footer is-visible' : 'motel-print-footer'}>
            <span className="motel-print-footer-system">{systemName}</span>
            <span className="motel-print-footer-meta">01/01 {time}</span>
        </footer>
    );
}
