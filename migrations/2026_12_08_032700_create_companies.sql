create table companies (
    id bigserial primary key,
    nome varchar(255) not null,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now()
);
