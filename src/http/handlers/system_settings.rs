use laravel::inertia::{self, Page, props};
use laravel::model::update;
use laravel::prelude::*;
use serde::Serialize;

use crate::models::SystemSetting;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct SystemSettingsView {
    nome: String,
    razao_social: Option<String>,
    cnpj: Option<String>,
    telefone: Option<String>,
    email: Option<String>,
    cep: Option<String>,
    logradouro: Option<String>,
    numero: Option<String>,
    complemento: Option<String>,
    bairro: Option<String>,
    cidade: Option<String>,
    uf: Option<String>,
    observacao: Option<String>,
}

#[laravel::input(fills = SystemSetting)]
#[validate(authenticated)]
pub struct UpdateSystemSettings {
    #[validate(
        required.message("Informe o nome do estabelecimento."),
        max_length(255).message("O nome deve ter no máximo 255 caracteres."),
    )]
    nome: String,
    #[validate(max_length(255).message("A razão social deve ter no máximo 255 caracteres."))]
    razao_social: Option<String>,
    #[validate(regex(r"\A(\d{14}|\d{2}\.\d{3}\.\d{3}/\d{4}-\d{2})\z").message("Informe um CNPJ válido."))]
    cnpj: Option<String>,
    #[validate(
        max_length(20).message("O telefone deve ter no máximo 20 caracteres."),
        regex(r"\A(?:\(\d{2}\) \d{4,5}-\d{4}|\d{10,11})\z").message("Informe um telefone válido."),
    )]
    telefone: Option<String>,
    #[transform(lowercase)]
    #[validate(
        regex(r"\A[A-Za-z0-9._%+-]+@[A-Za-z0-9.-]+\.[A-Za-z]{2,}\z").message("Informe um e-mail válido."),
        max_length(255).message("O e-mail deve ter no máximo 255 caracteres."),
    )]
    email: Option<String>,
    #[validate(regex(r"\A\d{5}-?\d{3}\z").message("Informe um CEP válido."))]
    cep: Option<String>,
    #[validate(max_length(255).message("O logradouro deve ter no máximo 255 caracteres."))]
    logradouro: Option<String>,
    #[validate(max_length(20).message("O número deve ter no máximo 20 caracteres."))]
    numero: Option<String>,
    #[validate(max_length(255).message("O complemento deve ter no máximo 255 caracteres."))]
    complemento: Option<String>,
    #[validate(max_length(255).message("O bairro deve ter no máximo 255 caracteres."))]
    bairro: Option<String>,
    #[validate(max_length(255).message("A cidade deve ter no máximo 255 caracteres."))]
    cidade: Option<String>,
    #[transform(uppercase)]
    #[validate(regex(r"\A[A-Z]{2}\z").message("Informe a UF com 2 letras."))]
    uf: Option<String>,
    #[validate(max_length(1000).message("A observação deve ter no máximo 1000 caracteres."))]
    observacao: Option<String>,
}

pub async fn edit() -> laravel::Result<Page> {
    let settings = SystemSetting::current().await?;

    Ok(inertia::render(
        "Configuracoes/Sistema",
        props! {
            settings => view(settings),
        },
    ))
}

pub async fn update(Valid(input): Valid<UpdateSystemSettings>) -> laravel::Result<Redirect> {
    let mut settings = SystemSetting::current().await?;
    update!(settings { ..input }).await?;

    Ok(Redirect::to("/configuracoes/sistema").with("status", "Configurações do sistema salvas."))
}

fn view(settings: SystemSetting) -> SystemSettingsView {
    SystemSettingsView {
        nome: settings.nome,
        razao_social: settings.razao_social,
        cnpj: settings.cnpj,
        telefone: settings.telefone,
        email: settings.email,
        cep: settings.cep,
        logradouro: settings.logradouro,
        numero: settings.numero,
        complemento: settings.complemento,
        bairro: settings.bairro,
        cidade: settings.cidade,
        uf: settings.uf,
        observacao: settings.observacao,
    }
}
