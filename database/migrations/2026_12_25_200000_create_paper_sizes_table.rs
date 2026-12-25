use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("paper_sizes", |table| {
            table.id();
            table.string("name").unique();
            table.integer("width_um");
            table.integer("height_um");
        })
        .await?;

    tx.query(
        "INSERT INTO paper_sizes (name, width_um, height_um) VALUES
            ('A4', 210000, 297000), ('A3', 297000, 420000), ('SRA3', 320000, 450000)",
    )
    .statement()
    .await?;

    Ok(())
}
