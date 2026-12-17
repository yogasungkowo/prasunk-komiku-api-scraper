use scraper::Html;
use url::Url;

use crate::{
    error::{AppError, AppResult},
    models::{PustakaData, PustakaFiltersEcho, PustakaItem, PustakaQuery},
    scraper::{
        API_BASE_URL, BASE_URL, KomikuClient, absolutize_url, clean_text, extract_img_src,
        extract_slug, sel,
    },
};

/// Scrape daftar komik dari Perpustakaan Komiku (`https://api.komiku.org/manga/...`
/// yang merupakan sumber HTMX dari `https://komiku.org/pustaka/`).
pub async fn scrape_pustaka(
    client: &KomikuClient,
    query: &PustakaQuery,
) -> AppResult<(String, PustakaData)> {
    let page = query.page.unwrap_or(1).max(1);

    let base_path = if page > 1 {
        format!("{API_BASE_URL}/manga/page/{page}/")
    } else {
        format!("{API_BASE_URL}/manga/")
    };

    let mut api_url = Url::parse(&base_path)
        .map_err(|e| AppError::Parse(format!("URL tidak valid: {e}")))?;
    let mut public_url = Url::parse(&format!("{BASE_URL}/pustaka/"))
        .map_err(|e| AppError::Parse(format!("URL tidak valid: {e}")))?;

    {
        let mut api_pairs = api_url.query_pairs_mut();
        let mut pub_pairs = public_url.query_pairs_mut();

        if let Some(orderby) = query.orderby.as_deref().filter(|s| !s.trim().is_empty()) {
            api_pairs.append_pair("orderby", orderby);
            pub_pairs.append_pair("orderby", orderby);
        }
        if let Some(status) = query.effective_status() {
            api_pairs.append_pair("statusmanga", status);
            pub_pairs.append_pair("statusmanga", status);
        }
        if let Some(tipe) = query.tipe.as_deref().filter(|s| !s.trim().is_empty()) {
            api_pairs.append_pair("tipe", tipe);
            pub_pairs.append_pair("tipe", tipe);
        }
        if let Some(genre) = query.genre.as_deref().filter(|s| !s.trim().is_empty()) {
            api_pairs.append_pair("genre", genre);
            pub_pairs.append_pair("genre", genre);
        }
        if let Some(genre2) = query.genre2.as_deref().filter(|s| !s.trim().is_empty()) {
            api_pairs.append_pair("genre2", genre2);
            pub_pairs.append_pair("genre2", genre2);
        }
    }

    let html = client.fetch_html(api_url.as_str()).await?;
    let (items, has_next_page) = parse_bge_cards(&html);

    let data = PustakaData {
        page,
        has_next_page,
        next_page: if has_next_page { Some(page + 1) } else { None },
        total_items: items.len(),
        filters: PustakaFiltersEcho {
            orderby: query.orderby.clone().filter(|s| !s.trim().is_empty()),
            statusmanga: query.effective_status().map(ToOwned::to_owned),
            tipe: query.tipe.clone().filter(|s| !s.trim().is_empty()),
            genre: query.genre.clone().filter(|s| !s.trim().is_empty()),
            genre2: query.genre2.clone().filter(|s| !s.trim().is_empty()),
        },
        items,
    };

    Ok((public_url.to_string(), data))
}

/// Scrape pencarian komik via `https://api.komiku.org/?post_type=manga&s=...`
pub async fn scrape_search(
    client: &KomikuClient,
    keyword: &str,
) -> AppResult<(String, Vec<PustakaItem>)> {
    let mut api_url = Url::parse(&format!("{API_BASE_URL}/"))
        .map_err(|e| AppError::Parse(format!("URL tidak valid: {e}")))?;
    api_url
        .query_pairs_mut()
        .append_pair("post_type", "manga")
        .append_pair("s", keyword);

    let html = client.fetch_html(api_url.as_str()).await?;
    let (items, _) = parse_bge_cards(&html);
    Ok((api_url.to_string(), items))
}

/// Parse elemen `.bge` yang digunakan di Pustaka dan Search.
pub fn parse_bge_cards(html: &str) -> (Vec<PustakaItem>, bool) {
    let doc = Html::parse_fragment(html);

    let card_sel = sel("div.bge");
    let link_sel = sel(".kan > a");
    let title_sel = sel(".kan h3");
    let img_sel = sel(".bgei img");
    let tipe_sel = sel(".bgei .tpe1_inf b");
    let tpe_inf_sel = sel(".bgei .tpe1_inf");
    let up_sel = sel(".bgei .up");
    let status_info_sel = sel(".kan .judul2");
    let desc_sel = sel(".kan p");
    let new1_sel = sel(".kan .new1 a");
    let hx_next_sel = sel("span[hx-get]");

    let mut items = Vec::new();

    for card in doc.select(&card_sel) {
        let Some(title_el) = card.select(&title_sel).next() else {
            continue;
        };
        let title = clean_text(title_el);
        if title.is_empty() {
            continue;
        }

        let href = card
            .select(&link_sel)
            .next()
            .and_then(|a| a.value().attr("href"))
            .unwrap_or("");
        let url = absolutize_url(href);
        let slug = extract_slug(&url);

        let thumbnail = card
            .select(&img_sel)
            .next()
            .map(extract_img_src)
            .unwrap_or_default();

        let tipe = card
            .select(&tipe_sel)
            .next()
            .map(clean_text)
            .filter(|s| !s.is_empty());

        let genre = card.select(&tpe_inf_sel).next().map(|el| {
            let full = clean_text(el);
            if let Some(ref t) = tipe {
                full.strip_prefix(t.as_str())
                    .unwrap_or(&full)
                    .trim()
                    .to_string()
            } else {
                full
            }
        }).filter(|s| !s.is_empty());

        let update_badge = card
            .select(&up_sel)
            .next()
            .map(clean_text)
            .filter(|s| !s.is_empty());

        let status_info = card
            .select(&status_info_sel)
            .next()
            .map(clean_text)
            .filter(|s| !s.is_empty());

        let description = card
            .select(&desc_sel)
            .next()
            .map(clean_text)
            .filter(|s| !s.is_empty());

        let mut first_chapter = None;
        let mut first_chapter_slug = None;
        let mut first_chapter_url = None;
        let mut latest_chapter = None;
        let mut latest_chapter_slug = None;
        let mut latest_chapter_url = None;

        for a in card.select(&new1_sel) {
            let text = clean_text(a);
            let ch_url = absolutize_url(a.value().attr("href").unwrap_or(""));
            let ch_slug = extract_slug(&ch_url);

            if text.to_ascii_lowercase().starts_with("awal:") {
                let label = text[5..].trim().to_string();
                first_chapter = Some(label);
                first_chapter_slug = Some(ch_slug);
                first_chapter_url = Some(ch_url);
            } else if text.to_ascii_lowercase().starts_with("terbaru:") {
                let label = text[8..].trim().to_string();
                latest_chapter = Some(label);
                latest_chapter_slug = Some(ch_slug);
                latest_chapter_url = Some(ch_url);
            }
        }

        items.push(PustakaItem {
            title,
            slug,
            url,
            thumbnail,
            tipe,
            genre,
            status_info,
            update_badge,
            description,
            first_chapter,
            first_chapter_slug,
            first_chapter_url,
            latest_chapter,
            latest_chapter_slug,
            latest_chapter_url,
        });
    }

    let has_next_page = doc.select(&hx_next_sel).any(|el| {
        el.value()
            .attr("hx-get")
            .map(|v| v.contains("/page/"))
            .unwrap_or(false)
    });

    (items, has_next_page)
}
