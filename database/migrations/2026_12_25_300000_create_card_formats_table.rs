use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("card_formats", |table| {
            table.id();
            table.string("name").unique();
            table.integer("width_um");
            table.integer("height_um");
            table.integer("corner_radius_um");
        })
        .await?;

    tx.query(
        "INSERT INTO card_formats (name, width_um, height_um, corner_radius_um)
            VALUES ('Eredeti kártya', 89500, 57000, 3000)",
    )
    .statement()
    .await?;

    Ok(())
}
