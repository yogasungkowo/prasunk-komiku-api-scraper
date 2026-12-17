use serde::Deserialize;

use crate::{
    error::AppResult,
    models::{TrendingData, TrendingItem, TrendingQuery, TrendingViews},
    scraper::{ANALYTICS_BASE_URL, BASE_URL, KomikuClient},
};

#[derive(Debug, Deserialize)]
struct AnalyticsResponse {
    #[serde(default)]
    period: String,
    #[serde(default)]
    total: u64,
    #[serde(default)]
    limit: u32,
    #[serde(default)]
    offset: u32,
    #[serde(default)]
    items: Vec<AnalyticsItem>,
}

#[derive(Debug, Deserialize)]
struct AnalyticsItem {
    #[serde(default)]
    rank: u32,
    #[serde(rename = "idSeries", default)]
    id_series: u64,
    #[serde(default)]
    title: String,
    #[serde(rename = "type")]
    tipe: Option<String>,
    #[serde(default)]
    genres: Vec<String>,
    #[serde(rename = "publicationStatus")]
    publication_status: Option<String>,
    #[serde(default)]
    thumbnail: String,
    #[serde(rename = "activeUsers", default)]
    active_users: u64,
    views: Option<AnalyticsViews>,
}

#[derive(Debug, Deserialize)]
struct AnalyticsViews {
    #[serde(default)]
    daily: u64,
    #[serde(default)]
    weekly: u64,
    #[serde(default)]
    monthly: u64,
    #[serde(default)]
    total: u64,
}

fn infer_slug_from_thumbnail(thumbnail: &str) -> Option<String> {
    // Contoh: https://thumbnail.komiku.to/uploads/manga/ao-ashi/manga_thumbnail-Ao-Ashi-Cover.jpg
    let marker = "/uploads/manga/";
    let idx = thumbnail.find(marker)?;
    let rest = &thumbnail[idx + marker.len()..];
    let slug = rest.split('/').next()?.trim();
    if slug.is_empty() {
        None
    } else {
        Some(slug.to_string())
    }
}

pub async fn scrape_trending(
    client: &KomikuClient,
    query: &TrendingQuery,
) -> AppResult<(String, TrendingData)> {
    let limit = query.limit.unwrap_or(40).clamp(1, 100);
    let offset = query.offset.unwrap_or(0);

    let analytics_url = format!(
        "{ANALYTICS_BASE_URL}/api/popular/active/?format=json&limit={limit}&offset={offset}"
    );
    let resp: AnalyticsResponse = client.fetch_json(&analytics_url).await?;

    let items = resp
        .items
        .into_iter()
        .map(|it| {
            let slug = infer_slug_from_thumbnail(&it.thumbnail);
            let url = match &slug {
                Some(s) => format!("{BASE_URL}/manga/{s}/"),
                None => format!("{BASE_URL}/p/redirect?idSeries={}", it.id_series),
            };
            TrendingItem {
                rank: it.rank,
                id_series: it.id_series,
                title: it.title,
                slug,
                url,
                tipe: it.tipe,
                genres: it.genres,
                publication_status: it.publication_status,
                thumbnail: it.thumbnail,
                active_users: it.active_users,
                views: it.views.map(|v| TrendingViews {
                    daily: v.daily,
                    weekly: v.weekly,
                    monthly: v.monthly,
                    total: v.total,
                }),
            }
        })
        .collect();

    let data = TrendingData {
        period: if resp.period.is_empty() {
            "active".to_string()
        } else {
            resp.period
        },
        total: resp.total,
        limit: if resp.limit == 0 { limit } else { resp.limit },
        offset: resp.offset,
        items,
    };

    Ok((format!("{BASE_URL}/p/trending/"), data))
}
