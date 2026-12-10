CREATE TABLE IF NOT EXISTS companies (
    id BIGSERIAL PRIMARY KEY,
    nome VARCHAR(255) NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_at TIMESTAMPTZ NOT NULL DEFAULT CURRENT_TIMESTAMP
);

ALTER TABLE users ADD COLUMN IF NOT EXISTS company_id BIGINT;

DO $$
BEGIN
    IF NOT EXISTS (
        SELECT 1 FROM pg_constraint
        WHERE conname = 'users_company_id_foreign' AND conrelid = 'users'::regclass
    ) THEN
        ALTER TABLE users
            ADD CONSTRAINT users_company_id_foreign
            FOREIGN KEY (company_id) REFERENCES companies (id) ON DELETE RESTRICT;
    END IF;
END $$;

CREATE INDEX IF NOT EXISTS users_company_id_index ON users (company_id);
CREATE UNIQUE INDEX IF NOT EXISTS users_id_company_id_unique ON users (id, company_id);

DO $$
BEGIN
    IF to_regclass('public.financial_transactions') IS NOT NULL
        AND to_regclass('public.legacy_financial_transactions') IS NULL THEN
        ALTER TABLE financial_transactions RENAME TO legacy_financial_transactions;
    END IF;
END $$;

CREATE TABLE financial_categories (
    id BIGSERIAL PRIMARY KEY,
    company_id BIGINT NOT NULL,
    nome VARCHAR(255) NOT NULL,
    tipo VARCHAR(16) NOT NULL CHECK (tipo IN ('receita', 'despesa')),
    ativo BOOLEAN NOT NULL DEFAULT TRUE,
    created_at TIMESTAMPTZ NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_at TIMESTAMPTZ NOT NULL DEFAULT CURRENT_TIMESTAMP,
    CONSTRAINT financial_categories_company_id_foreign
        FOREIGN KEY (company_id) REFERENCES companies (id) ON DELETE RESTRICT,
    CONSTRAINT financial_categories_company_nome_tipo_unique UNIQUE (company_id, nome, tipo),
    CONSTRAINT financial_categories_id_company_id_unique UNIQUE (id, company_id)
);

CREATE INDEX financial_categories_company_ativo_tipo_index
    ON financial_categories (company_id, ativo, tipo);

CREATE TABLE cash_registers (
    id BIGSERIAL PRIMARY KEY,
    company_id BIGINT NOT NULL,
    opened_by BIGINT NOT NULL,
    closed_by BIGINT,
    status VARCHAR(16) NOT NULL DEFAULT 'aberto' CHECK (status IN ('aberto', 'fechado')),
    aberto_em TIMESTAMPTZ NOT NULL DEFAULT CURRENT_TIMESTAMP,
    fechado_em TIMESTAMPTZ,
    saldo_inicial NUMERIC(10, 2) NOT NULL DEFAULT 0 CHECK (saldo_inicial >= 0),
    total_entradas_sistema NUMERIC(10, 2) NOT NULL DEFAULT 0,
    total_saidas_sistema NUMERIC(10, 2) NOT NULL DEFAULT 0,
    saldo_esperado_dinheiro NUMERIC(10, 2) NOT NULL DEFAULT 0,
    saldo_informado_dinheiro NUMERIC(10, 2),
    diferenca_caixa NUMERIC(10, 2),
    observacoes_fechamento TEXT,
    created_at TIMESTAMPTZ NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_at TIMESTAMPTZ NOT NULL DEFAULT CURRENT_TIMESTAMP,
    CONSTRAINT cash_registers_company_id_foreign
        FOREIGN KEY (company_id) REFERENCES companies (id) ON DELETE RESTRICT,
    CONSTRAINT cash_registers_opened_by_company_foreign
        FOREIGN KEY (opened_by, company_id) REFERENCES users (id, company_id) ON DELETE RESTRICT,
    CONSTRAINT cash_registers_closed_by_company_foreign
        FOREIGN KEY (closed_by, company_id) REFERENCES users (id, company_id) ON DELETE RESTRICT,
    CONSTRAINT cash_registers_id_company_id_unique UNIQUE (id, company_id),
    CONSTRAINT cash_registers_close_values_check CHECK (
        (status = 'aberto' AND fechado_em IS NULL AND closed_by IS NULL)
        OR (status = 'fechado' AND fechado_em IS NOT NULL AND closed_by IS NOT NULL
            AND saldo_informado_dinheiro IS NOT NULL AND diferenca_caixa IS NOT NULL)
    )
);

CREATE UNIQUE INDEX cash_registers_one_open_per_company_unique
    ON cash_registers (company_id) WHERE status = 'aberto';
