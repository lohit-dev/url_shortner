use std::net::IpAddr;

use axum::Router;
use axum::routing::{get, post};
use eyre::WrapErr;
use tokio::net::TcpListener;
use tracing::info;

pub mod handlers;
pub mod primitives;

use crate::server::handlers::HandlerState;

pub struct Server {
    pub port: u16,
    pub handler_state: HandlerState,
}

impl Default for Server {
    fn default() -> Self {
        Self::new(8080, HandlerState::default())
    }
}

impl Server {
    pub fn new(port: u16, state: HandlerState) -> Self {
        Server {
            port,
            handler_state: state,
        }
    }

    pub async fn run(self) -> eyre::Result<()> {
        let addr = (IpAddr::from([0, 0, 0, 0]), self.port);
        let listener = TcpListener::bind(addr)
            .await
            .wrap_err("failed to bind TCP listener")?;

        let router = Router::new()
            .route("/health", get(handlers::health))
            .route("/shorten", post(handlers::shorten))
            .route("/{code}", get(handlers::redirect))
            .with_state(self.handler_state);

        info!("server started on port {}", self.port);
        axum::serve(listener, router)
            .await
            .wrap_err("server error")?;
        Ok(())
    }
}
