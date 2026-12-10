import type { ReactNode } from 'react';
import { useEffect } from 'react';

interface CatalogDialogProps {
    title: string;
    onClose: () => void;
    children: ReactNode;
}

export default function CatalogDialog({ title, onClose, children }: CatalogDialogProps) {
    useEffect(() => {
        function onKeyDown(event: KeyboardEvent) {
            if (event.key === 'Escape') {
                onClose();
            }
        }

        document.addEventListener('keydown', onKeyDown);
        return () => document.removeEventListener('keydown', onKeyDown);
    }, [onClose]);

    return (
        <div className="motel-dialog-backdrop" onClick={onClose}>
            <div
                className="motel-dialog"
                role="dialog"
                aria-modal="true"
                aria-labelledby="catalog-dialog-title"
                onClick={(event) => event.stopPropagation()}
            >
                <header className="motel-dialog-header">
                    <h2 id="catalog-dialog-title">{title}</h2>
                    <button className="motel-dialog-close" type="button" onClick={onClose}>
                        Fechar
                    </button>
                </header>
                {children}
            </div>
        </div>
    );
}