CREATE INDEX cash_registers_company_aberto_em_index ON cash_registers (company_id, aberto_em DESC);

CREATE TABLE financial_transactions (
    id BIGSERIAL PRIMARY KEY,
    company_id BIGINT NOT NULL,
    cash_register_id BIGINT,
    financial_category_id BIGINT,
    stay_id BIGINT,
    user_id BIGINT NOT NULL,
    tipo VARCHAR(16) NOT NULL CHECK (tipo IN ('entrada', 'saida')),
    origem VARCHAR(16) NOT NULL CHECK (origem IN ('estadia', 'sangria', 'suprimento', 'despesa')),
    descricao VARCHAR(255) NOT NULL,
    forma_pagamento VARCHAR(20) NOT NULL CHECK (
        forma_pagamento IN ('pix', 'credito', 'debito', 'dinheiro', 'transferencia')
    ),
    valor NUMERIC(10, 2) NOT NULL CHECK (valor > 0),
    data_competencia DATE NOT NULL,
    pago_em TIMESTAMPTZ,
    created_at TIMESTAMPTZ NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_at TIMESTAMPTZ NOT NULL DEFAULT CURRENT_TIMESTAMP,
    CONSTRAINT financial_transactions_company_id_foreign
        FOREIGN KEY (company_id) REFERENCES companies (id) ON DELETE RESTRICT,
    CONSTRAINT financial_transactions_cash_register_company_foreign
        FOREIGN KEY (cash_register_id, company_id) REFERENCES cash_registers (id, company_id) ON DELETE RESTRICT,
    CONSTRAINT financial_transactions_category_company_foreign
        FOREIGN KEY (financial_category_id, company_id)
        REFERENCES financial_categories (id, company_id) ON DELETE RESTRICT,
    CONSTRAINT financial_transactions_stay_foreign
        FOREIGN KEY (stay_id) REFERENCES apartment_stays (id) ON DELETE RESTRICT,
    CONSTRAINT financial_transactions_user_company_foreign
        FOREIGN KEY (user_id, company_id) REFERENCES users (id, company_id) ON DELETE RESTRICT
);

CREATE INDEX financial_transactions_company_competencia_index
    ON financial_transactions (company_id, data_competencia DESC, id DESC);
CREATE INDEX financial_transactions_company_payment_index
    ON financial_transactions (company_id, forma_pagamento, data_competencia);
CREATE INDEX financial_transactions_company_register_index
    ON financial_transactions (company_id, cash_register_id);

CREATE TABLE accounts_payable (
    id BIGSERIAL PRIMARY KEY,
    company_id BIGINT NOT NULL,
    financial_category_id BIGINT NOT NULL,
    fornecedor VARCHAR(255) NOT NULL,
    descricao VARCHAR(255) NOT NULL,
    valor NUMERIC(10, 2) NOT NULL CHECK (valor > 0),
    data_vencimento DATE NOT NULL,
    status VARCHAR(16) NOT NULL DEFAULT 'pendente'
        CHECK (status IN ('pendente', 'pago', 'cancelado')),
    forma_pagamento VARCHAR(20) CHECK (
        forma_pagamento IS NULL OR forma_pagamento IN ('pix', 'credito', 'debito', 'dinheiro', 'transferencia')
    ),
    pago_em TIMESTAMPTZ,
    created_at TIMESTAMPTZ NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_at TIMESTAMPTZ NOT NULL DEFAULT CURRENT_TIMESTAMP,
    CONSTRAINT accounts_payable_company_id_foreign
        FOREIGN KEY (company_id) REFERENCES companies (id) ON DELETE RESTRICT,
    CONSTRAINT accounts_payable_category_company_foreign
        FOREIGN KEY (financial_category_id, company_id)
        REFERENCES financial_categories (id, company_id) ON DELETE RESTRICT
);

CREATE INDEX accounts_payable_company_status_vencimento_index
    ON accounts_payable (company_id, status, data_vencimento);

INSERT INTO financial_categories (company_id, nome, tipo, ativo)
SELECT companies.id, finance_categories.nome, finance_categories.tipo, finance_categories.ativo
FROM companies
CROSS JOIN finance_categories
ON CONFLICT (company_id, nome, tipo) DO NOTHING;

INSERT INTO financial_categories (company_id, nome, tipo)
SELECT companies.id, defaults.nome, defaults.tipo
FROM companies
CROSS JOIN (
    VALUES ('Hospedagem', 'receita'), ('Sangrias e suprimentos', 'despesa'),
        ('Outras despesas', 'despesa'), ('Compra de estoque', 'despesa')
) AS defaults(nome, tipo)
ON CONFLICT (company_id, nome, tipo) DO NOTHING;
