use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};
use laravel::model::update;
use laravel::prelude::*;
use laravel::validation::InvalidInput;
use serde::{Deserialize, Serialize};

use crate::models::User;

const VALID_PLANS: &[&str] = &["floresta", "oceano", "terracota", "grafite", "vinho", "personalizado"];

#[derive(Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
struct ColorPalette {
    sidebar_bg: String,
    topbar_bg: String,
    page_bg: String,
    surface_bg: String,
    accent: String,
    text: String,
}

#[laravel::input]
#[validate(authenticated)]
pub struct UpdateAppearance {
    #[validate(
        required.message("Selecione um tema."),
        one_of("light", "dark", "system").message("Selecione um tema válido."),
    )]
    appearance_theme: String,
    #[serde(default)]
    reduce_motion: bool,
    color_plan: Option<String>,
    color_palette: Option<String>,
    daily_alert_minutes: Option<String>,
}

pub async fn edit() -> Page {
    inertia::render("Configuracoes/Aparencia", props! {})
}

pub async fn update(
    Authenticated(mut user): Authenticated<User>,
    Valid(input): Valid<UpdateAppearance>,
) -> laravel::Result<Redirect> {
    let color_plan = match input.color_plan.as_deref().map(str::trim).filter(|v| !v.is_empty()) {
        Some(plan) if VALID_PLANS.contains(&plan) => plan.to_owned(),
        Some(_) => {
            return Err(InvalidInput::new()
                .with("color_plan", "Selecione um plano de cores válido.")
                .into());
        }
        None => user.color_plan.clone(),
    };

    let color_palette = match input.color_palette.as_deref().map(str::trim).filter(|v| !v.is_empty()) {
        Some(raw) => {
            let palette: ColorPalette = serde_json::from_str(raw)
                .map_err(|_| InvalidInput::new().with("color_palette", "Paleta de cores inválida."))?;
            for value in [
                &palette.sidebar_bg,
                &palette.topbar_bg,
                &palette.page_bg,
                &palette.surface_bg,
                &palette.accent,
                &palette.text,
            ] {
                if !is_hex_color(value) {
                    return Err(InvalidInput::new()
                        .with(
                            "color_palette",
                            "Todas as cores devem estar no formato hexadecimal (#RRGGBB).",
                        )
                        .into());
                }
            }
            Some(serde_json::to_string(&palette)?)
        }
        None => user.color_palette.clone(),
    };

    let daily_alert_minutes = match input.daily_alert_minutes.as_deref().map(str::trim) {
        Some("") => {
            return Err(InvalidInput::new()
                .with(
                    "daily_alert_minutes",
                    "Informe os minutos para o aviso (0 para desativar).",
                )
                .into());
        }
        Some(raw) => match raw.parse::<i32>() {
            Ok(minutes) if (0..=1440).contains(&minutes) => minutes,
            _ => {
                return Err(InvalidInput::new()
                    .with("daily_alert_minutes", "Informe um valor entre 0 e 1440 minutos.")
                    .into());
            }
        },
        None => user.daily_alert_minutes,
    };

    update!(user {
        appearance_theme: input.appearance_theme,
        reduce_motion: input.reduce_motion,
        color_plan,
        color_palette,
        daily_alert_minutes,
    })
    .await?;

    Ok(Redirect::to("/configuracoes/aparencia").with("status", "Configurações salvas."))
}

fn is_hex_color(value: &str) -> bool {
    let bytes = value.as_bytes();
    bytes.len() == 7 && bytes[0] == b'#' && bytes[1..].iter().all(|b| b.is_ascii_hexdigit())
}
