use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("designs", |table| {
            table.id();
            table.string("name").unique();
            table.boolean("outlined");
            table.json("front_settings");
            table.json("back_settings");
            table.json("front_artwork").nullable();
            table.json("back_artwork").nullable();
            table.timestamps();
        })
        .await?;

    tx.query(
        r##"INSERT INTO designs
            (name, outlined, front_settings, back_settings, front_artwork, back_artwork, created_at, updated_at)
        VALUES
            ('Körvonalas, fekete-fehér', 1,
                '{"background":"#ffffff","text_color":"#000000","weight":"semibold","align":"center","vertical_align":"middle","max_size":220,"min_size":90,"text_insets":{"left":6000,"top":6000,"right":6000,"bottom":6000}}',
                '{"background":"#ffffff","text_color":"#000000","weight":"semibold","align":"center","vertical_align":"middle","max_size":300,"min_size":90,"text_insets":{"left":6000,"top":6000,"right":6000,"bottom":6000}}',
                NULL, NULL, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
            ('Színes', 0,
                '{"background":"#fff6e0","text_color":"#292018","weight":"semibold","align":"center","vertical_align":"middle","max_size":220,"min_size":90,"text_insets":{"left":6000,"top":6000,"right":6000,"bottom":6000}}',
                '{"background":"#e6f4f1","text_color":"#12312b","weight":"semibold","align":"center","vertical_align":"middle","max_size":300,"min_size":90,"text_insets":{"left":6000,"top":6000,"right":6000,"bottom":6000}}',
                '{"file":"built-in/default-front.svg","kind":"svg","width":96,"height":65,"has_text":false}',
                '{"file":"built-in/default-back.svg","kind":"svg","width":96,"height":65,"has_text":false}',
                CURRENT_TIMESTAMP, CURRENT_TIMESTAMP)"##,
    )
    .statement()
    .await?;

    Ok(())
}
