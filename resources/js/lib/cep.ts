export interface CepAddress {
    logradouro: string;
    bairro: string;
    cidade: string;
    uf: string;
}

export async function lookupCep(cep: string, signal: AbortSignal): Promise<CepAddress | null> {
    if (!/^\d{8}$/.test(cep)) {
        throw new Error('CEP inválido.');
    }

    const response = await fetch(`https://viacep.com.br/ws/${cep}/json/`, {
        signal,
        credentials: 'omit',
        referrerPolicy: 'no-referrer',
    });
    if (!response.ok) {
        throw new Error('Não foi possível consultar o CEP.');
    }

    const data: unknown = await response.json();
    if (typeof data !== 'object' || data === null) {
        throw new Error('Resposta inválida na consulta do CEP.');
    }
    if ('erro' in data && data.erro === true) {
        return null;
    }
    if (
        !('logradouro' in data) ||
        typeof data.logradouro !== 'string' ||
        !('bairro' in data) ||
        typeof data.bairro !== 'string' ||
        !('localidade' in data) ||
        typeof data.localidade !== 'string' ||
        !('uf' in data) ||
        typeof data.uf !== 'string'
    ) {
        throw new Error('Resposta inválida na consulta do CEP.');
    }

    return {
        logradouro: data.logradouro,
        bairro: data.bairro,
        cidade: data.localidade,
        uf: data.uf,
    };
}

export function mergeCepAddress(current: CepAddress, previous: CepAddress, result: CepAddress): CepAddress {
    return {
        logradouro:
            current.logradouro === previous.logradouro && result.logradouro ? result.logradouro : current.logradouro,
        bairro: current.bairro === previous.bairro && result.bairro ? result.bairro : current.bairro,
        cidade: current.cidade === previous.cidade && result.cidade ? result.cidade : current.cidade,
        uf: current.uf === previous.uf && result.uf ? result.uf : current.uf,
    };
}
