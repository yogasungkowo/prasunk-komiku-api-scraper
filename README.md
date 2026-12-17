# Komiku.org API Scraper (Rust)

REST API scraper cepat dan ringan untuk mengambil data komik (Manga, Manhwa, Manhua) dari **[https://komiku.org/](https://komiku.org/)** menggunakan **Rust**, **Axum**, **Reqwest**, dan **Scraper**.

---

## Daftar Isi

- [Fitur Utama](#fitur-utama)
- [Teknologi yang Digunakan](#teknologi-yang-digunakan)
- [Prasyarat & Instalasi](#prasyarat--instalasi)
- [Menjalankan Server](#menjalankan-server)
- [Struktur Proyek](#struktur-proyek)
- [Ringkasan Endpoint](#ringkasan-endpoint)
- [Dokumentasi Detail Endpoint](#dokumentasi-detail-endpoint)
  - [1. Index / Health Check](#1-index--health-check)
  - [2. Beranda](#2-beranda)
  - [3. Perpustakaan Komik (Pustaka dengan Filter)](#3-perpustakaan-komik-pustaka-dengan-filter)
  - [4. Komik Terbaru](#4-komik-terbaru)
  - [5. Komik Baru Ditambahkan](#5-komik-baru-ditambahkan)
  - [6. Peringkat Komik](#6-peringkat-komik)
  - [7. Trending Real-time](#7-trending-real-time)
  - [8. Daftar Komik (Indeks A–Z)](#8-daftar-komik-indeks-az)
  - [9. Daftar Genre](#9-daftar-genre)
  - [10. Manga, Manhwa, dan Manhua](#10-manga-manhwa-dan-manhua)
  - [11. Pencarian Komik](#11-pencarian-komik)
  - [12. Detail Komik](#12-detail-komik)
  - [13. Baca Chapter (Daftar Gambar)](#13-baca-chapter-daftar-gambar)
- [Format Error Response](#format-error-response)
- [Catatan & Disclaimer](#catatan--disclaimer)

---

## Fitur Utama

- **Beranda** (`https://komiku.org/`): Peringkat Harian, Peringkat Mingguan, Komik Terbaru, dan Baru Ditambahkan.
- **Perpustakaan Komik / Pustaka** (`https://komiku.org/pustaka/`): Filter lengkap (`orderby`, `statusmanga`, `tipe`, `genre`, `genre2`) serta dukungan paginasi (`page`).
- **Shortcut Kategori**: Endpoint khusus untuk **Terbaru**, **Baru**, **Manga**, **Manhwa**, dan **Manhua**.
- **Peringkat** (`https://komiku.org/p/ranking/`): Peringkat Harian, Mingguan, Bulanan, dan Total.
- **Trending** (`https://komiku.org/p/trending/`): Daftar komik trending real-time beserta jumlah pembaca aktif (`active_users`) dan statistik views.
- **Daftar Komik** (`https://komiku.org/daftar-komik/`): Daftar seluruh komik dengan filter huruf abjad (`huruf`) dan paginasi (`halaman`).
- **Daftar Genre** (`https://komiku.org/p/daftar-genre/`): Seluruh genre beserta jumlah judul komik dan pencarian cepat (`q`).
- **Fitur Tambahan**: Pencarian komik (`/api/search`), Detail Komik beserta daftar chapter (`/api/komik/{slug}`), dan Daftar Gambar Chapter (`/api/chapter/{slug}`).
- **CORS Aktif**: Siap digunakan langsung dari aplikasi frontend (Web, Mobile, dsb.).

---

## Teknologi yang Digunakan

| Crate | Fungsi |
|---|---|
| `axum` | Web framework async untuk membangun REST API |
| `tokio` | Asynchronous runtime |
| `reqwest` | HTTP client dengan dukungan `rustls-tls`, `gzip`, `deflate`, `brotli` |
| `scraper` | Parsing HTML & ekstraksi elemen menggunakan CSS selector |
| `serde` & `serde_json` | Serialisasi dan deserialisasi JSON |
| `tower-http` | Middleware CORS dan HTTP request tracing |
| `tracing` & `tracing-subscriber` | Structured logging |

---

## Prasyarat & Instalasi

Pastikan **Rust** dan **Cargo** sudah terpasang di sistem Anda ([https://rustup.rs/](https://rustup.rs/)).

```bash
# 1. Clone repository (atau masuk ke folder proyek)
cd prasunk-komiku-api-scraper

# 2. Build proyek (mode debug)
cargo build

# Atau build untuk produksi (lebih cepat & optimal)
cargo build --release
```

---

## Menjalankan Server

```bash
# Menjalankan dengan pengaturan default (http://127.0.0.1:3000)
cargo run

# Atau menjalankan binary release
./target/release/prasunk-komiku-api-scraper
```

### Konfigurasi Environment (`.env`)

Proyek ini memuat file `.env` secara otomatis menggunakan `dotenvy`. Salin `.env.example` menjadi `.env` lalu sesuaikan nilainya sesuai kebutuhan:

```bash
cp .env.example .env
```

Isi `.env`:

```env
HOST=127.0.0.1
PORT=3000
RUST_LOG=prasunk_komiku_api_scraper=info,tower_http=info
```

| Variabel | Default | Keterangan |
|---|---|---|
| `HOST` | `127.0.0.1` | Alamat host bind server (gunakan `0.0.0.0` agar dapat diakses dari jaringan luar) |
| `PORT` | `3000` | Port HTTP server |
| `RUST_LOG` | `prasunk_komiku_api_scraper=info,tower_http=info` | Level logging |

Anda cukup mengubah `PORT` di file `.env` (misalnya `PORT=8080`) lalu jalankan `cargo run`. Variabel environment sistem (jika disetel manual di shell) tetap akan menimpa nilai di `.env`.

---

## Struktur Proyek

```text
prasunk-komiku-api-scraper/
├── Cargo.toml
├── README.md
└── src/
    ├── main.rs            # Entrypoint, konfigurasi Axum Router, CORS, dan server
    ├── error.rs           # Penanganan error terpusat (AppError -> JSON response)
    ├── models.rs          # Struct data response & query parameter (Serde)
    ├── handlers.rs        # HTTP handler untuk setiap endpoint API
    └── scraper/
        ├── mod.rs         # KomikuClient (reqwest) & helper normalisasi URL/HTML
        ├── home.rs        # Scraper Beranda (peringkat harian/mingguan, terbaru, baru)
        ├── pustaka.rs     # Scraper Pustaka (dengan filter & paginasi) & Search
        ├── ranking.rs     # Scraper Peringkat (/p/ranking/)
        ├── trending.rs    # Scraper Trending (/p/trending/)
        ├── daftar.rs      # Scraper Daftar Komik & Daftar Genre
        └── detail.rs      # Scraper Detail Komik & Baca Chapter
```

---

## Ringkasan Endpoint

Base URL default: `http://127.0.0.1:3000`

| Method | Endpoint | Sumber di Komiku.org | Deskripsi |
|---|---|---|---|
| `GET` | `/` | - | Info API & daftar seluruh endpoint |
| `GET` | `/api/beranda` | `https://komiku.org/` | Beranda: Peringkat Harian, Mingguan, Terbaru, Baru Ditambahkan |
| `GET` | `/api/pustaka` | `https://komiku.org/pustaka/` | Perpustakaan komik dengan berbagai filter & paginasi |
| `GET` | `/api/terbaru` | `https://komiku.org/pustaka/` | Daftar komik dengan update chapter terbaru |
| `GET` | `/api/baru` | `https://komiku.org/pustaka/?orderby=date` | Daftar komik yang baru ditambahkan |
| `GET` | `/api/peringkat` | `https://komiku.org/p/ranking/` | Peringkat komik (harian, mingguan, bulanan, total) |
| `GET` | `/api/trending` | `https://komiku.org/p/trending/` | Komik trending real-time berdasarkan pembaca aktif |
| `GET` | `/api/daftar-komik` | `https://komiku.org/daftar-komik/` | Daftar seluruh komik (filter huruf A–Z & halaman) |
| `GET` | `/api/daftar-genre` | `https://komiku.org/p/daftar-genre/` | Daftar seluruh genre beserta jumlah komik |
| `GET` | `/api/manga` | `https://komiku.org/pustaka/?tipe=manga` | Daftar khusus Manga (mendukung filter tambahan) |
| `GET` | `/api/manhwa` | `https://komiku.org/pustaka/?tipe=manhwa` | Daftar khusus Manhwa (mendukung filter tambahan) |
| `GET` | `/api/manhua` | `https://komiku.org/pustaka/?tipe=manhua` | Daftar khusus Manhua (mendukung filter tambahan) |
| `GET` | `/api/search` | `https://api.komiku.org/?post_type=manga&s=...` | Pencarian komik berdasarkan kata kunci |
| `GET` | `/api/komik/{slug}` | `https://komiku.org/manga/{slug}/` | Detail komik lengkap (info, genre, daftar chapter) |
| `GET` | `/api/chapter/{slug}` | `https://komiku.org/{slug}/` | Daftar URL gambar halaman chapter & navigasi prev/next |

---

## Dokumentasi Detail Endpoint

Semua endpoint mengembalikan JSON dengan format standar:

```json
{
  "status": true,
  "source": "https://komiku.org/...",
  "data": { ... }
}
```

---

### 1. Index / Health Check

`GET /`

Mengembalikan informasi versi API serta daftar endpoint yang tersedia.

```bash
curl http://127.0.0.1:3000/
```

---

### 2. Beranda

`GET /api/beranda`

Mengambil data dari halaman beranda `https://komiku.org/`, mencakup **Peringkat Harian**, **Peringkat Mingguan**, **Komik Terbaru**, dan **Baru Ditambahkan**.

```bash
curl http://127.0.0.1:3000/api/beranda
```

Contoh response:

```json
{
  "status": true,
  "source": "https://komiku.org/",
  "data": {
    "peringkat_harian": [
      {
        "rank": 1,
        "title": "Ao Ashi",
        "slug": "ao-ashi",
        "url": "https://komiku.org/manga/ao-ashi/",
        "thumbnail": "https://thumbnail.komiku.to/uploads/manga/ao-ashi/manga_thumbnail-Ao-Ashi-Cover.jpg?resize=240,280",
        "genre": "Drama",
        "views": "25,037 views",
        "info_raw": "Drama · 25,037 views",
        "latest_chapter": "Chapter 410",
        "latest_chapter_slug": "ao-ashi-chapter-410",
        "latest_chapter_url": "https://komiku.org/ao-ashi-chapter-410/"
      }
    ],
    "peringkat_mingguan": [ ... ],
    "terbaru": [
      {
        "title": "Adopting the Male Protagonist Changed the Genre",
        "slug": "adopting-the-male-protagonist-changed-the-genre",
        "url": "https://komiku.org/manga/adopting-the-male-protagonist-changed-the-genre/",
        "thumbnail": "https://thumbnail.komiku.to/...",
        "tipe": "Manhwa",
        "genre": "Isekai",
        "updated_at": "5 menit lalu",
        "info_raw": "Isekai · 5 menit lalu",
        "latest_chapter": "Chapter 41",
        "latest_chapter_slug": "adopting-the-male-protagonist-changed-the-genre-chapter-41",
        "latest_chapter_url": "https://komiku.org/adopting-the-male-protagonist-changed-the-genre-chapter-41/"
      }
    ],
    "baru_ditambahkan": [ ... ]
  }
}
```

---

### 3. Perpustakaan Komik (Pustaka dengan Filter)

`GET /api/pustaka`

Mengambil daftar komik dari `https://komiku.org/pustaka/` dengan berbagai kombinasi filter dan paginasi.

#### Query Parameters

| Parameter | Opsional | Nilai yang Didukung | Keterangan |
|---|---|---|---|
| `orderby` | Ya | `modified`, `date`, `rand` | Urutkan berdasarkan Chapter Terbaru (`modified`), Komik Terbaru (`date`), atau Acak (`rand`) |
| `statusmanga` | Ya | `ongoing`, `end` | Status publikasi komik (alias: `status`) |
| `tipe` | Ya | `manga`, `manhwa`, `manhua` | Jenis komik |
| `genre` | Ya | slug genre (misal: `action`, `fantasy`, `isekai`) | Filter genre pertama (lihat `/api/daftar-genre`) |
| `genre2` | Ya | slug genre (misal: `romance`, `comedy`) | Filter genre kedua |
| `page` | Ya | angka >= 1 (default `1`) | Nomor halaman untuk paginasi |

#### Contoh Request

```bash
curl "http://127.0.0.1:3000/api/pustaka?orderby=modified&statusmanga=ongoing&tipe=manhwa&genre=action&genre2=&page=1"
```

#### Contoh Response

```json
{
  "status": true,
  "source": "https://komiku.org/pustaka/?orderby=modified&statusmanga=ongoing&tipe=manhwa&genre=action",
  "data": {
    "page": 1,
    "has_next_page": true,
    "next_page": 2,
    "total_items": 10,
    "filters": {
      "orderby": "modified",
      "statusmanga": "ongoing",
      "tipe": "manhwa",
      "genre": "action",
      "genre2": null
    },
    "items": [
      {
        "title": "A Veteran Player Is Needed In The Apocalypse",
        "slug": "a-veteran-player-is-needed-in-the-apocalypse",
        "url": "https://komiku.org/manga/a-veteran-player-is-needed-in-the-apocalypse/",
        "thumbnail": "https://thumbnail.komiku.to/...",
        "tipe": "Manhwa",
        "genre": "Aksi",
        "status_info": "Aksi | 3 jam lalu | Berwarna",
        "update_badge": "Up 1",
        "description": "Menggali rahasia mengapa mekanik gim lamanya tercermin di sistem kiamat...",
        "first_chapter": "Chapter 1",
        "first_chapter_slug": "a-veteran-player-is-needed-in-the-apocalypse-chapter-1",
        "first_chapter_url": "https://komiku.org/a-veteran-player-is-needed-in-the-apocalypse-chapter-1/",
        "latest_chapter": "Chapter 46",
        "latest_chapter_slug": "a-veteran-player-is-needed-in-the-apocalypse-chapter-46",
        "latest_chapter_url": "https://komiku.org/a-veteran-player-is-needed-in-the-apocalypse-chapter-46/"
      }
    ]
  }
}
```

---

### 4. Komik Terbaru

`GET /api/terbaru`

Shortcut untuk `https://komiku.org/pustaka/` (otomatis menggunakan `orderby=modified`). Mendukung semua query parameter filter pustaka (`tipe`, `statusmanga`, `genre`, `genre2`, `page`).

```bash
curl "http://127.0.0.1:3000/api/terbaru?page=1"
```

---

### 5. Komik Baru Ditambahkan

`GET /api/baru`

Shortcut untuk `https://komiku.org/pustaka/?orderby=date`. Mendukung filter tambahan (`tipe`, `statusmanga`, `genre`, `genre2`, `page`).

```bash
curl "http://127.0.0.1:3000/api/baru?page=1"
```

---

### 6. Peringkat Komik

`GET /api/peringkat`

Mengambil data peringkat komik dari `https://komiku.org/p/ranking/`.

#### Query Parameters

| Parameter | Opsional | Nilai | Keterangan |
|---|---|---|---|
| `periode` | Ya | `harian`, `mingguan`, `bulanan`, `total`, `semua` (default) | Memilih kategori peringkat yang ingin ditampilkan |
| `limit` | Ya | angka positif | Membatasi jumlah item per kategori |

#### Contoh Request

```bash
# Ambil semua kategori peringkat (masing-masing maksimal 10 item)
curl "http://127.0.0.1:3000/api/peringkat?limit=10"

# Ambil khusus peringkat harian
curl "http://127.0.0.1:3000/api/peringkat?periode=harian&limit=20"
```

#### Contoh Response

```json
{
  "status": true,
  "source": "https://komiku.org/p/ranking/",
  "data": {
    "harian": [
      {
        "rank": 1,
        "title": "Ao Ashi",
        "slug": "ao-ashi",
        "url": "https://komiku.org/manga/ao-ashi/",
        "thumbnail": "https://thumbnail.komiku.to/...",
        "genre": "Drama",
        "views": "25,037 views",
        "info_raw": "Drama · 25,037 views",
        "latest_chapter": "Chapter 410",
        "latest_chapter_slug": "ao-ashi-chapter-410",
        "latest_chapter_url": "https://komiku.org/ao-ashi-chapter-410/"
      }
    ]
  }
}
```

---

### 7. Trending Real-time

`GET /api/trending`

Mengambil data komik trending real-time dari `https://komiku.org/p/trending/` (sumber data analitik aktif Komiku).

#### Query Parameters

| Parameter | Opsional | Default | Keterangan |
|---|---|---|---|
| `limit` | Ya | `40` (maks `100`) | Jumlah item yang ditampilkan |
| `offset` | Ya | `0` | Offset untuk paginasi |

#### Contoh Request

```bash
curl "http://127.0.0.1:3000/api/trending?limit=10&offset=0"
```

#### Contoh Response

```json
{
  "status": true,
  "source": "https://komiku.org/p/trending/",
  "data": {
    "period": "active",
    "total": 1175,
    "limit": 10,
    "offset": 0,
    "items": [
      {
        "rank": 1,
        "id_series": 5461,
        "title": "Overgeared New",
        "slug": "overgeared-new",
        "url": "https://komiku.org/manga/overgeared-new/",
        "tipe": "manhwa",
        "genres": ["action", "adventure", "fantasy"],
        "publication_status": "ongoing",
        "thumbnail": "https://thumbnail.komiku.to/uploads/manga/overgeared-new/manga_thumbnail-Manhua-Overgeared-New.jpg",
        "active_users": 362,
        "views": {
          "daily": 17384,
          "weekly": 117188,
          "monthly": 639912,
          "total": 3246775
        }
      }
    ]
  }
}
```

---

### 8. Daftar Komik (Indeks A–Z)

`GET /api/daftar-komik`

Mengambil daftar lengkap seluruh komik dari `https://komiku.org/daftar-komik/`.

#### Query Parameters

| Parameter | Opsional | Default | Keterangan |
|---|---|---|---|
| `huruf` | Ya | - (semua) | Filter huruf awal judul komik (misal: `A`, `B`, `C`, ..., `Z`) |
| `halaman` | Ya | `1` | Nomor halaman |

#### Contoh Request

```bash
curl "http://127.0.0.1:3000/api/daftar-komik?huruf=A&halaman=1"
```

#### Contoh Response

```json
{
  "status": true,
  "source": "https://komiku.org/daftar-komik/?huruf=A",
  "data": {
    "huruf": "A",
    "halaman": 1,
    "total_halaman": 12,
    "total_komik_text": "(582 komik)",
    "total_items": 50,
    "items": [
      {
        "title": "A 0.0000001% Demon King",
        "slug": "a-0-0000001-demon-king",
        "url": "https://komiku.org/manga/a-0-0000001-demon-king/",
        "thumbnail": "https://thumbnail.komiku.to/...",
        "tipe": "Manhwa",
        "genre": "Fantasi",
        "status": "Ongoing"
      }
    ],
    "huruf_tersedia": [
      { "huruf": "A", "count": 582 },
      { "huruf": "B", "count": 310 }
    ]
  }
}
```

---

### 9. Daftar Genre

`GET /api/daftar-genre`

Mengambil seluruh daftar genre dari `https://komiku.org/p/daftar-genre/`.

#### Query Parameters

| Parameter | Opsional | Keterangan |
|---|---|---|
| `q` | Ya | Filter pencarian nama genre (tidak peka huruf besar/kecil) |

#### Contoh Request

```bash
# Semua genre
curl "http://127.0.0.1:3000/api/daftar-genre"

# Cari genre tertentu
curl "http://127.0.0.1:3000/api/daftar-genre?q=action"
```

#### Contoh Response

```json
{
  "status": true,
  "source": "https://komiku.org/p/daftar-genre/",
  "data": {
    "total_genre": 1,
    "summary": "117 genre tersedia dengan total 37,534 judul. Klik salah satu untuk melihat semua komiknya.",
    "genres": [
      {
        "name": "Action",
        "slug": "action",
        "count": 4271,
        "group": "A",
        "url": "https://komiku.org/genre/action/"
      }
    ]
  }
}
```

---

### 10. Manga, Manhwa, dan Manhua

Shortcut endpoint untuk memfilter tipe komik dari pustaka (`https://komiku.org/pustaka/?tipe=...`). Seluruhnya mendukung query parameter tambahan (`orderby`, `statusmanga`, `genre`, `genre2`, `page`).

- **Manga**: `GET /api/manga`
- **Manhwa**: `GET /api/manhwa`
- **Manhua**: `GET /api/manhua`

```bash
curl "http://127.0.0.1:3000/api/manga?orderby=modified&page=1"
curl "http://127.0.0.1:3000/api/manhwa?genre=action&statusmanga=ongoing"
curl "http://127.0.0.1:3000/api/manhua?orderby=date&page=2"
```

Struktur response sama dengan endpoint [`GET /api/pustaka`](#3-perpustakaan-komik-pustaka-dengan-filter).

---

### 11. Pencarian Komik

`GET /api/search?q={kata_kunci}`

Mencari komik berdasarkan judul (mendukung parameter `q` atau `s`).

```bash
curl "http://127.0.0.1:3000/api/search?q=one+piece"
```

---

### 12. Detail Komik

`GET /api/komik/{slug}`

Mengambil detail lengkap suatu komik (metadata, genre, sinopsis, chapter awal/terbaru, dan daftar seluruh chapter) dari `https://komiku.org/manga/{slug}/`.

```bash
curl "http://127.0.0.1:3000/api/komik/ao-ashi"
```

Contoh response:

```json
{
  "status": true,
  "source": "https://komiku.org/manga/ao-ashi/",
  "data": {
    "title": "Ao Ashi",
    "alt_title": "Ao Ashi: Pemain Muda",
    "slug": "ao-ashi",
    "url": "https://komiku.org/manga/ao-ashi/",
    "thumbnail": "https://thumbnail.komiku.to/...",
    "tipe": "Manga",
    "tema": "Drama",
    "author": "Yūgo Kobayashi",
    "status": "Ongoing",
    "reading_direction": "Kanan ke kiri",
    "genres": ["Drama", "School life", "Seinen", "Slice of Life", "Sports"],
    "synopsis": "...",
    "first_chapter": "Chapter 1",
    "first_chapter_slug": "ao-ashi-chapter-1",
    "latest_chapter": "Chapter 410",
    "latest_chapter_slug": "ao-ashi-chapter-410",
    "total_chapters": 409,
    "chapters": [
      {
        "title": "Chapter 410",
        "slug": "ao-ashi-chapter-410",
        "url": "https://komiku.org/ao-ashi-chapter-410/",
        "release_date": "25/09/2026"
      }
    ]
  }
}
```

---

### 13. Baca Chapter (Daftar Gambar)

`GET /api/chapter/{slug}`

Mengambil seluruh URL gambar halaman pada suatu chapter beserta tautan navigasi chapter sebelumnya/berikutnya dari `https://komiku.org/{slug}/`.

```bash
curl "http://127.0.0.1:3000/api/chapter/ao-ashi-chapter-410"
```

Contoh response:

```json
{
  "status": true,
  "source": "https://komiku.org/ao-ashi-chapter-410/",
  "data": {
    "title": "Ao Ashi Chapter 410",
    "slug": "ao-ashi-chapter-410",
    "url": "https://komiku.org/ao-ashi-chapter-410/",
    "comic_slug": "ao-ashi",
    "comic_url": "https://komiku.org/manga/ao-ashi/",
    "prev_chapter_slug": "ao-ashi-chapter-409",
    "prev_chapter_url": "https://komiku.org/ao-ashi-chapter-409/",
    "next_chapter_slug": null,
    "next_chapter_url": null,
    "total_images": 32,
    "images": [
      {
        "index": 1,
        "url": "https://img.mangaku.top/upload5/ao-ashi/410/2026-09-25/1.webp",
        "alt": "Komik Ao Ashi Chapter 410 gambar 1"
      }
    ]
  }
}
```

---

## Format Error Response

Jika terjadi kesalahan (misalnya parameter tidak valid, halaman tidak ditemukan, atau gangguan pada server tujuan), API mengembalikan format JSON berikut dengan HTTP status code yang sesuai (`400`, `404`, `502`, `500`):

```json
{
  "status": false,
  "error": "Parameter pencarian `q` wajib diisi"
}
```

---

## Catatan & Disclaimer

- Proyek ini dibuat untuk tujuan pembelajaran dan pengembangan aplikasi pembaca komik pribadi.
- Seluruh konten, gambar, dan hak cipta tetap dimiliki oleh pemegang hak cipta asli serta situs sumber **komiku.org**.
- Gunakan secara bijak dan hindari mengirim request secara berlebihan (rate-limiting/caching sangat disarankan untuk penggunaan produksi).
