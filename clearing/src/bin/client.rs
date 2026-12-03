//! Signs in to Clearing or renders the starting meadow to a PNG.
use app::client::{MeadowView, screenshot};
use clap::Parser;
use console::Term;
use realm::{client::ClientApp, render::WindowConfig};
use serde::{Deserialize, Serialize};
use std::{error::Error, path::PathBuf, time::Duration};

#[derive(Parser)]
#[command(about = "Walk, gather and trade in Clearing")]
struct Options {
    /// Render one offline frame and exit.
    #[arg(long, value_name = "PNG")]
    screenshot: Option<PathBuf>,
    /// Name of an account created with the server's player:create command.
    #[arg(long)]
    name: Option<String>,
    /// Full URL of the token endpoint.
    #[arg(
        long,
        env = "CLEARING_TOKEN_URL",
        default_value = "http://127.0.0.1:8000/realm/token"
    )]
    token_url: String,
    /// Address of the game:serve listener.
    #[arg(long, env = "CLEARING_GAME_URL", default_value = "ws://127.0.0.1:7777")]
    game_url: String,
}

#[derive(Serialize)]
struct Login<'a> {
    // Realm's wire field holds the identifier configured by the app's user provider.
    email: &'a str,
    password: &'a str,
}

#[derive(Deserialize)]
struct Session {
    token: String,
}

fn sign_in(url: &str, name: &str, password: &str) -> Result<Session, Box<dyn Error>> {
    Ok(reqwest::blocking::Client::builder()
        .timeout(Duration::from_secs(10))
        .redirect(reqwest::redirect::Policy::none())
        .build()?
        .post(url)
        .json(&Login {
            email: name,
            password,
        })
        .send()?
        .error_for_status()?
        .json()?)
}

fn main() -> Result<(), Box<dyn Error>> {
    let options = Options::parse();
    if let Some(path) = options.screenshot {
        return Ok(screenshot(path)?);
    }
    let term = Term::stderr();
    let name = match options.name {
        Some(name) => name,
        None => {
            term.write_str("Player name: ")?;
            term.read_line()?
        }
    };
    term.write_str("Password: ")?;
    let session = sign_in(&options.token_url, name.trim(), &term.read_secure_line()?)?;
    realm::client::run(ClientApp {
        url: options.game_url,
        token: session.token,
        window: WindowConfig {
            title: "Clearing".into(),
            width: 1000,
            height: 700,
        },
        view: MeadowView::default(),
    })
}
