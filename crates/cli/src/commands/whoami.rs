use anyhow::{anyhow, Result};
use chrono::Utc;
use clap::Args;

use crate::ascii_art::print_ascii_art;
use crate::auth::{status_json, OidcClient, TokenStorage};
use crate::commands::output::TextOrJson;

#[derive(Args, Debug)]
pub struct Command {
    /// Registry URL to check
    #[arg(long)]
    registry: Option<String>,
    /// Show detailed information including token scopes
    #[arg(long)]
    detailed: bool,
    /// Output format
    #[arg(long, default_value = "text")]
    format: TextOrJson,
}

pub async fn handler(args: &Command) -> Result<()> {
    let storage = TokenStorage::new()?;
    let config = storage.load_config()?;

    let registry_url = args
        .registry
        .as_ref()
        .unwrap_or(&config.default_registry)
        .clone();

    let registry_config = config
        .registries
        .get(&registry_url)
        .ok_or_else(|| {
            anyhow!(
                "Unknown registry: {}",
                butterflow_core::registry::redact_url(&registry_url)
            )
        })?
        .clone();

    let oidc_client = OidcClient::new(registry_url.clone(), registry_config)?;

    let auth_file = oidc_client
        .get_auth_status()?
        .filter(|auth| oidc_client.is_token_valid(&auth.tokens));

    if args.format == TextOrJson::Json {
        let mut status = status_json(&registry_url, auth_file.as_ref());
        if let Some(auth) = auth_file.as_ref().filter(|_| args.detailed) {
            status["token"] = serde_json::json!({
                "type": auth.tokens.token_type,
                "scopes": auth.tokens.scope,
                "expires_at": auth.tokens.expires_at,
                "has_refresh_token": auth.tokens.refresh_token.is_some(),
            });
        }
        println!("{status}");
        if auth_file.is_none() {
            std::process::exit(1);
        }
        return Ok(());
    }

    match auth_file {
        Some(stored_auth) => {
            print_ascii_art();
            println!(
                "✓ Logged in to: {}",
                butterflow_core::registry::redact_url(&registry_url)
            );
            println!("Username: {}", stored_auth.user.username);
            println!("Email: {}", stored_auth.user.email);
            println!("User ID: {}", stored_auth.user.id);

            if let Some(organizations) = &stored_auth.user.organizations {
                println!("\nOrganizations:");
                for org in organizations {
                    println!("  - {} ({})", org.name, org.role);
                }
            }

            if args.detailed {
                println!("\nToken Details:");
                println!("Type: {}", stored_auth.tokens.token_type);
                println!("Scopes: {}", stored_auth.tokens.scope.join(", "));

                if let Some(expires_at) = stored_auth.tokens.expires_at {
                    let now = Utc::now();
                    if expires_at > now {
                        let duration = expires_at - now;
                        let hours = duration.num_hours();
                        let minutes = duration.num_minutes() % 60;
                        println!("Expires: in {hours}h {minutes}m");
                    } else {
                        println!("Expires: ⚠️  Token expired");
                    }
                } else {
                    println!("Expires: Never");
                }

                println!(
                    "Refresh token: {}",
                    if stored_auth.tokens.refresh_token.is_some() {
                        "Available"
                    } else {
                        "None"
                    }
                );
            }
        }
        None => {
            println!(
                "✗ Not logged in to {}",
                butterflow_core::registry::redact_url(&registry_url)
            );
            println!(
                "\nRun '{}' to authenticate",
                crate::utils::cli_command::npx_codemod("login")
            );
            std::process::exit(1);
        }
    }

    Ok(())
}
