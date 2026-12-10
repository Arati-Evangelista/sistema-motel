interface Props {
    error: {
        status: number;
        message: string;
    };
}

export default function Error({ error }: Props) {
    return (
        <>
            <div className="flex min-h-screen items-center justify-center bg-[var(--motel-paper)] px-6 text-[var(--motel-ink)]">
                <main className="flex items-center gap-4 text-[var(--motel-muted)]">
                    <span className="border-r border-[var(--motel-line)] pr-4 text-lg font-medium text-[var(--motel-ink)]">
                        {error.status}
                    </span>
                    <p className="text-sm">{error.message}</p>
                </main>
            </div>
        </>
    );
}
