use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("tags", |table| {
            table.id();
            table.string("name");
            table.string("name_key").unique();
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("card_tag", |table| {
            table.foreign_id("card_id").constrained().cascade_on_delete();
            table.foreign_id("tag_id").constrained().cascade_on_delete();

            table.unique(["card_id", "tag_id"]);
        })
        .await
}
