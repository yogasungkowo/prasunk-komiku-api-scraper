use scraper::Html;

use crate::{
    error::AppResult,
    models::{RankingData, RankingItem, RankingQuery},
    scraper::{BASE_URL, KomikuClient, absolutize_url, clean_text, extract_img_src, extract_slug, sel},
};

pub fn parse_rank_section(doc: &Html, container_id: &str) -> Vec<RankingItem> {
    let article_sel = sel(&format!("#{container_id} article.ls4"));
    let link_sel = sel(".ls4j h4 a");
    let img_sel = sel(".ls4v img");
    let rank_sel = sel(".ls4v .rank-num");
    let info_sel = sel(".ls4j .ls4s");
    let ch_sel = sel(".ls4j a.ls24");

    let mut items = Vec::new();

    for (idx, article) in doc.select(&article_sel).enumerate() {
        let Some(title_el) = article.select(&link_sel).next() else {
            continue;
        };
        let title = clean_text(title_el);
        let href = title_el.value().attr("href").unwrap_or("");
        let url = absolutize_url(href);
        let slug = extract_slug(&url);

        let rank = article
            .select(&rank_sel)
            .next()
            .and_then(|el| clean_text(el).parse::<u32>().ok())
            .unwrap_or((idx + 1) as u32);

        let thumbnail = article
            .select(&img_sel)
            .next()
            .map(extract_img_src)
            .unwrap_or_default();

        let info_raw = article
            .select(&info_sel)
            .next()
            .map(clean_text)
            .unwrap_or_default();

        let (genre, views) = split_genre_views(&info_raw);

        let (latest_chapter, latest_chapter_slug, latest_chapter_url) = article
            .select(&ch_sel)
            .next()
            .map(|el| {
                let ch_title = clean_text(el);
                let ch_url = absolutize_url(el.value().attr("href").unwrap_or(""));
                let ch_slug = extract_slug(&ch_url);
                (Some(ch_title), Some(ch_slug), Some(ch_url))
            })
            .unwrap_or((None, None, None));

        items.push(RankingItem {
            rank,
            title,
            slug,
            url,
            thumbnail,
            genre,
            views,
            info_raw,
            latest_chapter,
            latest_chapter_slug,
            latest_chapter_url,
        });
    }

    items
}

fn split_genre_views(raw: &str) -> (Option<String>, Option<String>) {
    // Format contoh: "Drama · 25,037 views" atau "Fantasi · 116,967 views"
    let parts: Vec<&str> = raw.split('·').map(str::trim).filter(|s| !s.is_empty()).collect();
    match parts.as_slice() {
        [g, v, ..] => (Some((*g).to_string()), Some((*v).to_string())),
        [single] => {
            if single.to_ascii_lowercase().contains("view") {
                (None, Some((*single).to_string()))
            } else {
                (Some((*single).to_string()), None)
            }
        }
        _ => (None, None),
    }
}

pub async fn scrape_ranking(client: &KomikuClient, query: &RankingQuery) -> AppResult<(String, RankingData)> {
    let url = format!("{BASE_URL}/p/ranking/");
    let html = client.fetch_html(&url).await?;
    let doc = Html::parse_document(&html);

    let periode = query
        .periode
        .as_deref()
        .map(|s| s.trim().to_ascii_lowercase())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "semua".to_string());

    let apply_limit = |mut list: Vec<RankingItem>| -> Vec<RankingItem> {
        if let Some(lim) = query.limit {
            list.truncate(lim);
        }
        list
    };

    let data = match periode.as_str() {
        "harian" | "daily" => RankingData {
            harian: Some(apply_limit(parse_rank_section(&doc, "rank-harian"))),
            mingguan: None,
            bulanan: None,
            total: None,
        },
        "mingguan" | "weekly" => RankingData {
            harian: None,
            mingguan: Some(apply_limit(parse_rank_section(&doc, "rank-mingguan"))),
            bulanan: None,
            total: None,
        },
        "bulanan" | "monthly" => RankingData {
            harian: None,
            mingguan: None,
            bulanan: Some(apply_limit(parse_rank_section(&doc, "rank-bulanan"))),
            total: None,
        },
        "total" | "all" => RankingData {
            harian: None,
            mingguan: None,
            bulanan: None,
            total: Some(apply_limit(parse_rank_section(&doc, "rank-total"))),
        },
        _ => RankingData {
            harian: Some(apply_limit(parse_rank_section(&doc, "rank-harian"))),
            mingguan: Some(apply_limit(parse_rank_section(&doc, "rank-mingguan"))),
            bulanan: Some(apply_limit(parse_rank_section(&doc, "rank-bulanan"))),
            total: Some(apply_limit(parse_rank_section(&doc, "rank-total"))),
        },
    };

    Ok((url, data))
}
