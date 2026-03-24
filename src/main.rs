#[tokio::main]
async fn main() -> hello_cargo::Result<()> {
    hello_cargo::init_tracing();
    let config_path =
        std::env::var("GATEWAY_CONFIG").unwrap_or_else(|_| "config/gateway.toml".to_string());

    hello_cargo::run_from_path(config_path).await
}
