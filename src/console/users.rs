use laravel::console::{Console, command};
use laravel::model::create;

use crate::models::User;

/// Create a user that can sign in (web session or app token).
#[command("users:create")]
async fn create_user(
    /// Email address.
    email: String,
    /// Password.
    password: String,
    /// Display name.
    #[arg(long, default_value = "User")]
    name: String,
    console: &mut Console,
) -> laravel::Result<()> {
    let user = create!(User {
        name: name,
        email: email.to_lowercase(),
        password: password
    })
    .await?;
    console.success(format!("Created user `{}`.", user.email));
    Ok(())
}
