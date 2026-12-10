alter table room_categories
    add column modalidade varchar(20) not null default 'periodo',
    add column horas_iniciais integer not null default 2,
    add column tolerancia_minutos integer not null default 10,
    add column valor_periodo numeric(10, 2) not null default 0,
    add column valor_hora_adicional numeric(10, 2) not null default 0,
    add column pernoite_inicio time,
    add column pernoite_fim time,
    add column valor_pernoite numeric(10, 2);

update room_categories
set valor_hora_adicional = valor_hora
where valor_hora_adicional = 0 and valor_hora <> 0;

alter table room_categories
    add constraint room_categories_modalidade_check
    check (modalidade in ('periodo', 'pernoite'));

alter table room_categories
    add constraint room_categories_tarifa_check
    check (
        horas_iniciais > 0
        and tolerancia_minutos >= 0
        and valor_periodo >= 0
        and valor_hora_adicional >= 0
        and (valor_pernoite is null or valor_pernoite >= 0)
        and (
            modalidade = 'periodo'
            or (
                pernoite_inicio is not null
                and pernoite_fim is not null
                and valor_pernoite is not null
            )
        )
    );

do $$
declare
    constraint_name text;
begin
    select con.conname into constraint_name
    from pg_constraint con
    join pg_class rel on rel.oid = con.conrelid
    join pg_namespace nsp on nsp.oid = rel.relnamespace
    where nsp.nspname = 'public'
      and rel.relname = 'rooms'
      and con.contype = 'c'
      and pg_get_constraintdef(con.oid) ilike '%status%';

    if constraint_name is not null then
        execute format('alter table rooms drop constraint %I', constraint_name);
    end if;
end $$;

update rooms set status = 'ocupada' where status = 'ocupado';

alter table rooms
    add constraint rooms_status_check
    check (status in ('disponivel', 'ocupada', 'limpeza', 'manutencao'));

alter table stays
    add column modalidade varchar(20) not null default 'periodo',
    add column horas_iniciais integer,
    add column tolerancia_minutos integer,
    add column valor_periodo numeric(10, 2),
    add column valor_hora_adicional numeric(10, 2),
    add column pernoite_inicio time,
    add column pernoite_fim time,
    add column valor_pernoite numeric(10, 2);

alter table stays
    add constraint stays_modalidade_check
    check (modalidade in ('periodo', 'pernoite'));
