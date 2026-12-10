use laravel::auth::{Authenticate, RedirectIfAuthenticated};
use laravel::http::middleware::PreventRequestForgery;
use laravel::prelude::*;

use crate::http::handlers::{
    access_plans, accounts_payable, accounts_receivable, apartment_board, apartment_charges, apartment_cleanings,
    apartment_entries, apartment_exits, apartment_releases, apartment_statements, apartments, appearance, cashflow,
    dashboard, finance_categories, finance_reports, governance, governance_reports, login, motel, product_categories,
    products, room_types, stock, system_settings, users, welcome,
};
use crate::http::middleware::ensure_access;

pub fn routes(route: &mut Router) {
    route.middleware(RedirectIfAuthenticated).group(|route| {
        route.get("/", login::show);
        route.post("/login", login::store);
    });

    route.middleware(Authenticate).group(|route| {
        route.get("/dashboard", dashboard::index);
        route
            .get("/motel", motel::index)
            .middleware(ensure_access("motel", "apartments"));
        route
            .get("/apartamentos", apartment_board::index)
            .middleware(ensure_access("motel", "apartments"));
        route
            .get("/estoque", stock::index)
            .middleware(ensure_access("stock", "dashboard"));
        route
            .get("/financeiro", cashflow::index)
            .middleware(ensure_access("finance", "cashflow"));
        route
            .post("/financeiro/caixa/abrir", cashflow::open)
            .middleware(ensure_access("finance", "cashflow"));
        route
            .post("/financeiro/caixa/{id}/fechar", cashflow::close)
            .middleware(ensure_access("finance", "cashflow"));
        route
            .post("/financeiro/lancamentos", cashflow::store_movement)
            .middleware(ensure_access("finance", "cashflow"));
        route
            .delete("/financeiro/lancamentos/{id}", cashflow::destroy_movement)
            .middleware(ensure_access("finance", "cashflow"));
        route
            .get("/financeiro/contas-pagar", accounts_payable::index)
            .middleware(ensure_access("finance", "expenses"));
        route
            .post("/financeiro/contas-pagar", accounts_payable::store)
            .middleware(ensure_access("finance", "expenses"));
        route
            .put("/financeiro/contas-pagar/{id}", accounts_payable::update)
            .middleware(ensure_access("finance", "expenses"));
        route
            .delete("/financeiro/contas-pagar/{id}", accounts_payable::destroy)
            .middleware(ensure_access("finance", "expenses"));
        route
            .post(
                "/financeiro/contas-pagar/parcelas/{id}/baixar",
                accounts_payable::settle,
            )
            .middleware(ensure_access("finance", "expenses"));
        route
            .get("/financeiro/contas-receber", accounts_receivable::index)
            .middleware(ensure_access("finance", "receivables"));
        route
            .post("/financeiro/contas-receber", accounts_receivable::store)
            .middleware(ensure_access("finance", "receivables"));
        route
            .put("/financeiro/contas-receber/{id}", accounts_receivable::update)
            .middleware(ensure_access("finance", "receivables"));
        route
            .delete("/financeiro/contas-receber/{id}", accounts_receivable::destroy)
            .middleware(ensure_access("finance", "receivables"));
        route
            .post(
                "/financeiro/contas-receber/parcelas/{id}/baixar",
                accounts_receivable::settle,
            )
            .middleware(ensure_access("finance", "receivables"));
        route
            .get("/financeiro/categorias", finance_categories::index)
            .middleware(ensure_access("finance", "categories"));
        route
            .post("/financeiro/categorias", finance_categories::store)
            .middleware(ensure_access("finance", "categories"));
        route
            .put("/financeiro/categorias/{finance_category}", finance_categories::update)
            .middleware(ensure_access("finance", "categories"));
        route
            .delete("/financeiro/categorias/{finance_category}", finance_categories::destroy)
            .middleware(ensure_access("finance", "categories"));
        route
            .get("/financeiro/relatorios", finance_reports::index)
            .middleware(ensure_access("finance", "reports"));
        route
            .get("/estoque/produtos", products::index)
            .middleware(ensure_access("stock", "products"));
        route
            .post("/estoque/produtos", products::store)
            .middleware(ensure_access("stock", "products"));
        route
            .put("/estoque/produtos/{product}", products::update)
            .middleware(ensure_access("stock", "products"));
        route
            .delete("/estoque/produtos/{product}", products::destroy)
            .middleware(ensure_access("stock", "products"));
        route
            .get("/estoque/categorias", product_categories::index)
            .middleware(ensure_access("stock", "categories"));
        route
            .post("/estoque/categorias", product_categories::store)
            .middleware(ensure_access("stock", "categories"));
        route
            .put("/estoque/categorias/{product_category}", product_categories::update)
            .middleware(ensure_access("stock", "categories"));
        route
            .delete("/estoque/categorias/{product_category}", product_categories::destroy)
            .middleware(ensure_access("stock", "categories"));
        route
            .get("/estoque/movimentacoes", stock::movements_index)
            .middleware(ensure_access("stock", "movements"));
        route
            .post("/estoque/movimentacoes", stock::store_movement)
            .middleware(ensure_access("stock", "movements"));
        route
            .get("/estoque/fornecedores", stock::suppliers_index)
            .middleware(ensure_access("stock", "suppliers"));
        route
            .post("/estoque/fornecedores", stock::store_supplier)
            .middleware(ensure_access("stock", "suppliers"));
        route
            .put("/estoque/fornecedores/{supplier}", stock::update_supplier)
            .middleware(ensure_access("stock", "suppliers"));
        route
            .delete("/estoque/fornecedores/{supplier}", stock::destroy_supplier)
            .middleware(ensure_access("stock", "suppliers"));
        route
            .get("/governanca", governance::index)
            .middleware(ensure_access("motel", "governance"));
        route
            .get("/governanca/relatorio", governance_reports::index)
            .middleware(ensure_access("motel", "governance"));
        route
            .post("/governanca/{apartment}/liberacoes", apartment_releases::store)
            .middleware(ensure_access("motel", "governance"));
        route
            .post("/apartamentos/{apartment}/entradas", apartment_entries::store)
            .middleware(ensure_access("motel", "apartments"));
        route
            .post("/apartamentos/{apartment}/saidas", apartment_exits::store)
            .middleware(ensure_access("motel", "apartments"));
        route
            .post("/apartamentos/{apartment}/extratos", apartment_statements::store)
            .middleware(ensure_access("motel", "apartments"));
        route
            .post("/apartamentos/{apartment}/lancamentos", apartment_charges::store)
            .middleware(ensure_access("motel", "apartments"));
        route
            .post("/apartamentos/{apartment}/limpezas", apartment_cleanings::store)
            .middleware(ensure_access("motel", "apartments"));
        route.post("/logout", login::destroy);
        route.get("/configuracoes/aparencia", appearance::edit);
        route.put("/configuracoes/aparencia", appearance::update);
        route
            .get("/cadastros/apartamentos", apartments::index)
            .middleware(ensure_access("motel", "apartment_catalog"));
        route
            .post("/cadastros/apartamentos", apartments::store)
            .middleware(ensure_access("motel", "apartment_catalog"));
        route
            .put("/cadastros/apartamentos/{apartment}", apartments::update)
            .middleware(ensure_access("motel", "apartment_catalog"));
        route
            .delete("/cadastros/apartamentos/{apartment}", apartments::destroy)
            .middleware(ensure_access("motel", "apartment_catalog"));
        route
            .get("/cadastros/tipos-de-quartos", room_types::index)
            .middleware(ensure_access("motel", "room_types"));
        route
            .post("/cadastros/tipos-de-quartos", room_types::store)
            .middleware(ensure_access("motel", "room_types"));
        route
            .put("/cadastros/tipos-de-quartos/{room_type}", room_types::update)
            .middleware(ensure_access("motel", "room_types"));
        route
            .delete("/cadastros/tipos-de-quartos/{room_type}", room_types::destroy)
            .middleware(ensure_access("motel", "room_types"));
        route
            .get("/cadastros/usuarios", users::index)
            .middleware(ensure_access("settings", "users"));
        route
            .post("/cadastros/usuarios", users::store)
            .middleware(ensure_access("settings", "users"));
        route
            .put("/cadastros/usuarios/{user}", users::update)
            .middleware(ensure_access("settings", "users"));
        route
            .delete("/cadastros/usuarios/{user}", users::destroy)
            .middleware(ensure_access("settings", "users"));
        route
            .get("/configuracoes/planos-de-acesso", access_plans::index)
            .middleware(ensure_access("settings", "access_plans"));
        route
            .post("/configuracoes/planos-de-acesso", access_plans::store)
            .middleware(ensure_access("settings", "access_plans"));
        route
            .put("/configuracoes/planos-de-acesso/{access_plan}", access_plans::update)
            .middleware(ensure_access("settings", "access_plans"));
        route
            .delete("/configuracoes/planos-de-acesso/{access_plan}", access_plans::destroy)
            .middleware(ensure_access("settings", "access_plans"));
        route
            .get("/configuracoes/sistema", system_settings::edit)
            .middleware(ensure_access("settings", "system"));
        route
            .put("/configuracoes/sistema", system_settings::update)
            .middleware(ensure_access("settings", "system"));
    });

    route.get("/welcome", welcome::show);

    route
        .fallback(async || laravel::abort(404))
        .without_middleware::<PreventRequestForgery>();
}
