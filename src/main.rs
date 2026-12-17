mod error;
mod handlers;
mod models;
mod scraper;

use std::net::SocketAddr;

use axum::{Router, routing::get};
use tower_http::{cors::CorsLayer, trace::TraceLayer};
use tracing_subscriber::{EnvFilter, layer::SubscriberExt, util::SubscriberInitExt};

use crate::scraper::KomikuClient;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let _ = dotenvy::dotenv();

    tracing_subscriber::registry()
        .with(
            EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "prasunk_komiku_api_scraper=info,tower_http=info".into()),
        )
        .with(tracing_subscriber::fmt::layer())
        .init();

    let client = KomikuClient::new()?;

    let app = Router::new()
        .route("/", get(handlers::index))
        .route("/api/beranda", get(handlers::get_beranda))
        .route("/api/pustaka", get(handlers::get_pustaka))
        .route("/api/terbaru", get(handlers::get_terbaru))
        .route("/api/baru", get(handlers::get_baru))
        .route("/api/peringkat", get(handlers::get_peringkat))
        .route("/api/trending", get(handlers::get_trending))
        .route("/api/daftar-komik", get(handlers::get_daftar_komik))
        .route("/api/daftar-genre", get(handlers::get_daftar_genre))
        .route("/api/manga", get(handlers::get_manga))
        .route("/api/manhwa", get(handlers::get_manhwa))
        .route("/api/manhua", get(handlers::get_manhua))
        .route("/api/search", get(handlers::get_search))
        .route("/api/komik/{slug}", get(handlers::get_comic_detail))
        .route("/api/chapter/{slug}", get(handlers::get_chapter_detail))
        .with_state(client)
        .layer(CorsLayer::permissive())
        .layer(TraceLayer::new_for_http());

    let host = std::env::var("HOST").unwrap_or_else(|_| "127.0.0.1".to_string());
    let port: u16 = std::env::var("PORT")
        .ok()
        .and_then(|p| p.parse().ok())
        .unwrap_or(3000);

    let addr: SocketAddr = format!("{host}:{port}").parse()?;
    tracing::info!("Komiku API Scraper berjalan di http://{addr}");

    let listener = tokio::net::TcpListener::bind(addr).await?;
    axum::serve(listener, app).await?;

    Ok(())
}
