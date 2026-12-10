-- Rebuild completo do módulo financeiro: remove definitivamente tabelas financeiras antigas e atuais
DROP TABLE IF EXISTS financial_transactions CASCADE;
DROP TABLE IF EXISTS financial_installments CASCADE;
DROP TABLE IF EXISTS financial_titles CASCADE;
DROP TABLE IF EXISTS accounts_payable CASCADE;
DROP TABLE IF EXISTS legacy_financial_transactions CASCADE;
DROP TABLE IF EXISTS cash_registers CASCADE;
DROP TABLE IF EXISTS financial_categories CASCADE;
DROP TABLE IF EXISTS finance_categories CASCADE;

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
    saldo_inicial NUMERIC(12, 2) NOT NULL DEFAULT 0 CHECK (saldo_inicial >= 0),
    total_entradas_sistema NUMERIC(12, 2) NOT NULL DEFAULT 0,
    total_saidas_sistema NUMERIC(12, 2) NOT NULL DEFAULT 0,
    saldo_esperado_dinheiro NUMERIC(12, 2) NOT NULL DEFAULT 0,
    saldo_informado_dinheiro NUMERIC(12, 2),
    diferenca_caixa NUMERIC(12, 2),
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
CREATE INDEX cash_registers_company_aberto_em_index
    ON cash_registers (company_id, aberto_em DESC);

CREATE TABLE financial_titles (
    id BIGSERIAL PRIMARY KEY,
    company_id BIGINT NOT NULL,
    financial_category_id BIGINT NOT NULL,
    supplier_id BIGINT,
    stock_movement_id BIGINT,
    user_id BIGINT NOT NULL,
    tipo VARCHAR(16) NOT NULL CHECK (tipo IN ('pagar', 'receber')),
    contraparte VARCHAR(255) NOT NULL,
    descricao VARCHAR(255) NOT NULL,
    numero_documento VARCHAR(80),
    valor_total NUMERIC(12, 2) NOT NULL CHECK (valor_total > 0),
    quantidade_parcelas INTEGER NOT NULL DEFAULT 1 CHECK (quantidade_parcelas >= 1 AND quantidade_parcelas <= 120),
    observacoes TEXT,
    created_at TIMESTAMPTZ NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_at TIMESTAMPTZ NOT NULL DEFAULT CURRENT_TIMESTAMP,
    CONSTRAINT financial_titles_company_id_foreign
        FOREIGN KEY (company_id) REFERENCES companies (id) ON DELETE RESTRICT,
    CONSTRAINT financial_titles_category_company_foreign
        FOREIGN KEY (financial_category_id, company_id)
        REFERENCES financial_categories (id, company_id) ON DELETE RESTRICT,
    CONSTRAINT financial_titles_supplier_foreign
        FOREIGN KEY (supplier_id) REFERENCES suppliers (id) ON DELETE SET NULL,
    CONSTRAINT financial_titles_stock_movement_foreign
        FOREIGN KEY (stock_movement_id) REFERENCES stock_movements (id) ON DELETE SET NULL,
    CONSTRAINT financial_titles_user_company_foreign
        FOREIGN KEY (user_id, company_id) REFERENCES users (id, company_id) ON DELETE RESTRICT,
    CONSTRAINT financial_titles_id_company_id_unique UNIQUE (id, company_id)
);

CREATE INDEX financial_titles_company_tipo_created_index
    ON financial_titles (company_id, tipo, created_at DESC);

CREATE TABLE financial_installments (
    id BIGSERIAL PRIMARY KEY,
    company_id BIGINT NOT NULL,
    financial_title_id BIGINT NOT NULL,
    numero_parcela INTEGER NOT NULL CHECK (numero_parcela >= 1),
    total_parcelas INTEGER NOT NULL CHECK (total_parcelas >= 1),
    valor_original NUMERIC(12, 2) NOT NULL CHECK (valor_original > 0),
    valor_pago NUMERIC(12, 2) NOT NULL DEFAULT 0 CHECK (valor_pago >= 0),
    data_vencimento DATE NOT NULL,
    status VARCHAR(16) NOT NULL DEFAULT 'pendente'
        CHECK (status IN ('pendente', 'parcial', 'pago', 'cancelado')),
    quitado_em TIMESTAMPTZ,
    created_at TIMESTAMPTZ NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_at TIMESTAMPTZ NOT NULL DEFAULT CURRENT_TIMESTAMP,
    CONSTRAINT financial_installments_company_id_foreign
        FOREIGN KEY (company_id) REFERENCES companies (id) ON DELETE RESTRICT,
    CONSTRAINT financial_installments_title_company_foreign
        FOREIGN KEY (financial_title_id, company_id)
        REFERENCES financial_titles (id, company_id) ON DELETE CASCADE,
    CONSTRAINT financial_installments_id_company_id_unique UNIQUE (id, company_id),
    CONSTRAINT financial_installments_title_number_unique UNIQUE (financial_title_id, numero_parcela),
    CONSTRAINT financial_installments_paid_le_original_check CHECK (valor_pago <= valor_original)
);

