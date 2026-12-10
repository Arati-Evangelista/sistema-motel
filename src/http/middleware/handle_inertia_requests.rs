use laravel::inertia::{self, Props, props};
use laravel::prelude::*;
use serde::Serialize;

use crate::models::{SystemSetting, User};
use crate::support::access_control;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct SharedUser {
    id: u64,
    name: String,
    email: String,
    access_options: Vec<String>,
    appearance_theme: String,
    reduce_motion: bool,
    color_plan: String,
    color_palette: Option<serde_json::Value>,
    daily_alert_minutes: i32,
}

pub struct HandleInertiaRequests;

impl inertia::Middleware for HandleInertiaRequests {
    async fn share(&self, request: &Request) -> laravel::Result<Props> {
        let user: Option<User> = request.user().await?;
        let user = if let Some(user) = user {
            let access_options = access_control::allowed_options(&user).await?;
            let color_palette = user
                .color_palette
                .as_deref()
                .and_then(|raw| serde_json::from_str::<serde_json::Value>(raw).ok());
            Some(SharedUser {
                id: user.id,
                name: user.name,
                email: user.email,
                access_options,
                appearance_theme: user.appearance_theme,
                reduce_motion: user.reduce_motion,
                color_plan: user.color_plan,
                color_palette,
                daily_alert_minutes: user.daily_alert_minutes,
            })
        } else {
            None
        };

        let establishment_name = SystemSetting::current().await?.nome;

        Ok(props! {
            name => laravel::config().app.name.clone(),
            establishmentName => establishment_name,
            status => request.session()?.get::<String>("status"),
            user => user,
        })
    }

    fn configure(&self, config: inertia::Config) -> inertia::Config {
        config.encrypt_history(true)
    }

    fn error_page(&self) -> Option<&str> {
        Some("Error")
    }
}
