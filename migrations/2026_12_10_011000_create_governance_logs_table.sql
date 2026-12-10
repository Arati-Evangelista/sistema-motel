CREATE TABLE IF NOT EXISTS governance_logs (
    id BIGSERIAL PRIMARY KEY,
    apartment_id BIGINT NOT NULL REFERENCES apartments (id) ON DELETE CASCADE,
    tipo VARCHAR(16) NOT NULL CHECK (tipo IN ('limpeza', 'manutencao')),
    iniciado_em TIMESTAMPTZ NOT NULL DEFAULT CURRENT_TIMESTAMP,
    liberado_em TIMESTAMPTZ,
    duracao_minutos INTEGER CHECK (duracao_minutos IS NULL OR duracao_minutos >= 0),
    iniciado_por BIGINT REFERENCES users (id) ON DELETE SET NULL,
    liberado_por BIGINT REFERENCES users (id) ON DELETE SET NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_at TIMESTAMPTZ NOT NULL DEFAULT CURRENT_TIMESTAMP
);

CREATE INDEX IF NOT EXISTS governance_logs_apartment_open_index
    ON governance_logs (apartment_id, liberado_em);
CREATE INDEX IF NOT EXISTS governance_logs_iniciado_em_index
    ON governance_logs (iniciado_em DESC);

INSERT INTO governance_logs (apartment_id, tipo, iniciado_em)
SELECT id, status, updated_at
FROM apartments
WHERE status IN ('limpeza', 'manutencao')
  AND NOT EXISTS (
      SELECT 1 FROM governance_logs gl
      WHERE gl.apartment_id = apartments.id AND gl.liberado_em IS NULL
  );
