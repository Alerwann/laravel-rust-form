use laravel::prelude::*;
use serde_json::json;
use crate::http::handlers::data_posts::{index,store};


pub fn routes(route: &mut Router) {
    route.get("/version", async || Json(json!({ "laravel": laravel::VERSION })));
    route.get("/livreor", index);
    route.post("/livreor", store);
}
