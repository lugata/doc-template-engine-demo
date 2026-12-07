# Doc Template Engine Live Playground (Proa)

Aplikasi demo dan playground interaktif berbasis Rust dan framework **Proa** (`proa` 0.4.3 + Axum) untuk menguji crate [`doc-template-engine`](https://crates.io/crates/doc-template-engine) (`0.1.1`) secara langsung di browser maupun melalui HTTP API.

## Tautan Crate & Dokumentasi

- **Dokumentasi Cargo (Docs.rs):** https://docs.rs/doc-template-engine/latest/doc_template_engine/
- **Crates.io:** https://crates.io/crates/doc-template-engine
- **Repositori Source:** https://github.com/lugata/doc-template-engine

## Fitur Playground

- **6 Mode Format Dokumen (Default `DOCX`):** urutan tab awal menampilkan `DOCX`, `DOCX Merge`, dan `XLSX` di depan, diikuti `TXT`, `CSV` (RFC 4180), dan `XML` (loop bersarang `sub_groups` dan XML entity escaping).
- **Editor Visual ala Word & Excel + Layar Penuh:** mode default untuk `DOCX`, `DOCX Merge`, dan `XLSX` langsung membuka Editor Visual (**WRITER** dengan 3 tab Ribbon, gaya `Heading1`/`Heading2`, font, tabel, orientasi & margin A4, ruler, Undo/Redo, serta **CALC** dengan formula bar, grid 24x10+ sticky, resize kolom, AutoSUM, dan tempel multi-sel TSV) lengkap dengan tombol **Layar Penuh**.
- **Pratinjau PDF Template Asli (`DOCX`, `DOCX Merge`, `XLSX`):** melihat tampilan template mentah sebagai PDF Pure-Rust berdampingan dengan hasil render di panel kanan.
- **Cover + Multi-Lampiran (`DOCX Merge`):** menambah lampiran baru (`+ Tambah Lampiran`), mengunggah file `.docx` tambahan (`+ Upload Lampiran (.docx)`), mengganti file per bagian, mengedit secara visual/XML per bagian, mengunduh tiap bagian `.docx`, dan merender gabungan seluruh bagian ke `.docx` atau `.pdf`.
- **Upload & Download Lengkap:** mengunduh template `.docx`, `.xlsx`, atau paket `semua_template.zip`; mengunggah template sendiri (`.docx`, `.xlsx`, `.txt`, `.csv`, `.xml`, `.json`, `.html`, `.htm`); mengunggah payload JSON atau logo kustom (`.png`/`.jpg`); serta mengunduh hasil render asli maupun hasil konversi PDF Pure-Rust.
- **Editor & Mode Tampilan:** quick-insert token placeholder, `+ Tambah Item` pada JSON payload, inspeksi XML hasil (`word/document.xml` / `xl/worksheets/sheet1.xml`), serta toggle tema Terang/Gelap.

## Cara Menjalankan

Pastikan toolchain Rust terpasang (lihat `rust-version = "1.98"` di `Cargo.toml`), lalu jalankan dari root proyek:

```powershell
cargo run
```

Server akan berjalan secara default di `http://127.0.0.1:3000`. Anda dapat mengatur host dan port lewat variabel lingkungan:

```powershell
$env:PROA_HOST = "127.0.0.1"
$env:PORT = "3000"
cargo run
```

Untuk memeriksa format dan lint template Proa:

```powershell
proa fmt --check
proa lint
```

## Deploy ke GitHub Pages (100% Gratis via WebAssembly)

Live Playground dapat dijalankan penuh langsung di browser pada **GitHub Pages** tanpa backend server karena seluruh mesin `doc-template-engine` (`DOCX`, `DOCX Merge`, `XLSX`, `TXT`, `CSV`, `XML`, dan konversi PDF Pure-Rust) dikompilasi menjadi modul **WebAssembly (`wasm32-unknown-unknown`)** lewat [`wasm-playground/`](wasm-playground/) dan [`public/wasm_adapter.js`](public/wasm_adapter.js).

### Langkah Deploy (2 Langkah)

1. Push seluruh kode ke repositori GitHub (`main`):
   ```powershell
   git add .
   git commit -m "Enable GitHub Pages WASM deployment"
   git push origin main
   ```
2. Di halaman repositori GitHub Anda, buka **Settings -> Pages -> Build and deployment**, lalu ubah **Source** menjadi **GitHub Actions**.

Workflow [`.github/workflows/pages.yml`](.github/workflows/pages.yml) akan berjalan otomatis setiap kali ada push ke `main` untuk:
- Mengekspor HTML SSR Proa (`cargo run -- --export-pages dist`) beserta aset `./static/`.
- Mengompilasi bundle WebAssembly via `wasm-pack build wasm-playground --target web --release --out-dir ../dist/pkg`.
- Mempublikasikan hasilnya ke URL GitHub Pages (`https://lugata.github.io/doc-template-engine-demo/`).

> **Catatan:** Mode GitHub Pages menjalankan seluruh antarmuka Playground, Editor Visual, pratinjau PDF, upload/download file, dan `DOCX Merge` secara lokal di browser lewat WebAssembly. Jika Anda ingin memanggil **HTTP API eksternal** lewat Postman atau `curl` (`POST /api/generate`, `POST /api/render-upload`), jalankan server Proa secara lokal (`cargo run`) atau di penyedia container/VM Rust.

## Daftar Endpoint HTTP

| Metode | Path | Fungsi |
|---|---|---|
| `GET` | `/` | Halaman utama SSR Proa Live Playground |
| `GET` | `/api/presets` | Mengambil payload JSON dan seluruh template contoh |
| `POST` | `/api/preview-template` | Mengonversi template mentah (`docx`, `docx_merge`, `xlsx`) ke PDF Pure-Rust |
| `POST` | `/api/render` | Merender template XML/teks dari editor (termasuk multi-lampiran `docx_merge`) |
| `POST` | `/api/generate` | **Cara paling simpel:** kirim `multipart/form-data` berisi file/blob + JSON biasa, langsung unduh hasil `.docx`/`.xlsx`/`.pdf` |
| `POST` | `/api/render-upload` | Merender file template unggahan pengguna (JSON Base64) |
| `POST` | `/api/extract-xml` | Mengekstrak `word/document.xml` (.docx) atau `xl/worksheets/sheet1.xml` (.xlsx) |
| `POST` | `/api/template-download` | Mengemas dan mengunduh template aktif sebagai file asli |
| `GET` | `/api/templates/{file}` | Mengunduh template bawaan satuan atau bundel `semua_template.zip` |
| `GET` | `/healthz`, `/readyz` | Pemeriksaan status hidup dan kesiapan server |

## Panduan Request File Template, Data JSON, dan Unduh Hasil Generate

Bagian ini merujuk langsung pada implementasi server di `src/routes.rs` dan `src/endpoints/playground.rs`.

### Cara Paling Simpel: Kirim File/Blob + JSON (`POST /api/generate`, `multipart/form-data`)

Jika Anda hanya ingin mengirim **1 file/blob template** (`.docx`, `.xlsx`, `.txt`, `.csv`, `.xml`, `.json`, `.html`, `.htm`) beserta **JSON biasa** tanpa konversi Base64 atau double-escape JSON, gunakan `POST /api/generate`.

#### Daftar Field `multipart/form-data`

| Field | Tipe | Wajib | Keterangan |
|---|---|---|---|
| `file` (atau `template`) | File / Blob | Ya | File `.docx`, `.xlsx`, atau teks. Jika dikirim sebagai Blob tanpa nama file, tipe dideteksi dari `Content-Type` |
| `data` (atau `payload` / `json`) | Text / JSON File | Ya | JSON `GenerationPayload` biasa (`scalars` dan `groups`), tanpa perlu escape manual |
| `output` (atau `output_kind`) | Text | Tidak | `"binary"` (default: file `.docx`/`.xlsx`/teks asli), `"pdf"` (PDF Pure-Rust), `"inspect_xml"`, atau `"text"` |
| `attachments` | File `.docx` (bisa berulang) | Tidak | Opsional: menambahkan lampiran untuk menggabung `file` (cover `.docx`) + lampiran (`DOCX Merge`) |
| `mode` | Text | Tidak | Opsional: set `"docx_merge"` jika ingin memaksa mode merge |
| `logo` | File Gambar | Tidak | Opsional: gambar `.png` / `.jpg` untuk placeholder `${Gambar[logo, 18x18]}` |
| `include_logo` | Text | Tidak | `"true"` (default) atau `"false"` |

#### Contoh 1: Postman (`Body -> form-data`)

1. Buat request `POST http://127.0.0.1:3000/api/generate` (atau gunakan request **`00. Generate Cepat (Form-Data: File + JSON)`** di koleksi [`postman/DocTemplateEngineDemo.postman_collection.json`](postman/DocTemplateEngineDemo.postman_collection.json)).
2. Buka tab **Body** -> pilih **form-data**:
   - Baris 1: key `file` (ubah tipe dropdown di kanan key dari `Text` menjadi **`File`**), lalu pilih file `.docx` atau `.xlsx` Anda.
   - Baris 2: key `data` (tipe `Text`), tempel langsung JSON dari `data/payload.json` tanpa escape tambahan.
   - Baris 3 (opsional): key `output` (tipe `Text`), isi `pdf` jika ingin hasil PDF (jika tidak diisi, server otomatis mengembalikan `.docx`/`.xlsx` asli).
3. Klik panah di sebelah tombol **Send** -> pilih **Send and Download** untuk langsung menyimpan file hasil.

#### Contoh 2: `curl` (3 Baris)

```bash
# Unduh hasil .docx/.xlsx asli
curl --noproxy 127.0.0.1 -f -X POST http://127.0.0.1:3000/api/generate \
  -F "file=@template_invoice.docx" \
  -F "data=<data/payload.json" \
  -o hasil_invoice.docx

# Unduh hasil PDF
curl --noproxy 127.0.0.1 -f -X POST http://127.0.0.1:3000/api/generate \
  -F "file=@template_invoice.xlsx" \
  -F "data=<data/payload.json" \
  -F "output=pdf" \
  -o hasil_invoice.pdf

# DOCX Merge (Cover + Lampiran) lewat form-data
curl --noproxy 127.0.0.1 -f -X POST http://127.0.0.1:3000/api/generate \
  -F "file=@template_cover.docx" \
  -F "attachments=@template_lampiran.docx" \
  -F "data=<data/payload.json" \
  -F "output=pdf" \
  -o hasil_gabungan.pdf
```

#### Contoh 3: JavaScript (`fetch` + `FormData` + `Blob`)

```javascript
const form = new FormData();
form.append("file", templateBlob, "template_invoice.docx");
form.append("data", JSON.stringify(payloadObj));
form.append("output", "pdf"); // atau "binary" untuk file .docx/.xlsx asli

const res = await fetch("http://127.0.0.1:3000/api/generate", {
  method: "POST",
  body: form
});

if (!res.ok) {
  throw new Error(`HTTP ${res.status}: ${await res.text()}`);
}
const resultBlob = await res.blob();
```

#### Contoh 4: PowerShell (Windows, `MultipartFormDataContent`)

```powershell
Add-Type -AssemblyName System.Net.Http
$handler = New-Object System.Net.Http.HttpClientHandler
$handler.UseProxy = $false
$client = New-Object System.Net.Http.HttpClient($handler)

$form = New-Object System.Net.Http.MultipartFormDataContent
$fileBytes = [IO.File]::ReadAllBytes("template_invoice.docx")
$fileContent = [System.Net.Http.ByteArrayContent]::new($fileBytes)
$form.Add($fileContent, "file", "template_invoice.docx")

$jsonStr = [IO.File]::ReadAllText((Resolve-Path "data/payload.json"))
$form.Add((New-Object System.Net.Http.StringContent($jsonStr, [Text.Encoding]::UTF8, "application/json")), "data")
$form.Add((New-Object System.Net.Http.StringContent("binary")), "output")

$resp = $client.PostAsync("http://127.0.0.1:3000/api/generate", $form).Result
if (-not $resp.IsSuccessStatusCode) {
  throw $resp.Content.ReadAsStringAsync().Result
}
[IO.File]::WriteAllBytes("hasil_invoice.docx", $resp.Content.ReadAsByteArrayAsync().Result)
```

---

### Alur Alternatif & Endpoint Lanjutan (JSON Base64 / Playground)

Jika sistem Anda mewajibkan request `application/json` (bukan `multipart/form-data`), gunakan alur 3 langkah dengan `/api/templates/{file}`, `payload` string JSON, dan `/api/render-upload` atau `/api/render` di bawah ini.

### Langkah 1: Mengambil atau Menyiapkan File Template

#### Cek Kesiapan Server & Preset (`GET /healthz`, `GET /api/presets`)

```powershell
Invoke-RestMethod "http://127.0.0.1:3000/healthz"
$presets = Invoke-RestMethod "http://127.0.0.1:3000/api/presets"
```

```bash
curl --noproxy 127.0.0.1 http://127.0.0.1:3000/healthz
curl --noproxy 127.0.0.1 http://127.0.0.1:3000/api/presets
```

#### Unduh Template Bawaan (`GET /api/templates/{file}`)

| Nilai `{file}` | Content-Type | Keterangan |
|---|---|---|
| `template_invoice.docx` | `application/vnd.openxmlformats-officedocument.wordprocessingml.document` | Template faktur Word dengan tabel loop `$Ulang_Grup{items.*}` |
| `template_cover.docx` | `application/vnd.openxmlformats-officedocument.wordprocessingml.document` | Template sampul Word dengan placeholder logo dan skalar |
| `template_lampiran.docx` | `application/vnd.openxmlformats-officedocument.wordprocessingml.document` | Template lampiran Word |
| `template_invoice.xlsx` | `application/vnd.openxmlformats-officedocument.spreadsheetml.sheet` | Template Excel dengan baris loop dan rumus `C4*D4`, `SUM(E4:E4)` |
| `template_invoice.txt` | `text/plain; charset=utf-8` | Template teks polos dengan blok `$Mulai_Ulang{items}` |
| `template_invoice.csv` | `text/csv; charset=utf-8` | Template CSV RFC 4180 |
| `template_report.xml` | `application/xml; charset=utf-8` | Template XML dengan loop bersarang `cabang` dan `produk` |
| `payload.json` | `application/json; charset=utf-8` | Contoh data JSON lengkap |
| `semua_template.zip` | `application/zip` | Paket ZIP berisi seluruh 8 berkas di atas |

```powershell
Invoke-WebRequest "http://127.0.0.1:3000/api/templates/template_invoice.docx" -OutFile "template_invoice.docx"
Invoke-WebRequest "http://127.0.0.1:3000/api/templates/semua_template.zip" -OutFile "semua_template.zip"
```

```bash
curl --noproxy 127.0.0.1 -o template_invoice.docx http://127.0.0.1:3000/api/templates/template_invoice.docx
curl --noproxy 127.0.0.1 -o semua_template.zip http://127.0.0.1:3000/api/templates/semua_template.zip
```

#### Menyiapkan File Lokal sebagai Base64

Endpoint `POST /api/render-upload` mendukung ekstensi `.docx`, `.xlsx`, `.txt`, `.csv`, `.xml`, `.json`, `.html`, dan `.htm` dengan batas total body JSON `24 MB` (`FrameworkBuilder::with_body_limit(24 * 1024 * 1024)`). Server menerima Base64 mentah maupun Data URL `data:...;base64,`.

```powershell
$fileBase64 = [Convert]::ToBase64String([IO.File]::ReadAllBytes("template_invoice.docx"))
```

```bash
FILE_B64=$(base64 -w 0 template_invoice.docx)
```

```javascript
import fs from "node:fs";
const fileBase64 = fs.readFileSync("template_invoice.docx").toString("base64");
```

### Langkah 2: Menyusun Data JSON (`payload`)

#### Struktur `GenerationPayload`

Data pengisi placeholder memakai objek `scalars` untuk nilai tunggal (`${nama_field}`) dan `groups` untuk array perulangan (`$Ulang_Grup{items.*}` / `$Mulai_Ulang{items}`), seperti pada `data/payload.json`:

```json
{
  "scalars": {
    "no_dokumen": "INV/2026/12/001",
    "tanggal": "06 Desember 2026",
    "perusahaan": "PT Nusantara Teknologi & Solusi",
    "pelanggan": "CV Maju Jaya, Jakarta",
    "catatan": "Pembayaran maksimal 14 hari kerja."
  },
  "groups": {
    "items": [
      {
        "no": "1",
        "nama": "Lisensi Doc Engine Pro & Support",
        "qty": "2",
        "harga": "1500000",
        "subtotal": "3000000"
      },
      {
        "no": "2",
        "nama": "Modul Konversi PDF, Batch & CLI",
        "qty": "5",
        "harga": "350000",
        "subtotal": "1750000"
      }
    ]
  }
}
```

#### Aturan Wajib: `payload` Harus String JSON

Field `payload` pada body request wajib bertipe **string**, bukan objek JSON langsung (`GenerationPayload::from_json_str`).

- **Benar:**
  ```json
  {
    "payload": "{\"scalars\":{\"no_dokumen\":\"INV-001\"},\"groups\":{\"items\":[]}}"
  }
  ```
- **Salah (ditolak dengan HTTP 422):**
  ```json
  {
    "payload": { "scalars": { "no_dokumen": "INV-001" } }
  }
  ```

#### Gambar dan Logo In-Memory

Server memanggil `payload.disallow_disk_images()`, sehingga pembacaan gambar dari disk lokal dinonaktifkan. Untuk menyisipkan gambar pada token `${Gambar[logo, 18x18]}`:

- Set `"include_logo": true` untuk memakai logo PNG bawaan pada key `logo`, atau
- Kirim logo sendiri melalui `"custom_logo_base64"` dan `"custom_logo_ext"` (`"png"` atau `"jpeg"`).

### Langkah 3: Mengirim File + JSON untuk Mengunduh Hasil Generate

#### Skema `POST /api/render-upload` (`UploadRenderRequest`)

| Field | Tipe | Wajib | Keterangan |
|---|---|---|---|
| `mode` | `string \| null` | Tidak | `null` untuk file tunggal, atau `"docx_merge"` untuk gabungan sampul + lampiran |
| `filename` | `string` | Ya | Nama file beserta ekstensi (`.docx`, `.xlsx`, `.txt`, `.csv`, `.xml`, `.json`, `.html`, `.htm`) |
| `file_base64` | `string` | Ya | Isi file dalam Base64 |
| `attachments` | `UploadedFile[]` | Tidak | Opsional untuk `docx_merge`: array `{ "filename": "...", "file_base64": "..." }` |
| `payload` | `string` | Ya | String JSON `GenerationPayload` |
| `output_kind` | `string` | Tidak | `"binary"`, `"pdf"`, `"inspect_xml"`, atau `"text"` (default `"text"`) |
| `include_logo` | `bool` | Tidak | Default `true` |
| `custom_logo_base64` | `string \| null` | Tidak | Logo PNG/JPEG Base64 untuk key `logo` |
| `custom_logo_ext` | `string \| null` | Tidak | `"png"` atau `"jpeg"` |

#### Memilih Format Keluaran (`output_kind`)

| `output_kind` | Format Input | Keluaran & Content-Type | Header `Content-Disposition` |
|---|---|---|---|
| `"binary"` | `.docx` | File Word terisi data (`...wordprocessingml.document`) | `attachment; filename="rendered_<nama>"` |
| `"binary"` | `.xlsx` | File Excel terisi data (`...spreadsheetml.sheet`) | `attachment; filename="rendered_<nama>"` |
| `"binary"` | `.txt` / `.csv` / `.xml` / `.json` / `.html` | File teks terisi data | `attachment; filename="rendered_<nama>"` |
| `"pdf"` | `.docx` / `.xlsx` / `docx_merge` | PDF Pure-Rust (`application/pdf`) | `inline; filename="rendered_<nama>.pdf"` |
| `"inspect_xml"` | `.docx` / `.xlsx` | XML internal hasil render (`application/xml; charset=utf-8`) | Tidak ada |
| `"text"` (default) | `.txt` / `.csv` / `.xml` | Teks langsung pada response body | Tidak ada |

Pada mode `.docx`, `.xlsx`, dan `docx_merge`, nilai selain `"pdf"` dan `"inspect_xml"` juga mengembalikan file biner (`binary`).

#### Contoh PowerShell (Unduh `.docx` dan `.pdf`)

```powershell
Add-Type -AssemblyName System.Net.Http
$handler = New-Object System.Net.Http.HttpClientHandler
$handler.UseProxy = $false
$client = New-Object System.Net.Http.HttpClient($handler)

$fileB64 = [Convert]::ToBase64String([IO.File]::ReadAllBytes("template_invoice.docx"))
$payloadStr = [IO.File]::ReadAllText((Resolve-Path "data/payload.json"))

function Invoke-GenerateFile {
  param([string]$OutputKind, [string]$OutPath)

  $body = @{
    mode         = $null
    filename     = "template_invoice.docx"
    file_base64  = $fileB64
    attachments  = @()
    payload      = $payloadStr
    output_kind  = $OutputKind
    include_logo = $true
  } | ConvertTo-Json -Compress

  $content = New-Object System.Net.Http.StringContent($body, [Text.Encoding]::UTF8, "application/json")
  $resp = $client.PostAsync("http://127.0.0.1:3000/api/render-upload", $content).Result
  if (-not $resp.IsSuccessStatusCode) {
    throw "HTTP $([int]$resp.StatusCode): $($resp.Content.ReadAsStringAsync().Result)"
  }
  $bytes = $resp.Content.ReadAsByteArrayAsync().Result
  [IO.File]::WriteAllBytes($OutPath, $bytes)
  $ms = ($resp.Headers.GetValues("X-Render-Ms") | Select-Object -First 1)
  Write-Host "Tersimpan: $OutPath ($($bytes.Length) byte, $ms ms)"
}

Invoke-GenerateFile -OutputKind "binary" -OutPath "hasil_invoice.docx"
Invoke-GenerateFile -OutputKind "pdf"    -OutPath "hasil_invoice.pdf"
```

#### Contoh `curl` + `jq` (Linux / macOS / Git Bash)

Ganti `"output_kind": "binary"` ke `"pdf"` jika menginginkan PDF:

```bash
FILE_B64=$(base64 -w 0 template_invoice.xlsx)
PAYLOAD_JSON=$(cat data/payload.json)

jq -n \
  --arg fn "template_invoice.xlsx" \
  --arg b64 "$FILE_B64" \
  --arg p "$PAYLOAD_JSON" \
  '{mode: null, filename: $fn, file_base64: $b64, attachments: [], payload: $p, output_kind: "binary", include_logo: true}' \
| curl --noproxy 127.0.0.1 -f -X POST http://127.0.0.1:3000/api/render-upload \
    -H "Content-Type: application/json" \
    --data-binary @- \
    -o hasil_invoice.xlsx
```

#### Contoh JavaScript (`fetch` di Node.js 18+)

```javascript
import fs from "node:fs";

const fileBase64 = fs.readFileSync("template_invoice.docx").toString("base64");
const payloadStr = fs.readFileSync("data/payload.json", "utf8");

const res = await fetch("http://127.0.0.1:3000/api/render-upload", {
  method: "POST",
  headers: { "Content-Type": "application/json" },
  body: JSON.stringify({
    mode: null,
    filename: "template_invoice.docx",
    file_base64: fileBase64,
    attachments: [],
    payload: payloadStr,
    output_kind: "binary",
    include_logo: true
  })
});

if (!res.ok) {
  throw new Error(`HTTP ${res.status}: ${await res.text()}`);
}

const outBuffer = Buffer.from(await res.arrayBuffer());
fs.writeFileSync("hasil_invoice.docx", outBuffer);
console.log(
  "Selesai:",
  res.headers.get("x-render-ms"),
  "ms,",
  res.headers.get("x-output-bytes"),
  "byte"
);
```

#### Menggabungkan Cover + Multi-Lampiran `.docx` (`mode: "docx_merge"`)

Untuk menggabungkan 1 file sampul `.docx` dengan 1 atau lebih lampiran `.docx` menjadi satu `.docx` atau `.pdf`, kirim sampul di `file_base64` dan daftar lampiran pada `attachments`:

```powershell
$coverB64 = [Convert]::ToBase64String([IO.File]::ReadAllBytes("template_cover.docx"))
$lamp1B64 = [Convert]::ToBase64String([IO.File]::ReadAllBytes("template_lampiran.docx"))
$payloadStr = [IO.File]::ReadAllText((Resolve-Path "data/payload.json"))

$body = @{
  mode        = "docx_merge"
  filename    = "template_cover.docx"
  file_base64 = $coverB64
  attachments = @(
    @{ filename = "lampiran_1.docx"; file_base64 = $lamp1B64 }
  )
  payload     = $payloadStr
  output_kind = "binary"
  include_logo = $true
} | ConvertTo-Json -Depth 4 -Compress
```

### Cara Cepat Pakai Postman

#### Opsi 1: Import Koleksi Postman v2.1

1. Buka Postman lalu klik **Import** dan pilih [`postman/DocTemplateEngineDemo.postman_collection.json`](postman/DocTemplateEngineDemo.postman_collection.json).
2. Jalankan request **`02. Ambil Presets & Isi Variabel Otomatis (/api/presets)`** agar variabel `payloadJsonStr`, `docxXmlStr`, `coverXmlStr`, `xlsxXmlStr`, dan `txtTplStr` terisi otomatis dari server aktif (nilai bawaan sudah tersedia meski belum dipanggil).
3. Untuk menguji upload file `.docx`/`.xlsx` via `/api/render-upload` atau `/api/extract-xml`, jalankan **`03a`**, **`03b`**, dan **`03c`** sekali sehingga `sampleDocxBase64`, `sampleCoverBase64`, dan `sampleXlsxBase64` terisi otomatis oleh *Post-response script*.
4. Jalankan request **`04`** sampai **`12`**. Untuk mengunduh file hasil (`.pdf`, `.docx`, `.xlsx`, `.zip`), klik panah di sebelah **Send** lalu pilih **Send and Download**.

> **Catatan variabel raw JSON:** pada koleksi ini, `{{payloadJsonStr}}`, `{{docxXmlStr}}`, `{{coverXmlStr}}`, dan `{{xlsxXmlStr}}` ditulis **tanpa tanda kutip ganda** di luar kurung kurawal karena nilainya sudah berupa string JSON lengkap (`"..."`). Sebaliknya, `"{{sampleDocxBase64}}"`, `"{{sampleCoverBase64}}"`, dan `"{{sampleXlsxBase64}}"` **memakai tanda kutip** karena isinya Base64 mentah.

#### Opsi 2: Request Manual di Postman

1. Atur **Method**: `POST`, **URL**: `http://127.0.0.1:3000/api/render-upload` (atau `/api/render`).
2. Di **Headers**, atur `Content-Type` = `application/json`.
3. Di tab **Scripts -> Pre-request**, tambahkan script ini agar `payload` dapat ditulis sebagai objek JavaScript biasa tanpa escape manual:
   ```javascript
   const data = {
     scalars: {
       no_dokumen: "INV/2026/12/001",
       perusahaan: "PT Nusantara Teknologi & Solusi",
       pelanggan: "CV Maju Jaya, Jakarta"
     },
     groups: {
       items: [
         { no: "1", nama: "Lisensi Doc Engine Pro", qty: "2", harga: "1500000", subtotal: "3000000" }
       ]
     }
   };
   pm.environment.set("payloadStr", JSON.stringify(JSON.stringify(data)));
   ```
4. Di **Body -> raw -> JSON**, isi:
   ```json
   {
     "mode": null,
     "filename": "template_invoice.docx",
     "file_base64": "<BASE64_FILE_DOCX>",
     "attachments": [],
     "payload": {{payloadStr}},
     "output_kind": "binary",
     "include_logo": true
   }
   ```
5. Klik panah di sebelah **Send** -> **Send and Download** untuk langsung menyimpan berkas hasil. Jika `127.0.0.1:3000` terblokir proxy kantor di Windows, buka **Postman Settings -> Proxy** lalu matikan **Use system proxy**.

### Endpoint Pendukung (`/api/render`, `/api/preview-template`, `/api/extract-xml`, `/api/template-download`)

- **Render XML atau Teks Langsung (`POST /api/render`):** gunakan saat template berupa XML internal (`word/document.xml` untuk `docx`/`docx_merge`, `xl/worksheets/sheet1.xml` untuk `xlsx`) atau string `txt`, `csv`, `xml`. Field `RenderRequest`: `mode` (`"docx"`, `"docx_merge"`, `"xlsx"`, `"txt"`, `"csv"`, `"xml"`), `template`, `cover_template`, `cover_base64`, `attachments` (`MergePart[]`), `payload` (string JSON), `output_kind`, `include_logo`, `custom_logo_base64`, `custom_logo_ext`.

  ```powershell
  $presets = $client.GetStringAsync("http://127.0.0.1:3000/api/presets").Result | ConvertFrom-Json
  $body = @{
    mode         = "xlsx"
    template     = $presets.templates.xlsx
    payload      = $presets.payload
    output_kind  = "pdf"
    include_logo = $false
  } | ConvertTo-Json -Compress
  ```

- **Pratinjau PDF Template Mentah (`POST /api/preview-template`):** mengonversi template mentah sebelum diisi `payload` menjadi PDF Pure-Rust (`format`: `"docx"`, `"xlsx"`, atau `"docx_merge"`, plus `file_base64` / `template_xml` / `cover_xml` / `attachments`).
- **Ekstrak XML Internal (`POST /api/extract-xml`):** menerima `{"format": "docx" | "xlsx", "file_base64": "..."}` dan mengembalikan `word/document.xml` atau `xl/worksheets/sheet1.xml`.
- **Kemas XML ke `.docx`/`.xlsx` (`POST /api/template-download`):** menerima `{"mode": "docx" | "docx_merge" | "xlsx" | "txt" | "csv" | "xml", "part": "main" | "cover", "template": null | "..."}` dan mengembalikan file arsip siap unduh.

### Membaca Respons, Kode Error, dan Troubleshooting Cepat

#### Header Respons Sukses (`200 OK`)

| Header | Contoh Nilai | Fungsi |
|---|---|---|
| `Content-Type` | `application/pdf` atau MIME `.docx`/`.xlsx` | Jenis berkas hasil generate |
| `Content-Disposition` | `attachment; filename="rendered_template_invoice.docx"` | Nama berkas unduhan (`binary` atau `pdf`) |
| `X-Render-Ms` | `22.03` | Waktu proses render server dalam milidetik |
| `X-Output-Bytes` | `31909` | Ukuran berkas hasil dalam byte |
| `Cache-Control` | `no-store` | Mencegah cache hasil lama |

#### Kode Status Error

| Status | Format Body | Penyebab Umum |
|---|---|---|
| `400 Bad Request` | `{"error": "..."}` | `file_base64` kosong/tidak sah, `payload` JSON tidak valid, atau ekstensi file tidak didukung |
| `404 Not Found` | `{"error": "Template tidak ditemukan."}` | Nama file pada `/api/templates/{file}` tidak dikenal |
| `422 Unprocessable Entity` | `{"error": "..."}` atau teks deserialisasi Axum | Tipe field JSON salah (misalnya `payload` dikirim sebagai objek, bukan string) atau sintaks template/XML rusak |
| `500 Internal Server Error` | `{"error": "..."}` | Task render atau pengemasan arsip gagal |

#### Checklist Anti-Gagal

1. **`data` vs `payload`:** di `/api/generate` (`multipart/form-data`), kirim JSON biasa apa adanya pada field `data`. Di endpoint JSON (`/api/render-upload` & `/api/render`), field `payload` harus berupa **string JSON**; di PowerShell 5.1, gunakan `[IO.File]::ReadAllText(...)` alih-alih `Get-Content -Raw` agar string tidak membawa properti ETS saat masuk ke `ConvertTo-Json`.
2. **Ekstensi yang didukung `/api/generate` & `/api/render-upload`:** `.docx`, `.xlsx`, `.txt`, `.csv`, `.xml`, `.json`, `.html`, `.htm`.
3. **Koneksi localhost terkena proxy Windows:** tambahkan `--noproxy 127.0.0.1` pada `curl` atau `$handler.UseProxy = $false` pada `System.Net.Http.HttpClient`.
4. **Placeholder `${Gambar[logo, 18x18]}` tidak muncul:** pastikan `include_logo` bernilai `true` (atau sertakan `custom_logo_base64` dan `custom_logo_ext`) serta nama token di template tepat `logo`.

## Struktur Proyek

```text
DocTemplateEngineDemo/
├── Cargo.toml                  # Konfigurasi paket dan dependensi crate
├── proa.config.rs              # Konfigurasi proyek Proa
├── proa.lock.json              # Lockfile komponen Proa
├── .github/
│   └── workflows/
│       └── pages.yml           # Workflow GitHub Actions untuk build WASM & deploy GitHub Pages
├── wasm-playground/
│   ├── Cargo.toml              # Crate companion wasm32-unknown-unknown (doc-template-engine WASM)
│   └── src/
│       └── lib.rs              # Ekspos API #[wasm_bindgen] untuk berjalan penuh di GitHub Pages
├── postman/
│   └── DocTemplateEngineDemo.postman_collection.json # Koleksi Postman v2.1 siap import
├── data/
│   └── payload.json            # Contoh data scalars, groups, dan sub_groups
├── public/
│   ├── styles.css              # Stylesheet Office Ribbon, grid, tema terang & gelap
│   ├── visual_editors.js       # Editor visual Word (Writer) & Excel (Calc) + OOXML parser
│   ├── wasm_adapter.js         # Interceptor fetch /api/* ke modul WASM khusus mode GitHub Pages
│   └── playground.js           # Logika interaktif tab, Ribbon, upload, download, dan pratinjau
└── src/
    ├── main.rs                 # Entrypoint Tokio & Proa server
    ├── config.rs               # Konfigurasi PROA_HOST, PORT, PROA_BASE_PATH
    ├── app.rs                  # AppState aplikasi
    ├── error.rs                # Pemetaan AppError ke HTTP response
    ├── routes.rs               # Definisi router FrameworkBuilder Proa
    ├── static_assets.rs        # Layanan berkas statis /static
    ├── templates.rs            # Pembuat arsip DOCX/XLSX in-memory & logo PNG
    ├── layouts/
    │   └── root.rs             # RootDocument layout (proa::html!)
    ├── pages/
    │   └── home.rs             # Halaman playground (proa::html_sync!)
    └── endpoints/
        ├── health.rs           # Endpoint /healthz dan /readyz
        └── playground.rs       # Handler presets, preview-template, extract-xml, render, upload, download
```
