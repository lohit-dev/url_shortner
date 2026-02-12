use std::collections::HashMap;
use std::sync::Arc;

use tokio::sync::RwLock;
use tracing_subscriber::{EnvFilter, fmt, layer::SubscriberExt, util::SubscriberInitExt};

use eyre::WrapErr;
use url_shortner::server::{Server, handlers::HandlerState};
use url_shortner::settings::Settings;

#[tokio::main]
async fn main() -> eyre::Result<()> {
    setup_tracing();

    let config = Settings::new().wrap_err("failed to load settings")?;
    let store = Arc::new(RwLock::new(HashMap::new()));
    let state = HandlerState {
        store,
        base_url: config.base_url,
    };
    let server = Server::new(config.port, state);
    server.run().await?;
    Ok(())
}

fn setup_tracing() {
    let env_filter = EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info"));

    tracing_subscriber::registry()
        .with(env_filter)
        .with(fmt::layer().with_target(true).pretty())
        .init();
}
