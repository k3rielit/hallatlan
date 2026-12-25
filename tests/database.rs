use laravel::db;
use laravel::testing::prelude::*;

#[laravel::test]
async fn sqlite_enforces_foreign_keys(_app: Application) -> laravel::Result<()> {
    let enabled: Option<i64> = db::query!("SELECT foreign_keys FROM pragma_foreign_keys")
        .scalar()
        .await?;

    assert_eq!(enabled, Some(1));

    Ok(())
}
