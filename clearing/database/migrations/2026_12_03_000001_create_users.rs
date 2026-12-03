use laravel::db::AnyTransaction;

/// Creates named accounts for Clearing's session guard.
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema().create("users", |table| {
        table.id();
        table.string("name").unique();
        table.string("password");
        table.remember_token();
        table.timestamps();
    }).await
}
