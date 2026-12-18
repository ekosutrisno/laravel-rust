use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    // Password logins are gone, so the remember cookies they issued must stop signing users back in...
    tx.query("UPDATE users SET remember_token = NULL WHERE remember_token IS NOT NULL")
        .statement()
        .await?;

    Ok(())
}
