export function formatMoney(value: string | null | undefined) {
    if (!value) {
        return '—';
    }

    const amount = Number(value);
    if (Number.isNaN(amount)) {
        return value;
    }

    return amount.toLocaleString('pt-BR', { style: 'currency', currency: 'BRL' });
}

export function formatQuantity(value: string) {
    const amount = Number(value);
    if (Number.isNaN(amount)) {
        return value;
    }

    return amount.toLocaleString('pt-BR', { minimumFractionDigits: 0, maximumFractionDigits: 3 });
}
