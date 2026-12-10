mod handle_inertia_requests;

use laravel::auth::Authenticated;
use laravel::http::{Next, middleware};
use laravel::prelude::*;

use crate::models::{AccessPolicy, User};

pub use handle_inertia_requests::HandleInertiaRequests;

#[middleware]
pub async fn example_middleware(request: Request, next: Next) -> Response {
    next.run(request).await
}

#[middleware]
pub async fn ensure_access(
    Authenticated(user): Authenticated<User>,
    request: Request,
    next: Next,
    module_key: &'static str,
    option_key: &'static str,
) -> laravel::Result<Response> {
    user.authorize(AccessPolicy::access, (module_key, option_key)).await?;

    Ok(next.run(request).await)
}
