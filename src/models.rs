use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize)]
pub struct ApiResponse<T: Serialize> {
    pub status: bool,
    pub source: String,
    pub data: T,
}

impl<T: Serialize> ApiResponse<T> {
    pub fn ok(source: impl Into<String>, data: T) -> Self {
        Self {
            status: true,
            source: source.into(),
            data,
        }
    }
}

// ---------- Beranda & Ranking ----------

#[derive(Debug, Clone, Serialize)]
pub struct RankingItem {
    pub rank: u32,
    pub title: String,
    pub slug: String,
    pub url: String,
    pub thumbnail: String,
    pub genre: Option<String>,
    pub views: Option<String>,
    pub info_raw: String,
    pub latest_chapter: Option<String>,
    pub latest_chapter_slug: Option<String>,
    pub latest_chapter_url: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct HomeComicItem {
    pub title: String,
    pub slug: String,
    pub url: String,
    pub thumbnail: String,
    pub tipe: Option<String>,
    pub genre: Option<String>,
    pub updated_at: Option<String>,
    pub info_raw: String,
    pub latest_chapter: Option<String>,
    pub latest_chapter_slug: Option<String>,
    pub latest_chapter_url: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct BerandaData {
    pub peringkat_harian: Vec<RankingItem>,
    pub peringkat_mingguan: Vec<RankingItem>,
    pub terbaru: Vec<HomeComicItem>,
    pub baru_ditambahkan: Vec<HomeComicItem>,
}

#[derive(Debug, Deserialize)]
pub struct RankingQuery {
    /// harian | mingguan | bulanan | total | semua
    pub periode: Option<String>,
    pub limit: Option<usize>,
}

#[derive(Debug, Serialize)]
pub struct RankingData {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub harian: Option<Vec<RankingItem>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mingguan: Option<Vec<RankingItem>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bulanan: Option<Vec<RankingItem>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total: Option<Vec<RankingItem>>,
}

// ---------- Pustaka & Filters ----------

#[derive(Debug, Default, Clone, Deserialize, Serialize)]
pub struct PustakaQuery {
    /// modified | date | rand
    pub orderby: Option<String>,
    /// ongoing | end
    pub statusmanga: Option<String>,
    /// Alias untuk statusmanga
    pub status: Option<String>,
    /// manga | manhwa | manhua
    pub tipe: Option<String>,
    /// Slug genre 1 (contoh: action, fantasy)
    pub genre: Option<String>,
    /// Slug genre 2
    pub genre2: Option<String>,
    /// Nomor halaman (mulai dari 1)
    pub page: Option<u32>,
}

impl PustakaQuery {
    pub fn effective_status(&self) -> Option<&str> {
        self.statusmanga
            .as_deref()
            .filter(|s| !s.trim().is_empty())
            .or_else(|| self.status.as_deref().filter(|s| !s.trim().is_empty()))
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct PustakaItem {
    pub title: String,
    pub slug: String,
    pub url: String,
    pub thumbnail: String,
    pub tipe: Option<String>,
    pub genre: Option<String>,
    pub status_info: Option<String>,
    pub update_badge: Option<String>,
    pub description: Option<String>,
    pub first_chapter: Option<String>,
    pub first_chapter_slug: Option<String>,
    pub first_chapter_url: Option<String>,
    pub latest_chapter: Option<String>,
    pub latest_chapter_slug: Option<String>,
    pub latest_chapter_url: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct PustakaData {
    pub page: u32,
    pub has_next_page: bool,
    pub next_page: Option<u32>,
    pub total_items: usize,
    pub filters: PustakaFiltersEcho,
    pub items: Vec<PustakaItem>,
}

#[derive(Debug, Serialize)]
pub struct PustakaFiltersEcho {
    pub orderby: Option<String>,
    pub statusmanga: Option<String>,
    pub tipe: Option<String>,
    pub genre: Option<String>,
    pub genre2: Option<String>,
}

// ---------- Trending ----------

#[derive(Debug, Deserialize)]
pub struct TrendingQuery {
    pub limit: Option<u32>,
    pub offset: Option<u32>,
}

#[derive(Debug, Clone, Serialize)]
pub struct TrendingViews {
    pub daily: u64,
    pub weekly: u64,
    pub monthly: u64,
    pub total: u64,
}

#[derive(Debug, Clone, Serialize)]
pub struct TrendingItem {
    pub rank: u32,
    pub id_series: u64,
    pub title: String,
    pub slug: Option<String>,
    pub url: String,
    pub tipe: Option<String>,
    pub genres: Vec<String>,
    pub publication_status: Option<String>,
    pub thumbnail: String,
    pub active_users: u64,
    pub views: Option<TrendingViews>,
}

#[derive(Debug, Serialize)]
pub struct TrendingData {
    pub period: String,
    pub total: u64,
    pub limit: u32,
    pub offset: u32,
    pub items: Vec<TrendingItem>,
}

// ---------- Daftar Komik ----------

#[derive(Debug, Deserialize)]
pub struct DaftarKomikQuery {
    /// Filter huruf awal, contoh: A, B, C
    pub huruf: Option<String>,
    /// Nomor halaman (mulai dari 1)
    pub halaman: Option<u32>,
}

#[derive(Debug, Clone, Serialize)]
pub struct DaftarKomikItem {
    pub title: String,
    pub slug: String,
    pub url: String,
    pub thumbnail: String,
    pub tipe: Option<String>,
    pub genre: Option<String>,
    pub status: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct HurufCount {
    pub huruf: String,
    pub count: u32,
}

#[derive(Debug, Serialize)]
pub struct DaftarKomikData {
    pub huruf: Option<String>,
    pub halaman: u32,
    pub total_halaman: u32,
    pub total_komik_text: Option<String>,
    pub total_items: usize,
    pub items: Vec<DaftarKomikItem>,
    pub huruf_tersedia: Vec<HurufCount>,
}

// ---------- Daftar Genre ----------

#[derive(Debug, Deserialize)]
pub struct GenreQuery {
    /// Filter pencarian nama genre (case-insensitive)
    pub q: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct GenreItem {
    pub name: String,
    pub slug: String,
    pub count: u32,
    pub group: String,
    pub url: String,
}

#[derive(Debug, Serialize)]
pub struct DaftarGenreData {
    pub total_genre: usize,
    pub summary: Option<String>,
    pub genres: Vec<GenreItem>,
}

// ---------- Search ----------

#[derive(Debug, Deserialize)]
pub struct SearchQuery {
    pub q: Option<String>,
    pub s: Option<String>,
}

// ---------- Detail Komik & Chapter ----------

#[derive(Debug, Clone, Serialize)]
pub struct ChapterSummary {
    pub title: String,
    pub slug: String,
    pub url: String,
    pub release_date: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct ComicDetailData {
    pub title: String,
    pub alt_title: Option<String>,
    pub slug: String,
    pub url: String,
    pub thumbnail: String,
    pub tipe: Option<String>,
    pub tema: Option<String>,
    pub author: Option<String>,
    pub status: Option<String>,
    pub reading_direction: Option<String>,
    pub genres: Vec<String>,
    pub synopsis: Option<String>,
    pub first_chapter: Option<String>,
    pub first_chapter_slug: Option<String>,
    pub latest_chapter: Option<String>,
    pub latest_chapter_slug: Option<String>,
    pub total_chapters: usize,
    pub chapters: Vec<ChapterSummary>,
}

#[derive(Debug, Clone, Serialize)]
pub struct ChapterImage {
    pub index: usize,
    pub url: String,
    pub alt: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct ChapterDetailData {
    pub title: String,
    pub slug: String,
    pub url: String,
    pub comic_slug: Option<String>,
    pub comic_url: Option<String>,
    pub prev_chapter_slug: Option<String>,
    pub prev_chapter_url: Option<String>,
    pub next_chapter_slug: Option<String>,
    pub next_chapter_url: Option<String>,
    pub total_images: usize,
    pub images: Vec<ChapterImage>,
}
