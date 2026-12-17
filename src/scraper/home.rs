use scraper::Html;

use crate::{
    error::AppResult,
    models::{BerandaData, HomeComicItem},
    scraper::{
        BASE_URL, KomikuClient, absolutize_url, clean_text, extract_img_src, extract_slug,
        ranking::parse_rank_section, sel, tipe_from_flag_src,
    },
};

fn parse_ls2_section(doc: &Html, section_selector: &str) -> Vec<HomeComicItem> {
    let article_sel = sel(&format!("{section_selector} article.ls2"));
    let link_sel = sel(".ls2j h3 a");
    let img_sel = sel(".ls2v > a img");
    let flag_sel = sel(".ls2v img.flag");
    let info_sel = sel(".ls2j .ls2t");
    let ch_sel = sel(".ls2j a.ls2l");

    let mut items = Vec::new();

    for article in doc.select(&article_sel) {
        let Some(title_el) = article.select(&link_sel).next() else {
            continue;
        };
        let title = clean_text(title_el);
        let url = absolutize_url(title_el.value().attr("href").unwrap_or(""));
        let slug = extract_slug(&url);

        let thumbnail = article
            .select(&img_sel)
            .next()
            .map(extract_img_src)
            .unwrap_or_default();

        let tipe = article
            .value()
            .attr("data-tipe")
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(ToOwned::to_owned)
            .or_else(|| {
                article
                    .select(&flag_sel)
                    .next()
                    .and_then(|f| f.value().attr("src"))
                    .and_then(tipe_from_flag_src)
            });

        let info_raw = article
            .select(&info_sel)
            .next()
            .map(clean_text)
            .unwrap_or_default();

        let (genre, updated_at) = split_genre_time(&info_raw);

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

        items.push(HomeComicItem {
            title,
            slug,
            url,
            thumbnail,
            tipe,
            genre,
            updated_at,
            info_raw,
            latest_chapter,
            latest_chapter_slug,
            latest_chapter_url,
        });
    }

    items
}

fn split_genre_time(raw: &str) -> (Option<String>, Option<String>) {
    // Format contoh: "Isekai · 5 menit lalu" atau hanya "Komedi"
    let parts: Vec<&str> = raw.split('·').map(str::trim).filter(|s| !s.is_empty()).collect();
    match parts.as_slice() {
        [g, t, ..] => (Some((*g).to_string()), Some((*t).to_string())),
        [g] => (Some((*g).to_string()), None),
        _ => (None, None),
    }
}

pub async fn scrape_beranda(client: &KomikuClient) -> AppResult<(String, BerandaData)> {
    let url = format!("{BASE_URL}/");
    let html = client.fetch_html(&url).await?;
    let doc = Html::parse_document(&html);

    let data = BerandaData {
        peringkat_harian: parse_rank_section(&doc, "rank-harian"),
        peringkat_mingguan: parse_rank_section(&doc, "rank-mingguan"),
        terbaru: parse_ls2_section(&doc, "#Terbaru"),
        baru_ditambahkan: parse_ls2_section(&doc, "#Baru_Ditambahkan"),
    };

    Ok((url, data))
}
