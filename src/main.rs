mod articles;
mod assets;
mod routes;
mod templates;
use axum::{
    Router,
    http::{HeaderValue, StatusCode, header},
    routing::get,
};
use std::{net::SocketAddr, sync::Arc};
use tokio::net::TcpListener;
use tower::ServiceBuilder;
use tower_http::{services::ServeDir, set_header::SetResponseHeaderLayer, trace::TraceLayer};

#[cfg(feature = "dev")]
use tower_livereload::LiveReloadLayer;

use crate::{articles::parse_article, routes::AppState};

const ARTICLE_SOURCE: &str = include_str!("../content/articles/faster-by-default.md");

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt()
        .with_env_filter(tracing_subscriber::EnvFilter::from_default_env())
        .init();

    let article = parse_article("faster-by-default", ARTICLE_SOURCE)
        .expect("embedded article must have valid frontmatter");
    let state = Arc::new(AppState { article });

    let static_files = ServeDir::new("src/static");
    #[cfg(feature = "dev")]
    let static_files = ServiceBuilder::new()
        .layer(SetResponseHeaderLayer::overriding(
            header::CACHE_CONTROL,
            HeaderValue::from_static("no-store"),
        ))
        .service(static_files);
    #[cfg(not(feature = "dev"))]
    let static_files = ServiceBuilder::new()
        .layer(SetResponseHeaderLayer::appending(
            header::VARY,
            HeaderValue::from_static("accept-encoding"),
        ))
        .service(static_files.precompressed_br());

    let app = Router::new()
        .route("/", get(routes::home))
        .route("/work", get(routes::work))
        .route("/articles", get(routes::articles))
        .route("/articles/{slug}", get(routes::article_page))
        .route("/health", get(|| async { StatusCode::OK }))
        .fallback(routes::not_found)
        .nest_service("/static", static_files)
        .layer(TraceLayer::new_for_http())
        .with_state(state);

    #[cfg(feature = "dev")]
    let app = app.layer(LiveReloadLayer::new());

    let port = std::env::var("PORT")
        .ok()
        .and_then(|port| port.parse().ok())
        .unwrap_or(3000);
    let address = SocketAddr::from(([0, 0, 0, 0], port));
    let listener = TcpListener::bind(address)
        .await
        .expect("local port 3000 must be available");
    tracing::info!(%address, "listening");
    axum::serve(listener, app)
        .with_graceful_shutdown(shutdown_signal())
        .await
        .expect("server failed");
}

async fn shutdown_signal() {
    let ctrl_c = async {
        tokio::signal::ctrl_c()
            .await
            .expect("failed to install Ctrl+C handler");
    };

    #[cfg(unix)]
    let terminate = async {
        tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate())
            .expect("failed to install SIGTERM handler")
            .recv()
            .await;
    };

    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();

    tokio::select! {
        _ = ctrl_c => {},
        _ = terminate => {},
    }

    tracing::info!("shutdown signal received");
}
