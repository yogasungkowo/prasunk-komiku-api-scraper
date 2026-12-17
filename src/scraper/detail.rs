use scraper::Html;

use crate::{
    error::{AppError, AppResult},
    models::{ChapterDetailData, ChapterImage, ChapterSummary, ComicDetailData},
    scraper::{BASE_URL, KomikuClient, absolutize_url, clean_text, extract_img_src, extract_slug, sel},
};

pub async fn scrape_comic_detail(
    client: &KomikuClient,
    slug: &str,
) -> AppResult<(String, ComicDetailData)> {
    let clean_slug = slug.trim().trim_matches('/');
    if clean_slug.is_empty() {
        return Err(AppError::BadRequest("Slug komik tidak boleh kosong".into()));
    }

    let url = format!("{BASE_URL}/manga/{clean_slug}/");
    let html = client.fetch_html(&url).await?;
    let doc = Html::parse_document(&html);

    let thumbnail = doc
        .select(&sel("#Informasi .ims img"))
        .next()
        .map(extract_img_src)
        .unwrap_or_default();

    let mut title = String::new();
    let mut alt_title = None;
    let mut tipe = None;
    let mut tema = None;
    let mut author = None;
    let mut status = None;
    let mut reading_direction = None;

    for row in doc.select(&sel("table.inftable tr")) {
        let cells: Vec<_> = row.select(&sel("td")).collect();
        if cells.len() < 2 {
            continue;
        }
        let key = clean_text(cells[0]).to_ascii_lowercase();
        let val = clean_text(cells[1]);
        if val.is_empty() {
            continue;
        }
        if key.starts_with("judul alternatif") {
            alt_title = Some(val);
        } else if key.starts_with("judul") {
            title = val;
        } else if key.starts_with("tipe") || key.starts_with("jenis komik") {
            tipe = Some(val);
        } else if key.starts_with("tema") || key.starts_with("konsep cerita") {
            tema = Some(val);
        } else if key.starts_with("author") || key.starts_with("pengarang") {
            author = Some(val);
        } else if key.starts_with("status") {
            status = Some(val);
        } else if key.starts_with("cara baca") {
            reading_direction = Some(val);
        }
    }

    if title.is_empty() {
        title = doc
            .select(&sel("#Judul h1, h1"))
            .next()
            .map(clean_text)
            .unwrap_or_else(|| clean_slug.to_string());
    }

    let genres: Vec<String> = doc
        .select(&sel("ul.genre li.genre a, ul.genre li a"))
        .map(clean_text)
        .filter(|s| !s.is_empty())
        .collect();

    let synopsis = doc
        .select(&sel("#Judul p.desc, #Sinopsis p, p.desc"))
        .next()
        .map(clean_text)
        .filter(|s| !s.is_empty());

    let mut first_chapter = None;
    let mut first_chapter_slug = None;
    let mut latest_chapter = None;
    let mut latest_chapter_slug = None;

    for a in doc.select(&sel("#Informasi .new1 a")) {
        let txt = clean_text(a);
        let ch_url = absolutize_url(a.value().attr("href").unwrap_or(""));
        let ch_slug = extract_slug(&ch_url);
        if txt.to_ascii_lowercase().starts_with("awal:") {
            first_chapter = Some(txt[5..].trim().to_string());
            first_chapter_slug = Some(ch_slug);
        } else if txt.to_ascii_lowercase().starts_with("terbaru:") {
            latest_chapter = Some(txt[8..].trim().to_string());
            latest_chapter_slug = Some(ch_slug);
        }
    }

    let mut chapters = Vec::new();
    let link_sel = sel("td.judulseries a");
    let date_sel = sel("td.tanggalseries");

    for row in doc.select(&sel("#Daftar_Chapter tr, #daftarChapter tr")) {
        let Some(a) = row.select(&link_sel).next() else {
            continue;
        };
        let ch_title = clean_text(a);
        let ch_url = absolutize_url(a.value().attr("href").unwrap_or(""));
        let ch_slug = extract_slug(&ch_url);
        let release_date = row
            .select(&date_sel)
            .next()
            .map(clean_text)
            .filter(|s| !s.is_empty());

        chapters.push(ChapterSummary {
            title: ch_title,
            slug: ch_slug,
            url: ch_url,
            release_date,
        });
    }

    let data = ComicDetailData {
        title,
        alt_title,
        slug: clean_slug.to_string(),
        url: url.clone(),
        thumbnail,
        tipe,
        tema,
        author,
        status,
        reading_direction,
        genres,
        synopsis,
        first_chapter,
        first_chapter_slug,
        latest_chapter,
        latest_chapter_slug,
        total_chapters: chapters.len(),
        chapters,
    };

    Ok((url, data))
}

pub async fn scrape_chapter_detail(
    client: &KomikuClient,
    slug: &str,
) -> AppResult<(String, ChapterDetailData)> {
    let clean_slug = slug.trim().trim_matches('/');
    if clean_slug.is_empty() {
        return Err(AppError::BadRequest("Slug chapter tidak boleh kosong".into()));
    }

    let url = format!("{BASE_URL}/{clean_slug}/");
    let html = client.fetch_html(&url).await?;
    let doc = Html::parse_document(&html);

    let title = doc
        .select(&sel("#Judul h1, h1"))
        .next()
        .map(clean_text)
        .unwrap_or_else(|| clean_slug.to_string());

    let mut images = Vec::new();
    for img in doc.select(&sel("#Baca_Komik img.ww, #Baca_Komik img[data-src]")) {
        let img_url = extract_img_src(img);
        if img_url.is_empty() || img_url.contains("opening.webp") {
            continue;
        }
        let alt = img
            .value()
            .attr("alt")
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty());
        images.push(ChapterImage {
            index: images.len() + 1,
            url: img_url,
            alt,
        });
    }

    let prev_el = doc.select(&sel("a[aria-label='Prev'], .nxpr a.rl")).next();
    let prev_chapter_url = prev_el
        .and_then(|a| a.value().attr("href"))
        .map(absolutize_url);
    let prev_chapter_slug = prev_chapter_url.as_deref().map(extract_slug);

    let next_el = doc.select(&sel("a[aria-label='Next'], .nxpr a.rr")).next();
    let next_chapter_url = next_el
        .and_then(|a| a.value().attr("href"))
        .map(absolutize_url);
    let next_chapter_slug = next_chapter_url.as_deref().map(extract_slug);

    let comic_el = doc.select(&sel(".nxpr a[href*='/manga/'], a[href*='/manga/']")).next();
    let comic_url = comic_el
        .and_then(|a| a.value().attr("href"))
        .map(absolutize_url);
    let comic_slug = comic_url.as_deref().map(extract_slug);

    let data = ChapterDetailData {
        title,
        slug: clean_slug.to_string(),
        url: url.clone(),
        comic_slug,
        comic_url,
        prev_chapter_slug,
        prev_chapter_url,
        next_chapter_slug,
        next_chapter_url,
        total_images: images.len(),
        images,
    };

    Ok((url, data))
}
