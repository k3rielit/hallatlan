use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("printer_profiles", |table| {
            table.id();
            table.string("name").unique();
            table.foreign_id("paper_size_id").constrained();
            table.enumeration(
                "duplex_mode",
                ["long_edge", "short_edge", "manual_long_edge", "manual_short_edge"],
            );
            table.integer("min_margin_um");
            table.integer("back_offset_x_um");
            table.integer("back_offset_y_um");
            table.timestamp("calibrated_at").nullable();
            table.timestamps();
        })
        .await
}