CREATE INDEX financial_installments_company_status_vencimento_index
    ON financial_installments (company_id, status, data_vencimento);
CREATE INDEX financial_installments_company_title_index
    ON financial_installments (company_id, financial_title_id, numero_parcela);

CREATE TABLE financial_transactions (
    id BIGSERIAL PRIMARY KEY,
    company_id BIGINT NOT NULL,
    cash_register_id BIGINT,
    financial_category_id BIGINT,
    financial_installment_id BIGINT,
    stay_id BIGINT,
    user_id BIGINT NOT NULL,
    tipo VARCHAR(16) NOT NULL CHECK (tipo IN ('entrada', 'saida')),
    origem VARCHAR(24) NOT NULL CHECK (
        origem IN ('estadia', 'conta_pagar', 'conta_receber', 'sangria', 'suprimento', 'receita_avulsa', 'despesa_avulsa')
    ),
    descricao VARCHAR(255) NOT NULL,
    forma_pagamento VARCHAR(20) NOT NULL CHECK (
        forma_pagamento IN ('pix', 'credito', 'debito', 'dinheiro', 'transferencia')
    ),
    valor NUMERIC(12, 2) NOT NULL CHECK (valor > 0),
    data_competencia DATE NOT NULL,
    pago_em TIMESTAMPTZ,
    observacoes TEXT,
    created_at TIMESTAMPTZ NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_at TIMESTAMPTZ NOT NULL DEFAULT CURRENT_TIMESTAMP,
    CONSTRAINT financial_transactions_company_id_foreign
        FOREIGN KEY (company_id) REFERENCES companies (id) ON DELETE RESTRICT,
    CONSTRAINT financial_transactions_cash_register_company_foreign
        FOREIGN KEY (cash_register_id, company_id) REFERENCES cash_registers (id, company_id) ON DELETE RESTRICT,
    CONSTRAINT financial_transactions_category_company_foreign
        FOREIGN KEY (financial_category_id, company_id)
        REFERENCES financial_categories (id, company_id) ON DELETE RESTRICT,
    CONSTRAINT financial_transactions_installment_company_foreign
        FOREIGN KEY (financial_installment_id, company_id)
        REFERENCES financial_installments (id, company_id) ON DELETE SET NULL,
    CONSTRAINT financial_transactions_stay_foreign
        FOREIGN KEY (stay_id) REFERENCES apartment_stays (id) ON DELETE SET NULL,
    CONSTRAINT financial_transactions_user_company_foreign
        FOREIGN KEY (user_id, company_id) REFERENCES users (id, company_id) ON DELETE RESTRICT
);

CREATE INDEX financial_transactions_company_competencia_index
    ON financial_transactions (company_id, data_competencia DESC, id DESC);
CREATE INDEX financial_transactions_company_payment_index
    ON financial_transactions (company_id, forma_pagamento, data_competencia);
CREATE INDEX financial_transactions_company_register_index
    ON financial_transactions (company_id, cash_register_id);
CREATE INDEX financial_transactions_company_installment_index
    ON financial_transactions (company_id, financial_installment_id);

INSERT INTO financial_categories (company_id, nome, tipo)
SELECT companies.id, defaults.nome, defaults.tipo
FROM companies
CROSS JOIN (
    VALUES
        ('Hospedagem', 'receita'),
        ('Consumo e Serviços', 'receita'),
        ('Suprimentos', 'receita'),
        ('Outras receitas', 'receita'),
        ('Compra de estoque', 'despesa'),
        ('Sangrias', 'despesa'),
        ('Energia e Água', 'despesa'),
        ('Fornecedores', 'despesa'),
        ('Manutenção', 'despesa'),
        ('Outras despesas', 'despesa')
) AS defaults(nome, tipo)
ON CONFLICT (company_id, nome, tipo) DO NOTHING;
