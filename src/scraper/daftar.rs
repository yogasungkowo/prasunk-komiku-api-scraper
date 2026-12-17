use scraper::Html;
use url::Url;

use crate::{
    error::{AppError, AppResult},
    models::{
        DaftarGenreData, DaftarKomikData, DaftarKomikItem, DaftarKomikQuery, GenreItem, GenreQuery,
        HurufCount,
    },
    scraper::{
        BASE_URL, KomikuClient, absolutize_url, clean_text, extract_img_src, extract_slug,
        parse_human_u32, sel,
    },
};

pub async fn scrape_daftar_komik(
    client: &KomikuClient,
    query: &DaftarKomikQuery,
) -> AppResult<(String, DaftarKomikData)> {
    let halaman = query.halaman.unwrap_or(1).max(1);
    let mut target_url = Url::parse(&format!("{BASE_URL}/daftar-komik/"))
        .map_err(|e| AppError::Parse(format!("URL tidak valid: {e}")))?;

    {
        let mut pairs = target_url.query_pairs_mut();
        if let Some(huruf) = query.huruf.as_deref().filter(|s| !s.trim().is_empty()) {
            pairs.append_pair("huruf", huruf.trim());
        }
        if halaman > 1 {
            pairs.append_pair("halaman", &halaman.to_string());
        }
    }

    let html = client.fetch_html(target_url.as_str()).await?;
    let doc = Html::parse_document(&html);

    let card_sel = sel("#manga-list article.manga-card");
    let link_sel = sel("h4 a");
    let img_sel = sel("img");
    let meta_sel = sel("p.meta");

    let mut items = Vec::new();
    for card in doc.select(&card_sel) {
        let Some(title_el) = card.select(&link_sel).next() else {
            continue;
        };
        let title = clean_text(title_el);
        let url = absolutize_url(title_el.value().attr("href").unwrap_or(""));
        let slug = extract_slug(&url);
        let thumbnail = card
            .select(&img_sel)
            .next()
            .map(extract_img_src)
            .unwrap_or_default();

        let (tipe, genre, status) = card
            .select(&meta_sel)
            .next()
            .map(|m| parse_daftar_meta(&clean_text(m)))
            .unwrap_or((None, None, None));

        items.push(DaftarKomikItem {
            title,
            slug,
            url,
            thumbnail,
            tipe,
            genre,
            status,
        });
    }

    // Parse info total komik & total halaman dari .page-info
    let page_info_sel = sel("#manga-list .page-info");
    let mut total_komik_text = None;
    let mut total_halaman: u32 = 1;

    for info in doc.select(&page_info_sel) {
        let text = clean_text(info);
        if text.to_ascii_lowercase().contains("komik") {
            total_komik_text = Some(text);
        } else if text.to_ascii_lowercase().contains("dari") {
            // Format: "Halaman 1 dari 166"
            if let Some(after) = text.rsplit("dari").next() {
                let parsed = parse_human_u32(after);
                if parsed > 0 {
                    total_halaman = parsed;
                }
            }
        }
    }

    // Parse navigasi huruf
    let huruf_nav_sel = sel("nav a[href*='huruf=']");
    let count_sel = sel("span.count");
    let mut huruf_tersedia = Vec::new();
    for a in doc.select(&huruf_nav_sel) {
        let count_text = a
            .select(&count_sel)
            .next()
            .map(clean_text)
            .unwrap_or_default();
        let count = parse_human_u32(&count_text);
        let full = clean_text(a);
        let huruf = if !count_text.is_empty() {
            full.strip_suffix(&count_text)
                .unwrap_or(&full)
                .trim()
                .to_string()
        } else {
            full
        };
        if !huruf.is_empty() {
            huruf_tersedia.push(HurufCount { huruf, count });
        }
    }

    let data = DaftarKomikData {
        huruf: query.huruf.clone().filter(|s| !s.trim().is_empty()),
        halaman,
        total_halaman,
        total_komik_text,
        total_items: items.len(),
        items,
        huruf_tersedia,
    };

    Ok((target_url.to_string(), data))
}

fn parse_daftar_meta(raw: &str) -> (Option<String>, Option<String>, Option<String>) {
    // Contoh: "Manhwa • Drama Status: Ongoing"
    let (left, status) = if let Some(idx) = raw.find("Status:") {
        let l = raw[..idx].trim();
        let s = raw[idx + "Status:".len()..].trim();
        (l, if s.is_empty() { None } else { Some(s.to_string()) })
    } else {
        (raw.trim(), None)
    };

    let parts: Vec<&str> = left
        .split('•')
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .collect();

    match parts.as_slice() {
        [t, g, ..] => (Some((*t).to_string()), Some((*g).to_string()), status),
        [t] => (Some((*t).to_string()), None, status),
        _ => (None, None, status),
    }
}

pub async fn scrape_daftar_genre(
    client: &KomikuClient,
    query: &GenreQuery,
) -> AppResult<(String, DaftarGenreData)> {
    let url = format!("{BASE_URL}/p/daftar-genre/");
    let html = client.fetch_html(&url).await?;
    let doc = Html::parse_document(&html);

    let summary = doc
        .select(&sel("#Daftar_Genre .gnr-info p"))
        .next()
        .map(clean_text);

    let sec_sel = sel("#Daftar_Genre div.gnr-sec");
    let group_sel = sel("h3");
    let item_sel = sel("a.gnr");
    let name_sel = sel("b");
    let count_sel = sel("i");

    let filter_q = query
        .q
        .as_deref()
        .map(|s| s.trim().to_ascii_lowercase())
        .filter(|s| !s.is_empty());

    let mut genres = Vec::new();

    for sec in doc.select(&sec_sel) {
        let group = sec
            .select(&group_sel)
            .next()
            .map(clean_text)
            .unwrap_or_default();

        for a in sec.select(&item_sel) {
            let name = a
                .select(&name_sel)
                .next()
                .map(clean_text)
                .unwrap_or_default();
            if name.is_empty() {
                continue;
            }
            if let Some(ref q) = filter_q
                && !name.to_ascii_lowercase().contains(q)
            {
                continue;
            }

            let href = a.value().attr("href").unwrap_or("");
            let genre_url = absolutize_url(href);
            let slug = extract_slug(&genre_url);
            let count = a
                .select(&count_sel)
                .next()
                .map(|el| parse_human_u32(&clean_text(el)))
                .unwrap_or(0);

            genres.push(GenreItem {
                name,
                slug,
                count,
                group: group.clone(),
                url: genre_url,
            });
        }
    }

    let data = DaftarGenreData {
        total_genre: genres.len(),
        summary,
        genres,
    };

    Ok((url, data))
}
