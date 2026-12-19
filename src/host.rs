use anyhow::{Context, Result};
use axum::{routing::get, Router};
use serde::Serialize;
use std::{net::SocketAddr, path::PathBuf, sync::Arc};
use tokio::{net::TcpListener, signal};
use tower_http::{services::ServeDir, trace::TraceLayer};

use crate::config::Config;

#[derive(Clone)]
struct HostState {
    config: Arc<Config>,
}

#[derive(Serialize)]
struct Health<'a> {
    status: &'a str,
    sites: usize,
    app_pools: usize,
}

pub async fn run(config_path: PathBuf) -> Result<()> {
    let config = Config::load(&config_path)?;

    let mut listeners = Vec::new();
    for site in &config.sites {
        if !site.enabled {
            continue;
        }
        for binding in &site.bindings {
            if binding.protocol != "http" {
                continue;
            }
            let addr: SocketAddr = format!("{}:{}", binding_host(&binding.host), binding.port)
                .parse()
                .with_context(|| format!("invalid binding {}:{}", binding.host, binding.port))?;
            let app = Router::new()
                .fallback_service(ServeDir::new(&site.physical_path))
                .layer(TraceLayer::new_for_http());
            let listener = TcpListener::bind(addr)
                .await
                .with_context(|| format!("failed to listen on {}", addr))?;
            tracing::info!(site = %site.name, address = %addr, "site started");
            listeners.push(tokio::spawn(async move {
                axum::serve(listener, app)
                    .with_graceful_shutdown(shutdown_signal())
                    .await
                    .context("HTTP listener stopped")
            }));
        }
    }

    let state = HostState {
        config: Arc::new(config),
    };
    let management_addr: SocketAddr = state
        .config
        .management
        .listen
        .parse()
        .context("invalid management listen address")?;
    let management_app = Router::new()
        .route("/health", get(health))
        .route("/api/config", get(config_snapshot))
        .with_state(state);
    let management_listener = TcpListener::bind(management_addr)
        .await
        .with_context(|| format!("failed to listen on management address {}", management_addr))?;
    tracing::info!(address = %management_addr, "management endpoint started");

    let management = tokio::spawn(async move {
        axum::serve(management_listener, management_app)
            .with_graceful_shutdown(shutdown_signal())
            .await
            .context("management listener stopped")
    });

    listeners.push(management);
    for listener in listeners {
        listener.await??;
    }
    Ok(())
}

fn binding_host(host: &str) -> &str {
    if host.trim().is_empty() {
        "0.0.0.0"
    } else {
        host
    }
}

async fn health(
    axum::extract::State(state): axum::extract::State<HostState>,
) -> axum::Json<Health<'static>> {
    axum::Json(Health {
        status: "running",
        sites: state.config.sites.len(),
        app_pools: state.config.app_pools.len(),
    })
}

async fn config_snapshot(
    axum::extract::State(state): axum::extract::State<HostState>,
) -> axum::Json<Config> {
    axum::Json((*state.config).clone())
}

async fn shutdown_signal() {
    let ctrl_c = async {
        signal::ctrl_c()
            .await
            .expect("failed to install Ctrl+C handler");
    };

    #[cfg(unix)]
    let terminate = std::future::pending::<()>();

    #[cfg(windows)]
    let terminate = async {
        let mut shutdown =
            signal::windows::ctrl_shutdown().expect("failed to install shutdown handler");
        shutdown.recv().await;
    };

    tokio::select! {
        _ = ctrl_c => {},
        _ = terminate => {},
    }
}
