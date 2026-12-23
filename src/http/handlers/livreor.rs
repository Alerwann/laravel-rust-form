use laravel::{
    db::{self, col},
    inertia::{self, Page, props},
};
use crate::models::data_post::DataPost;

pub async fn show() -> laravel::Result<Page> {
    let datas: Vec<DataPost> = db::table("data_post")
        .order_by(col("note").desc())
        .get()
        .await?;

    Ok(inertia::render(
        "Livreor",
        props! {
            laravelVersion => laravel::VERSION,
            datas => datas,
        },
    ))
}