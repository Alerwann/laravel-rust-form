use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("data_post", |table| {
            table.id();
            table.string("pseudo");
            table.string("commentaire");
            table.integer("note");
            table.timestamps();
        })
        .await
}
