use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("cards", |table| {
            table.id();
            table.ulid("public_id").unique();
            table.text("question");
            table.text("answer");
            table.text("question_key").unique();
            table.text("answer_key").index();
            table.text("source_url").nullable();
            table
                .enumeration("status", ["unchecked", "verified", "doubtful", "rejected"])
                .default("unchecked")
                .index();
            table.text("note").nullable();
            table.timestamps();
        })
        .await
}
