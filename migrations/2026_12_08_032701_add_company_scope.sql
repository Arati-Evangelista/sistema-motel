alter table users add column company_id bigint;
alter table room_categories add column company_id bigint;
alter table rooms add column company_id bigint;
alter table guests add column company_id bigint;
alter table stays add column company_id bigint;

do $$
begin
    if exists (select 1 from room_categories where company_id is null)
        or exists (select 1 from rooms where company_id is null)
        or exists (select 1 from guests where company_id is null)
        or exists (select 1 from stays where company_id is null) then
        raise exception 'ha registros de negocio sem company_id; associe uma empresa antes de concluir o isolamento';
    end if;
end $$;

alter table room_categories alter column company_id set not null;
alter table rooms alter column company_id set not null;
alter table guests alter column company_id set not null;
alter table stays alter column company_id set not null;

alter table users
    add constraint users_company_id_foreign
    foreign key (company_id) references companies (id) on delete restrict;

alter table room_categories
    add constraint room_categories_company_id_foreign
    foreign key (company_id) references companies (id) on delete restrict;

alter table rooms
    add constraint rooms_company_id_foreign
    foreign key (company_id) references companies (id) on delete restrict;

alter table guests
    add constraint guests_company_id_foreign
    foreign key (company_id) references companies (id) on delete restrict;

alter table stays
    add constraint stays_company_id_foreign
    foreign key (company_id) references companies (id) on delete restrict;

alter table room_categories drop constraint if exists room_categories_nome_unique;
alter table rooms drop constraint if exists rooms_numero_unique;

alter table room_categories
    add constraint room_categories_company_id_nome_unique unique (company_id, nome);
alter table rooms
    add constraint rooms_company_id_numero_unique unique (company_id, numero);

alter table room_categories
    add constraint room_categories_id_company_id_unique unique (id, company_id);
alter table rooms
    add constraint rooms_id_company_id_unique unique (id, company_id);
alter table guests
    add constraint guests_id_company_id_unique unique (id, company_id);
alter table stays
    add constraint stays_id_company_id_unique unique (id, company_id);

alter table rooms
    add constraint rooms_category_company_foreign
    foreign key (room_category_id, company_id) references room_categories (id, company_id) on delete restrict;

alter table stays
    add constraint stays_room_company_foreign
    foreign key (room_id, company_id) references rooms (id, company_id) on delete restrict;

alter table stays
    add constraint stays_guest_company_foreign
    foreign key (guest_id, company_id) references guests (id, company_id) on delete restrict;

create index users_company_id_index on users (company_id);
create index room_categories_company_id_index on room_categories (company_id);
create index rooms_company_id_status_index on rooms (company_id, status);
create index guests_company_id_index on guests (company_id);
create index stays_company_id_status_index on stays (company_id, status);
