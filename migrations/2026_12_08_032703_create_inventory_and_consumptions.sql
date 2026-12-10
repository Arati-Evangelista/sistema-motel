create table products (
    id bigserial primary key,
    company_id bigint not null,
    nome varchar(255) not null,
    estoque_atual numeric(14, 3) not null default 0,
    preco numeric(10, 2) not null default 0,
    ativo boolean not null default true,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now(),
    constraint products_company_id_foreign
        foreign key (company_id) references companies (id) on delete restrict,
    constraint products_company_id_nome_unique unique (company_id, nome),
    constraint products_id_company_id_unique unique (id, company_id),
    constraint products_estoque_atual_check check (estoque_atual >= 0),
    constraint products_preco_check check (preco >= 0)
);

create index products_company_id_index on products (company_id);

create table stay_consumptions (
    id bigserial primary key,
    company_id bigint not null,
    stay_id bigint not null,
    product_id bigint not null,
    quantidade numeric(14, 3) not null,
    valor_unitario numeric(10, 2) not null,
    valor_total numeric(10, 2) not null,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now(),
    constraint stay_consumptions_company_id_foreign
        foreign key (company_id) references companies (id) on delete restrict,
    constraint stay_consumptions_stay_company_foreign
        foreign key (stay_id, company_id) references stays (id, company_id) on delete restrict,
    constraint stay_consumptions_product_company_foreign
        foreign key (product_id, company_id) references products (id, company_id) on delete restrict,
    constraint stay_consumptions_quantidade_check check (quantidade > 0),
    constraint stay_consumptions_valores_check
        check (valor_unitario >= 0 and valor_total >= 0)
);

create index stay_consumptions_company_id_stay_id_index
    on stay_consumptions (company_id, stay_id);

create table inventory_movements (
    id bigserial primary key,
    company_id bigint not null,
    product_id bigint not null,
    stay_consumption_id bigint,
    quantidade numeric(14, 3) not null,
    created_at timestamptz not null default now(),
    constraint inventory_movements_company_id_foreign
        foreign key (company_id) references companies (id) on delete restrict,
    constraint inventory_movements_product_company_foreign
        foreign key (product_id, company_id) references products (id, company_id) on delete restrict,
    constraint inventory_movements_consumption_foreign
        foreign key (stay_consumption_id) references stay_consumptions (id) on delete restrict,
    constraint inventory_movements_quantidade_check check (quantidade <> 0)
);

create index inventory_movements_company_id_product_id_index
    on inventory_movements (company_id, product_id);

create function lancar_consumo(
    p_company_id bigint,
    p_stay_id bigint,
    p_product_id bigint,
    p_quantidade numeric(14, 3)
) returns table (consumo_id bigint, estoque_atual numeric(14, 3))
language plpgsql
as $$
declare
    v_estoque numeric(14, 3);
    v_preco numeric(10, 2);
    v_ativo boolean;
    v_consumo_id bigint;
begin
    if p_company_id is null then
        raise exception 'empresa obrigatoria';
    end if;
    if p_quantidade is null or p_quantidade <= 0 then
        raise exception 'quantidade invalida';
    end if;

    perform 1
    from stays
    where id = p_stay_id and company_id = p_company_id
    for update;

    if not found then
        raise exception 'hospedagem nao encontrada para a empresa';
    end if;

    select products.estoque_atual, products.preco, products.ativo
    into v_estoque, v_preco, v_ativo
    from products
    where products.id = p_product_id and products.company_id = p_company_id
    for update;

    if not found then
        raise exception 'produto nao encontrado para a empresa';
    end if;
    if not v_ativo then
        raise exception 'produto inativo';
    end if;
    if v_estoque < p_quantidade then
        raise exception 'estoque insuficiente';
    end if;

    update products
    set estoque_atual = products.estoque_atual - p_quantidade,
        updated_at = now()
    where products.id = p_product_id and products.company_id = p_company_id
    returning products.estoque_atual into v_estoque;

    insert into stay_consumptions (
        company_id, stay_id, product_id, quantidade, valor_unitario, valor_total, created_at, updated_at
    ) values (
        p_company_id,
        p_stay_id,
        p_product_id,
        p_quantidade,
        v_preco,
        round(v_preco * p_quantidade, 2),
        now(),
        now()
    ) returning id into v_consumo_id;

    insert into inventory_movements (
        company_id, product_id, stay_consumption_id, quantidade, created_at
    ) values (
        p_company_id, p_product_id, v_consumo_id, -p_quantidade, now()
    );

    return query select v_consumo_id, v_estoque;
end;
$$;
