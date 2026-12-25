use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("decks", |table| {
            table.id();
            table.string("name").unique();
            table.text("description").nullable();
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("deck_card", |table| {
            table.foreign_id("deck_id").constrained().cascade_on_delete();
            table.foreign_id("card_id").constrained().cascade_on_delete();
            table.integer("position");

            table.unique(["deck_id", "card_id"]);
        })
        .await
}
