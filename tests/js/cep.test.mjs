import assert from 'node:assert/strict';
import { test } from 'node:test';

import { lookupCep, mergeCepAddress } from '../../resources/js/lib/cep.ts';

test('consulta o CEP e retorna os campos de endereço', async (t) => {
    const signal = new AbortController().signal;
    const fetch = t.mock.method(globalThis, 'fetch', async () =>
        Response.json({ logradouro: 'Praça da Sé', bairro: 'Sé', localidade: 'São Paulo', uf: 'SP' }),
    );

    assert.deepEqual(await lookupCep('01001000', signal), {
        logradouro: 'Praça da Sé',
        bairro: 'Sé',
        cidade: 'São Paulo',
        uf: 'SP',
    });
    assert.equal(fetch.mock.calls[0].arguments[0], 'https://viacep.com.br/ws/01001000/json/');
    assert.equal(fetch.mock.calls[0].arguments[1].signal, signal);
});

test('informa CEP não encontrado sem alterar o endereço', async (t) => {
    t.mock.method(globalThis, 'fetch', async () => Response.json({ erro: true }));
    assert.equal(await lookupCep('99999999', new AbortController().signal), null);
});

test('preserva alterações feitas durante a busca e campos vazios da resposta', () => {
    const previous = { logradouro: '', bairro: 'Antigo', cidade: '', uf: '' };
    const current = { ...previous, logradouro: 'Digitado pelo usuário' };
    const result = { logradouro: 'Rua consultada', bairro: '', cidade: 'São Paulo', uf: 'SP' };

    assert.deepEqual(mergeCepAddress(current, previous, result), {
        logradouro: 'Digitado pelo usuário',
        bairro: 'Antigo',
        cidade: 'São Paulo',
        uf: 'SP',
    });
});

test('rejeita CEP inválido e falhas ou respostas inesperadas do serviço', async (t) => {
    const fetch = t.mock.method(globalThis, 'fetch', async () => new Response(null, { status: 503 }));
    const signal = new AbortController().signal;
    await assert.rejects(lookupCep('123', signal));
    assert.equal(fetch.mock.callCount(), 0);
    await assert.rejects(lookupCep('01001000', signal));
    fetch.mock.mockImplementation(async () => Response.json({ uf: 'SP' }));
    await assert.rejects(lookupCep('01001000', signal));
});
