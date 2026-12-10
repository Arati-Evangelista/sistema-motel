export function digitsOnly(value: string) {
    return value.replace(/\D/g, '');
}

export function maskPhone(value: string) {
    const digits = digitsOnly(value).slice(0, 11);
    if (digits.length <= 10) {
        return digits
            .replace(/(\d{2})(\d)/, '($1) $2')
            .replace(/(\d{4})(\d)/, '$1-$2');
    }
    return digits
        .replace(/(\d{2})(\d)/, '($1) $2')
        .replace(/(\d{5})(\d)/, '$1-$2');
}

export function maskCpf(value: string) {
    return digitsOnly(value)
        .slice(0, 11)
        .replace(/(\d{3})(\d)/, '$1.$2')
        .replace(/(\d{3})(\d)/, '$1.$2')
        .replace(/(\d{3})(\d{1,2})$/, '$1-$2');
}

export function maskCnpj(value: string) {
    return digitsOnly(value)
        .slice(0, 14)
        .replace(/(\d{2})(\d)/, '$1.$2')
        .replace(/(\d{3})(\d)/, '$1.$2')
        .replace(/(\d{3})(\d)/, '$1/$2')
        .replace(/(\d{4})(\d{1,2})$/, '$1-$2');
}

export function maskCpfCnpj(value: string) {
    const digits = digitsOnly(value).slice(0, 14);
    return digits.length <= 11 ? maskCpf(digits) : maskCnpj(digits);
}

export function maskCep(value: string) {
    return digitsOnly(value)
        .slice(0, 8)
        .replace(/(\d{5})(\d)/, '$1-$2');
}

export function maskPlate(value: string) {
    return value
        .replace(/[^a-zA-Z0-9]/g, '')
        .slice(0, 7)
        .toUpperCase();
}

export const emailPattern = '[A-Za-z0-9._%+-]+@[A-Za-z0-9.-]+\\.[A-Za-z]{2,}';

export function isValidEmail(value: string) {
    return new RegExp(`^${emailPattern}$`).test(value.trim());
}
