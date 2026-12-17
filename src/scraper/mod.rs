pub mod daftar;
pub mod detail;
pub mod home;
pub mod pustaka;
pub mod ranking;
pub mod trending;

use std::time::Duration;

use reqwest::header::{ACCEPT, ACCEPT_LANGUAGE, HeaderMap, HeaderValue, REFERER, USER_AGENT};
use scraper::{ElementRef, Selector};

use crate::error::{AppError, AppResult};

pub const BASE_URL: &str = "https://komiku.org";
pub const API_BASE_URL: &str = "https://api.komiku.org";
pub const ANALYTICS_BASE_URL: &str = "https://analytics.komiku.org";

#[derive(Clone)]
pub struct KomikuClient {
    http: reqwest::Client,
}

impl KomikuClient {
    pub fn new() -> AppResult<Self> {
        let mut headers = HeaderMap::new();
        headers.insert(
            USER_AGENT,
            HeaderValue::from_static(
                "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.0.0 Safari/537.36",
            ),
        );
        headers.insert(
            ACCEPT,
            HeaderValue::from_static("text/html,application/xhtml+xml,application/xml;q=0.9,*/*;q=0.8"),
        );
        headers.insert(
            ACCEPT_LANGUAGE,
            HeaderValue::from_static("id-ID,id;q=0.9,en-US;q=0.8,en;q=0.7"),
        );
        headers.insert(REFERER, HeaderValue::from_static("https://komiku.org/"));

        let http = reqwest::Client::builder()
            .default_headers(headers)
            .timeout(Duration::from_secs(20))
            .connect_timeout(Duration::from_secs(10))
            .build()?;

        Ok(Self { http })
    }

    pub async fn fetch_html(&self, url: &str) -> AppResult<String> {
        let resp = self.http.get(url).send().await?;
        let status = resp.status();
        if status == reqwest::StatusCode::NOT_FOUND {
            return Err(AppError::NotFound(format!("Halaman tidak ditemukan: {url}")));
        }
        let resp = resp.error_for_status()?;
        Ok(resp.text().await?)
    }

    pub async fn fetch_json<T: serde::de::DeserializeOwned>(&self, url: &str) -> AppResult<T> {
        let resp = self
            .http
            .get(url)
            .header(ACCEPT, "application/json")
            .send()
            .await?
            .error_for_status()?;
        Ok(resp.json::<T>().await?)
    }
}

/// Normalisasi URL relatif menjadi absolut ke `https://komiku.org`.
pub fn absolutize_url(raw: &str) -> String {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return String::new();
    }
    if trimmed.starts_with("http://") || trimmed.starts_with("https://") {
        trimmed.to_string()
    } else if trimmed.starts_with("//") {
        format!("https:{trimmed}")
    } else if trimmed.starts_with('/') {
        format!("{BASE_URL}{trimmed}")
    } else {
        format!("{BASE_URL}/{trimmed}")
    }
}

/// Ekstrak slug dari URL komik/chapter/genre, misal:
/// `/manga/ao-ashi/` -> `ao-ashi`
/// `https://komiku.org/ao-ashi-chapter-410/` -> `ao-ashi-chapter-410`
pub fn extract_slug(raw_url: &str) -> String {
    let path = if let Ok(parsed) = url::Url::parse(raw_url) {
        parsed.path().to_string()
    } else {
        raw_url.split('?').next().unwrap_or(raw_url).to_string()
    };

    path.trim_matches('/')
        .rsplit('/')
        .next()
        .unwrap_or("")
        .to_string()
}

/// Gabungkan dan rapikan whitespace pada teks elemen HTML.
pub fn clean_text(el: ElementRef<'_>) -> String {
    el.text()
        .collect::<Vec<_>>()
        .join(" ")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

/// Ambil URL gambar terbaik (prioritaskan `data-src` untuk lazy-loaded images).
pub fn extract_img_src(el: ElementRef<'_>) -> String {
    let data_src = el.value().attr("data-src").map(str::trim).filter(|s| !s.is_empty());
    let src = el.value().attr("src").map(str::trim).filter(|s| !s.is_empty());
    let chosen = data_src
        .or_else(|| src.filter(|s| !s.contains("lazy.jpg")))
        .or(src)
        .unwrap_or("");
    absolutize_url(chosen)
}

/// Parse angka dengan pemisah ribuan titik/koma (contoh: "4,271" atau "4.271").
pub fn parse_human_u32(raw: &str) -> u32 {
    let digits: String = raw.chars().filter(|c| c.is_ascii_digit()).collect();
    digits.parse().unwrap_or(0)
}

/// Helper untuk compile CSS selector sekali.
pub fn sel(s: &str) -> Selector {
    Selector::parse(s).expect("Invalid static CSS selector")
}

/// Deteksi tipe komik dari ikon bendera (`/asset/img/jp.png` -> Manga, `kr.png` -> Manhwa, `cn.png` -> Manhua).
pub fn tipe_from_flag_src(src: &str) -> Option<String> {
    let lower = src.to_ascii_lowercase();
    if lower.contains("jp.png") {
        Some("Manga".to_string())
    } else if lower.contains("kr.png") {
        Some("Manhwa".to_string())
    } else if lower.contains("cn.png") {
        Some("Manhua".to_string())
    } else {
        None
    }
}
