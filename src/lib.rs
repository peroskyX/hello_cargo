pub mod auth;
pub mod cache;
pub mod config;
pub mod error;
pub mod load_balance;
pub mod proxy;
pub mod rate_limit;
pub mod server;

pub use error::{GatewayError, Result};
pub use server::run_from_path;

pub fn init_tracing() {
    use tracing_subscriber::{EnvFilter, fmt, prelude::*};

    let filter = EnvFilter::try_from_default_env()
        .unwrap_or_else(|_| EnvFilter::new("hello_cargo=debug,info"));

    tracing_subscriber::registry()
        .with(filter)
        .with(fmt::layer())
        .try_init()
        .ok();
}
