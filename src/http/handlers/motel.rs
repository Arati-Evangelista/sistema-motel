use laravel::prelude::*;

pub async fn index() -> Redirect {
    Redirect::to("/apartamentos")
}
