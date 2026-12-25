use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("print_runs", |table| {
            table.id();
            table
                .foreign_id("design_id")
                .nullable()
                .constrained()
                .null_on_delete();
            table
                .foreign_id("printer_profile_id")
                .nullable()
                .constrained()
                .null_on_delete();
            table.json("settings");
            table
                .enumeration("state", ["generated", "printed", "discarded"])
                .index();
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("print_run_card", |table| {
            table.foreign_id("print_run_id").constrained().cascade_on_delete();
            table.foreign_id("card_id").constrained().cascade_on_delete();
            table.integer("sheet");
            table.integer("slot");

            table.unique(["print_run_id", "card_id"]);
        })
        .await
}
