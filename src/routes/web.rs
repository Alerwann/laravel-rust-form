use laravel::prelude::*;

use crate::http::handlers::{livreor, welcome};


pub fn routes(route: &mut Router) {
    route.get("/", welcome::show);
    route.get("/livreor",livreor::show);

    route.fallback(async || laravel::abort(404));
}
