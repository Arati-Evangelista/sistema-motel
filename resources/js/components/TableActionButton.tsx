type TableAction = 'view' | 'edit' | 'delete' | 'release';

const labels: Record<TableAction, string> = {
    view: 'Visualizar',
    edit: 'Editar',
    delete: 'Excluir',
    release: 'Liberar',
};

export default function TableActionButton({ action, onClick }: { action: TableAction; onClick: () => void }) {
    return (
        <button className={`motel-table-button is-${action}`} type="button" onClick={onClick}>
            <ActionIcon action={action} />
            {labels[action]}
        </button>
    );
}

function ActionIcon({ action }: { action: TableAction }) {
    if (action === 'view') {
        return (
            <svg viewBox="0 0 20 20" fill="none" aria-hidden="true">
                <path d="M2.5 10s2.8-4.5 7.5-4.5S17.5 10 17.5 10s-2.8 4.5-7.5 4.5S2.5 10 2.5 10Z" stroke="currentColor" strokeWidth="1.5" />
                <circle cx="10" cy="10" r="2.25" stroke="currentColor" strokeWidth="1.5" />
            </svg>
        );
    }

    if (action === 'edit') {
        return (
            <svg viewBox="0 0 20 20" fill="none" aria-hidden="true">
                <path d="M11.5 4.5 15.5 8.5 7 17H3v-4l8.5-8.5Z" stroke="currentColor" strokeWidth="1.5" strokeLinejoin="round" />
            </svg>
        );
    }

    if (action === 'delete') {
        return (
            <svg viewBox="0 0 20 20" fill="none" aria-hidden="true">
                <path d="M4.5 6.5h11M8 6.5V4.5h4v2M6.5 6.5l.6 9h5.8l.6-9" stroke="currentColor" strokeWidth="1.5" strokeLinecap="round" strokeLinejoin="round" />
            </svg>
        );
    }

    return (
        <svg viewBox="0 0 20 20" fill="none" aria-hidden="true">
            <path d="m4.5 10.5 3.5 3.5 7.5-8" stroke="currentColor" strokeWidth="1.5" strokeLinecap="round" strokeLinejoin="round" />
        </svg>
    );
}
