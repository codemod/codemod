use anyhow::{anyhow, Result};
use clap::Args;
use log::{info, warn};

use crate::ascii_art::print_ascii_art;
use crate::auth::storage::StoredAuth;
use crate::auth::types::{AuthTokens, UserInfo};
use crate::auth::{status_json, OidcClient, TokenStorage};
use crate::commands::output::TextOrJson;
use crate::utils::interactive::is_interactive;

#[derive(Args, Debug)]
pub struct Command {
    /// Registry URL
    #[arg(long)]
    registry: Option<String>,
    /// Organization or user scope for publishing
    #[arg(long)]
    scope: Option<String>,
    /// API key for authentication (alternative to OAuth flow)
    #[arg(long)]
    api_key: Option<String>,
    /// Output format
    #[arg(long, default_value = "text")]
    format: TextOrJson,
}

pub(crate) async fn validate_api_key_and_get_user_info(
    registry_url: &str,
    api_key: &str,
) -> Result<UserInfo> {
    let client = butterflow_core::registry::registry_http_client().build()?;
    let user_info_url = format!("{registry_url}/api/auth/oauth2/userinfo");

    let response = client
        .get(&user_info_url)
        .bearer_auth(api_key)
        .send()
        .await
        .map_err(|e| anyhow!("Failed to validate API key: {}", e))?;

    if !response.status().is_success() {
        return Err(anyhow!(
            "API key validation failed: HTTP {} - Please check your API key",
            response.status()
        ));
    }

    let user_info: UserInfo = response
        .json()
        .await
        .map_err(|e| anyhow!("Failed to parse user information: {}", e))?;

    Ok(user_info)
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

    info!(
        "Authenticating with registry: {}",
        butterflow_core::registry::redact_url(&registry_url)
    );

    // Handle API key authentication
    if let Some(api_key) = &args.api_key {
        info!("Using API key authentication");

        // Validate API key and get user info
        let user_info = validate_api_key_and_get_user_info(&registry_url, api_key).await?;

        // Create auth tokens for API key
        let auth_tokens = AuthTokens {
            access_token: api_key.clone(),
            refresh_token: None, // API keys don't have refresh tokens
            expires_at: None,    // API keys typically don't expire
            scope: vec![
                "read".to_string(),
                "write".to_string(),
                "publish".to_string(),
            ], // Default scopes
            token_type: "Bearer".to_string(),
        };

        // Create stored auth
        let stored_auth = StoredAuth {
            tokens: auth_tokens,
            user: user_info.clone(),
            registry: registry_url.clone(),
        };

        // Save authentication
        storage.save_auth(&stored_auth)?;

        if args.format == TextOrJson::Json {
            println!("{}", status_json(&registry_url, Some(&stored_auth)));
            return Ok(());
        }

        println!(
            "✓ Successfully logged in with API key as {}",
            user_info.username
        );

        if let Some(scope) = &args.scope {
            info!("Setting default publish scope to {scope}");
            // TODO: Save scope preference to config
        }

        if let Some(organizations) = &user_info.organizations {
            println!("This API key can only publish to the following organizations:");
            for org in organizations {
                println!("  - {} ({})", org.name, org.role);
            }
        }

        println!("\nYou can now publish packages using 'codemod publish'");
        print_ascii_art();
        return Ok(());
    }

    // Continue with OIDC flow if no API key provided
    let oidc_client = OidcClient::new(registry_url.clone(), registry_config)?;

    // Check current auth status
    if let Ok(Some(stored_auth)) = oidc_client.get_auth_status() {
        if oidc_client.is_token_valid(&stored_auth.tokens) {
            if args.format == TextOrJson::Json {
                println!("{}", status_json(&registry_url, Some(&stored_auth)));
                return Ok(());
            }
            println!(
                "✓ Already logged in as {} ({})",
                stored_auth.user.username,
                butterflow_core::registry::redact_url(&registry_url)
            );

            if let Some(organizations) = &stored_auth.user.organizations {
                println!(
                    "Organizations: {}",
                    organizations
                        .iter()
                        .map(|org| format!("{} ({})", org.name, org.role))
                        .collect::<Vec<_>>()
                        .join(", ")
                );
            }

            println!(
                "Use '{}' to log out or '{}' to log in to a different registry.",
                crate::utils::cli_command::npx_codemod("logout"),
                crate::utils::cli_command::npx_codemod("login --registry <url>")
            );
            return Ok(());
        }
    }

    if !is_interactive(false) {
        if args.format == TextOrJson::Json {
            println!("{}", status_json(&registry_url, None));
        }
        return Err(anyhow!(
            "Browser login requires an interactive terminal. Pass --api-key to log in without one."
        ));
    }

    // Start OIDC login flow
    match oidc_client.login().await {
        Ok(auth) => {
            if args.format == TextOrJson::Json {
                println!("{}", status_json(&registry_url, Some(&auth)));
                return Ok(());
            }

            println!("✓ Successfully logged in as {}", auth.user.username);
            if let Some(scope) = &args.scope {
                info!("Setting default publish scope to {scope}");
                // TODO: Save scope preference to config
            }

            if let Some(organizations) = &auth.user.organizations {
                println!("Available organizations:");
                for org in organizations {
                    println!("  - {} ({})", org.name, org.role);
                }
            }
            println!("\nYou can now publish packages using 'codemod publish'");
            print_ascii_art();
            Ok(())
        }
        Err(e) => {
            warn!("Authentication failed: {e}");
            Err(anyhow!("Login failed: {}", e))
        }
    }
}
