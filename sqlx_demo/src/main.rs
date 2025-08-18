#![allow(unused)]
use sqlx::sqlite::SqlitePool;

#[derive(Debug)]
struct User {
    name: String,
    email: String,
}

#[tokio::main(flavor = "current_thread")]
async fn main() -> anyhow::Result<()> {
    let pool = SqlitePool::connect(&std::env::var("DATABASE_URL")?).await?;
    let users = sqlx::query_as!(
        User,
        "SELECT name, email FROM users",
    )
    .fetch_all(&pool).await?;
    println!("{users:#?}");

    println!("First user’s name: {}", users[0].name);
    Ok(())
}
