use laravel::{
    Application,
    auth::{Authenticatable, RememberToken},
    console::{Console, command},
    foundation::ApplicationBuilder,
    hash::PasswordHash,
    model::{self, create, model},
    time::Timestamp,
};

#[model]
#[derive(Authenticatable)]
struct User {
    id: i64,
    #[auth(username)]
    name: String,
    #[serde(skip)]
    password: PasswordHash,
    #[serde(skip)]
    remember_token: Option<RememberToken>,
    created_at: Timestamp,
    updated_at: Timestamp,
}

/// Configures username authentication, SQLite migrations and the persistent game server.
pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .with_auth(|auth, _| {
            auth.session::<model::Users<User>>();
        })
        .with_providers(|providers| {
            providers.add(realm::RealmServiceProvider::<User>::new(crate::meadow));
        })
        .with_migrations(laravel::db::migrations!("database/migrations"))
}

/// Create a named player account.
#[command("player:create")]
async fn create_player(console: &mut Console) -> laravel::Result<()> {
    let name = console.ask("Player name").required(true).await?;
    let password = console.password("Password").required(true).await?;
    create!(User {
        name: name.trim(),
        password: &password
    })
    .await?;
    console.success("Player account created.");
    Ok(())
}
