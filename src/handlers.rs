use axum::{
    Json,
    extract::{Path, Query, State},
};
use serde_json::{Value, json};

use crate::{
    error::{AppError, AppResult},
    models::{
        ApiResponse, BerandaData, ChapterDetailData, ComicDetailData, DaftarGenreData,
        DaftarKomikData, DaftarKomikQuery, GenreQuery, PustakaData, PustakaItem, PustakaQuery,
        RankingData, RankingQuery, SearchQuery, TrendingData, TrendingQuery,
    },
    scraper::{
        KomikuClient,
        daftar::{scrape_daftar_genre, scrape_daftar_komik},
        detail::{scrape_chapter_detail, scrape_comic_detail},
        home::scrape_beranda,
        pustaka::{scrape_pustaka, scrape_search},
        ranking::scrape_ranking,
        trending::scrape_trending,
    },
};

pub async fn index() -> Json<Value> {
    Json(json!({
        "status": true,
        "name": "Komiku.org Rust API Scraper",
        "version": env!("CARGO_PKG_VERSION"),
        "endpoints": {
            "beranda": "GET /api/beranda",
            "pustaka": "GET /api/pustaka?orderby=modified&statusmanga=&tipe=&genre=&genre2=&page=1",
            "terbaru": "GET /api/terbaru?page=1",
            "baru": "GET /api/baru?page=1",
            "peringkat": "GET /api/peringkat?periode=semua&limit=20",
            "trending": "GET /api/trending?limit=40&offset=0",
            "daftar_komik": "GET /api/daftar-komik?huruf=&halaman=1",
            "daftar_genre": "GET /api/daftar-genre?q=",
            "manga": "GET /api/manga?orderby=modified&statusmanga=&genre=&genre2=&page=1",
            "manhwa": "GET /api/manhwa?orderby=modified&statusmanga=&genre=&genre2=&page=1",
            "manhua": "GET /api/manhua?orderby=modified&statusmanga=&genre=&genre2=&page=1",
            "search": "GET /api/search?q=one+piece",
            "detail_komik": "GET /api/komik/{slug}",
            "baca_chapter": "GET /api/chapter/{slug}"
        }
    }))
}

pub async fn get_beranda(
    State(client): State<KomikuClient>,
) -> AppResult<Json<ApiResponse<BerandaData>>> {
    let (source, data) = scrape_beranda(&client).await?;
    Ok(Json(ApiResponse::ok(source, data)))
}

pub async fn get_pustaka(
    State(client): State<KomikuClient>,
    Query(query): Query<PustakaQuery>,
) -> AppResult<Json<ApiResponse<PustakaData>>> {
    let (source, data) = scrape_pustaka(&client, &query).await?;
    Ok(Json(ApiResponse::ok(source, data)))
}

pub async fn get_terbaru(
    State(client): State<KomikuClient>,
    Query(mut query): Query<PustakaQuery>,
) -> AppResult<Json<ApiResponse<PustakaData>>> {
    if query.orderby.as_deref().unwrap_or("").trim().is_empty() {
        query.orderby = Some("modified".to_string());
    }
    let (source, data) = scrape_pustaka(&client, &query).await?;
    Ok(Json(ApiResponse::ok(source, data)))
}

pub async fn get_baru(
    State(client): State<KomikuClient>,
    Query(mut query): Query<PustakaQuery>,
) -> AppResult<Json<ApiResponse<PustakaData>>> {
    query.orderby = Some("date".to_string());
    let (source, data) = scrape_pustaka(&client, &query).await?;
    Ok(Json(ApiResponse::ok(source, data)))
}

pub async fn get_manga(
    State(client): State<KomikuClient>,
    Query(mut query): Query<PustakaQuery>,
) -> AppResult<Json<ApiResponse<PustakaData>>> {
    query.tipe = Some("manga".to_string());
    let (source, data) = scrape_pustaka(&client, &query).await?;
    Ok(Json(ApiResponse::ok(source, data)))
}

pub async fn get_manhwa(
    State(client): State<KomikuClient>,
    Query(mut query): Query<PustakaQuery>,
) -> AppResult<Json<ApiResponse<PustakaData>>> {
    query.tipe = Some("manhwa".to_string());
    let (source, data) = scrape_pustaka(&client, &query).await?;
    Ok(Json(ApiResponse::ok(source, data)))
}

pub async fn get_manhua(
    State(client): State<KomikuClient>,
    Query(mut query): Query<PustakaQuery>,
) -> AppResult<Json<ApiResponse<PustakaData>>> {
    query.tipe = Some("manhua".to_string());
    let (source, data) = scrape_pustaka(&client, &query).await?;
    Ok(Json(ApiResponse::ok(source, data)))
}

pub async fn get_peringkat(
    State(client): State<KomikuClient>,
    Query(query): Query<RankingQuery>,
) -> AppResult<Json<ApiResponse<RankingData>>> {
    let (source, data) = scrape_ranking(&client, &query).await?;
    Ok(Json(ApiResponse::ok(source, data)))
}

pub async fn get_trending(
    State(client): State<KomikuClient>,
    Query(query): Query<TrendingQuery>,
) -> AppResult<Json<ApiResponse<TrendingData>>> {
    let (source, data) = scrape_trending(&client, &query).await?;
    Ok(Json(ApiResponse::ok(source, data)))
}

pub async fn get_daftar_komik(
    State(client): State<KomikuClient>,
    Query(query): Query<DaftarKomikQuery>,
) -> AppResult<Json<ApiResponse<DaftarKomikData>>> {
    let (source, data) = scrape_daftar_komik(&client, &query).await?;
    Ok(Json(ApiResponse::ok(source, data)))
}

pub async fn get_daftar_genre(
    State(client): State<KomikuClient>,
    Query(query): Query<GenreQuery>,
) -> AppResult<Json<ApiResponse<DaftarGenreData>>> {
    let (source, data) = scrape_daftar_genre(&client, &query).await?;
    Ok(Json(ApiResponse::ok(source, data)))
}

pub async fn get_search(
    State(client): State<KomikuClient>,
    Query(query): Query<SearchQuery>,
) -> AppResult<Json<ApiResponse<Vec<PustakaItem>>>> {
    let keyword = query
        .q
        .as_deref()
        .or(query.s.as_deref())
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .ok_or_else(|| AppError::BadRequest("Parameter pencarian `q` wajib diisi".into()))?;

    let (source, items) = scrape_search(&client, keyword).await?;
    Ok(Json(ApiResponse::ok(source, items)))
}

pub async fn get_comic_detail(
    State(client): State<KomikuClient>,
    Path(slug): Path<String>,
) -> AppResult<Json<ApiResponse<ComicDetailData>>> {
    let (source, data) = scrape_comic_detail(&client, &slug).await?;
    Ok(Json(ApiResponse::ok(source, data)))
}

pub async fn get_chapter_detail(
    State(client): State<KomikuClient>,
    Path(slug): Path<String>,
) -> AppResult<Json<ApiResponse<ChapterDetailData>>> {
    let (source, data) = scrape_chapter_detail(&client, &slug).await?;
    Ok(Json(ApiResponse::ok(source, data)))
}
