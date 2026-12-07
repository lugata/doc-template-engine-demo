use axum::response::IntoResponse;
use proa::axum::RouteResponse;
use proa::{html_sync, DataLoader, WebContext, WebRenderSync, WriteError};

use crate::error::AppError;
use crate::layouts::RootDocument;

#[derive(Debug, Clone, Copy)]
pub struct HomePage;

impl<L: DataLoader> WebRenderSync<L> for HomePage {
    fn render(self, cx: &mut WebContext<L>) -> Result<(), WriteError> {
        let scalar_examples = "${no_dokumen}\n${perusahaan}\n${Gambar[logo, 18x18]}";
        let text_loop_examples = "$Mulai_Ulang{items}\n- ${no}: ${nama}\n$Akhir_Ulang\n\n<!-- $Ulang_Grup{cabang} --> ... <!-- $Akhir_Ulang -->";
        let row_loop_examples = "$Ulang_Grup{items.no}\n$Ulang_Grup{items.nama}\n<f>C4*D4</f> dan <f>SUM(E4:E4)</f>";

        html_sync! {
            <header class="site-header">
                <div class="header-folio-rule" aria-hidden="true"></div>
                <div class="container header-inner">
                    <div class="brand-block">
                        <h1 class="brand-title">"Doc Template Engine"</h1>
                        <p class="brand-sub">
                            "Live Playground Proa (v0.1.1) : pratinjau template DOCX/XLSX langsung, tambah & gabung lampiran, unggah file sendiri, dan render hasil."
                        </p>
                    </div>
                    <div class="header-actions">
                        <button
                            type="button"
                            id="btn-syntax"
                            class="btn"
                            aria-expanded="false"
                            aria-controls="syntax-drawer"
                        >
                            "Referensi Sintaks"
                        </button>
                        <button type="button" id="btn-theme" class="btn" aria-pressed="false">
                            "Mode Gelap"
                        </button>
                    </div>
                </div>
            </header>
            <section
                id="syntax-drawer"
                class="syntax-drawer"
                aria-label="Referensi Sintaks Placeholder"
                hidden
            >
                <div class="container">
                    <div class="drawer-header">
                        <h2 class="drawer-title">"Referensi Sintaks Placeholder"</h2>
                        <button
                            type="button"
                            id="btn-close-syntax"
                            class="btn btn-compact"
                            aria-label="Tutup referensi sintaks"
                        >
                            "Tutup (Esc)"
                        </button>
                    </div>
                    <div class="syntax-grid">
                        <div class="syntax-card">
                            <h3>"Skalar & Gambar In-Memory"</h3>
                            <p>
                                "Substitusi nilai tunggal dari objek scalars serta gambar PNG/JPEG dari image_blobs atau images."
                            </p>
                            <pre>{scalar_examples}</pre>
                        </div>
                        <div class="syntax-card">
                            <h3>"Loop Blok Teks & XML"</h3>
                            <p>
                                "Pengulangan baris dan sub-grup bersarang pada TextEngine (TXT dan XML entity escaping otomatis)."
                            </p>
                            <pre>{text_loop_examples}</pre>
                        </div>
                        <div class="syntax-card">
                            <h3>"Loop Baris CSV, DOCX & XLSX"</h3>
                            <p>
                                "Ekspansi baris tabel Word, baris CSV RFC 4180, dan pergeseran formula Excel dinamis."
                            </p>
                            <pre>{row_loop_examples}</pre>
                        </div>
                    </div>
                </div>
            </section>
            <main>
                <div class="container">
                    <section class="mode-deck" aria-label="Pemilihan format dokumen">
                        <div class="tablist" role="tablist" aria-label="Pilih mode format dokumen">
                            <button
                                type="button"
                                role="tab"
                                class="tab-btn"
                                id="tab-docx"
                                data-mode="docx"
                                aria-selected="true"
                            >
                                <span class="tab-code">"DOCX"</span>
                                <span class="tab-meta">"Word Engine"</span>
                            </button>
                            <button
                                type="button"
                                role="tab"
                                class="tab-btn"
                                id="tab-docx_merge"
                                data-mode="docx_merge"
                                aria-selected="false"
                            >
                                <span class="tab-code">"DOCX Merge"</span>
                                <span class="tab-meta">"Cover + Lampiran"</span>
                            </button>
                            <button
                                type="button"
                                role="tab"
                                class="tab-btn"
                                id="tab-xlsx"
                                data-mode="xlsx"
                                aria-selected="false"
                            >
                                <span class="tab-code">"XLSX"</span>
                                <span class="tab-meta">"Formula Shift"</span>
                            </button>
                            <button
                                type="button"
                                role="tab"
                                class="tab-btn"
                                id="tab-txt"
                                data-mode="txt"
                                aria-selected="false"
                            >
                                <span class="tab-code">"TXT"</span>
                                <span class="tab-meta">"TextEngine"</span>
                            </button>
                            <button
                                type="button"
                                role="tab"
                                class="tab-btn"
                                id="tab-csv"
                                data-mode="csv"
                                aria-selected="false"
                            >
                                <span class="tab-code">"CSV"</span>
                                <span class="tab-meta">"RFC 4180"</span>
                            </button>
                            <button
                                type="button"
                                role="tab"
                                class="tab-btn"
                                id="tab-xml"
                                data-mode="xml"
                                aria-selected="false"
                            >
                                <span class="tab-code">"XML"</span>
                                <span class="tab-meta">"Nested Loop"</span>
                            </button>
                        </div>
                        <div class="context-bar">
                            <p id="mode-summary" class="context-summary">
                                "DocxEngine mengekspansi baris tabel Word, menyematkan gambar PNG/JPEG in-memory, dan merender PDF Pure-Rust."
                            </p>
                        </div>
                    </section>
                    <section
                        class="workbench"
                        aria-label="Area studio template dan pratinjau hasil"
                    >
                        <div class="pane-column">
                            <article class="sheet">
                                <div class="sheet-head">
                                    <h2 class="sheet-label">"Template Dokumen"</h2>
                                    <div
                                        class="segmented"
                                        role="group"
                                        aria-label="Pilih tampilan template"
                                    >
                                        <button
                                            type="button"
                                            id="btn-src-visual"
                                            class="seg-btn"
                                            aria-pressed="false"
                                            hidden
                                        >
                                            "Editor Visual"
                                        </button>
                                        <button
                                            type="button"
                                            id="btn-src-preview"
                                            class="seg-btn"
                                            aria-pressed="false"
                                            hidden
                                        >
                                            "Pratinjau PDF"
                                        </button>
                                        <button
                                            type="button"
                                            id="btn-src-editor"
                                            class="seg-btn"
                                            aria-pressed="true"
                                        >
                                            "Editor Teks"
                                        </button>
                                        <button
                                            type="button"
                                            id="btn-src-upload"
                                            class="seg-btn"
                                            aria-pressed="false"
                                        >
                                            "Upload File"
                                        </button>
                                    </div>
                                </div>
                                <div id="office-template-bar" class="office-bar" hidden>
                                    <button
                                        type="button"
                                        id="btn-download-tpl"
                                        class="btn btn-compact btn-outline-accent"
                                        hidden
                                    >
                                        "Unduh Template (.docx)"
                                    </button>
                                    <button
                                        type="button"
                                        id="btn-add-appendix"
                                        class="btn btn-compact btn-outline-accent"
                                        hidden
                                    >
                                        "+ Tambah Lampiran"
                                    </button>
                                    <label
                                        id="lbl-add-appendix-file"
                                        for="input-add-appendix-file"
                                        class="btn btn-compact"
                                        hidden
                                    >
                                        "+ Upload Lampiran (.docx)"
                                    </label>
                                    <input
                                        type="file"
                                        id="input-add-appendix-file"
                                        class="sr-only"
                                        accept=".docx"
                                        multiple
                                    />
                                    <button
                                        type="button"
                                        id="btn-download-cover"
                                        class="btn btn-compact"
                                        hidden
                                    >
                                        "Unduh Cover (.docx)"
                                    </button>
                                    <a
                                        id="link-download-zip"
                                        href="/api/templates/semua_template.zip"
                                        download="semua_template.zip"
                                        class="btn btn-compact"
                                    >
                                        "Unduh Paket (.zip)"
                                    </a>
                                </div>
                                <div id="merge-docs-strip" class="merge-strip" hidden>
                                    <div class="merge-strip-head">
                                        <span class="merge-strip-title">
                                            "Susunan Dokumen (Cover + Lampiran)"
                                        </span>
                                        <span class="merge-strip-hint">
                                            "Klik bagian untuk melihat pratinjau atau mengedit langsung."
                                        </span>
                                    </div>
                                    <div id="merge-parts-list" class="merge-parts-list"></div>
                                    <input
                                        type="file"
                                        id="input-replace-part-file"
                                        class="sr-only"
                                        accept=".docx"
                                    />
                                </div>
                                <div id="panel-src-visual" class="sheet-panel visual-panel" hidden>
                                    <div id="visual-docx-wrap" class="visual-wrap" hidden>
                                        <div class="office-titlebar">
                                            <div class="office-title-left">
                                                <span class="office-app-badge office-app-word">
                                                    "WRITER"
                                                </span>
                                                <span
                                                    id="visual-docx-target-label"
                                                    class="sub-label"
                                                >
                                                    "Editor Visual Word"
                                                </span>
                                                <select
                                                    id="word-merge-part-select"
                                                    class="office-select"
                                                    aria-label="Pilih bagian dokumen"
                                                    hidden
                                                ></select>
                                            </div>
                                            <div class="office-title-actions">
                                                <button
                                                    type="button"
                                                    id="btn-word-sync-render"
                                                    class="btn btn-compact btn-outline-accent"
                                                >
                                                    "Terapkan & Render"
                                                </button>
                                                <button
                                                    type="button"
                                                    id="btn-word-fullscreen"
                                                    class="btn btn-compact"
                                                    aria-pressed="false"
                                                >
                                                    "Layar Penuh"
                                                </button>
                                            </div>
                                        </div>
                                        <div id="visual-upload-notice" class="visual-notice" hidden>
                                            <span class="visual-notice-text">
                                                "Anda sedang memakai file .docx unggahan. Muat isi dokumen ke Editor Visual jika ingin mengedit teks/tabelnya langsung."
                                            </span>
                                            <button
                                                type="button"
                                                id="btn-import-upload-visual"
                                                class="btn btn-compact btn-outline-accent"
                                            >
                                                "Muat Isi File ke Editor Visual"
                                            </button>
                                        </div>
                                        <div class="office-ribbon">
                                            <div
                                                class="ribbon-tabs"
                                                role="tablist"
                                                aria-label="Menu Ribbon Word"
                                            >
                                                <button
                                                    type="button"
                                                    role="tab"
                                                    class="ribbon-tab"
                                                    data-word-ribbon="home"
                                                    aria-selected="true"
                                                >
                                                    "Beranda"
                                                </button>
                                                <button
                                                    type="button"
                                                    role="tab"
                                                    class="ribbon-tab"
                                                    data-word-ribbon="insert"
                                                    aria-selected="false"
                                                >
                                                    "Sisipkan"
                                                </button>
                                                <button
                                                    type="button"
                                                    role="tab"
                                                    class="ribbon-tab"
                                                    data-word-ribbon="layout"
                                                    aria-selected="false"
                                                >
                                                    "Tata Letak"
                                                </button>
                                            </div>
                                            <div id="word-ribbon-home" class="ribbon-panel">
                                                <div class="ribbon-group">
                                                    <span class="ribbon-group-label">
                                                        "Riwayat"
                                                    </span>
                                                    <div class="ribbon-row">
                                                        <button
                                                            type="button"
                                                            id="btn-word-undo"
                                                            class="ribbon-btn"
                                                            title="Undo (Ctrl+Z)"
                                                        >
                                                            "Undo"
                                                        </button>
                                                        <button
                                                            type="button"
                                                            id="btn-word-redo"
                                                            class="ribbon-btn"
                                                            title="Redo (Ctrl+Y)"
                                                        >
                                                            "Redo"
                                                        </button>
                                                    </div>
                                                </div>
                                                <div class="ribbon-group">
                                                    <span class="ribbon-group-label">
                                                        "Gaya & Font"
                                                    </span>
                                                    <div class="ribbon-row">
                                                        <select
                                                            id="sel-word-style"
                                                            class="ribbon-select"
                                                            aria-label="Gaya paragraf Word"
                                                        >
                                                            <option value="Normal">"Normal"</option>
                                                            <option value="Heading1">
                                                                "Judul 1"
                                                            </option>
                                                            <option value="Heading2">
                                                                "Judul 2"
                                                            </option>
                                                        </select>
                                                        <select
                                                            id="sel-word-size"
                                                            class="ribbon-select"
                                                            aria-label="Ukuran huruf"
                                                        >
                                                            <option value="">
                                                                "Ukuran Default"
                                                            </option>
                                                            <option value="10">"10 pt"</option>
                                                            <option value="11">"11 pt"</option>
                                                            <option value="12">"12 pt"</option>
                                                            <option value="14">"14 pt"</option>
                                                            <option value="16">"16 pt"</option>
                                                            <option value="18">"18 pt"</option>
                                                            <option value="22">"22 pt"</option>
                                                            <option value="26">"26 pt"</option>
                                                        </select>
                                                        <button
                                                            type="button"
                                                            id="btn-word-bold"
                                                            class="ribbon-btn ribbon-fmt-b"
                                                            aria-pressed="false"
                                                            title="Tebal"
                                                        >
                                                            "B"
                                                        </button>
                                                        <button
                                                            type="button"
                                                            id="btn-word-italic"
                                                            class="ribbon-btn ribbon-fmt-i"
                                                            aria-pressed="false"
                                                            title="Miring"
                                                        >
                                                            "I"
                                                        </button>
                                                        <button
                                                            type="button"
                                                            id="btn-word-underline"
                                                            class="ribbon-btn ribbon-fmt-u"
                                                            aria-pressed="false"
                                                            title="Garis Bawah"
                                                        >
                                                            "U"
                                                        </button>
                                                        <select
                                                            id="sel-word-color"
                                                            class="ribbon-select"
                                                            aria-label="Warna teks"
                                                        >
                                                            <option value="">"Hitam"</option>
                                                            <option value="1E3A5F">
                                                                "Biru Navy"
                                                            </option>
                                                            <option value="8B2635">
                                                                "Merah Tua"
                                                            </option>
                                                            <option value="1F5E3B">
                                                                "Hijau Tua"
                                                            </option>
                                                            <option value="4A4945">
                                                                "Abu Gelap"
                                                            </option>
                                                        </select>
                                                    </div>
                                                </div>
                                                <div class="ribbon-group">
                                                    <span class="ribbon-group-label">
                                                        "Paragraf"
                                                    </span>
                                                    <div class="ribbon-row">
                                                        <button
                                                            type="button"
                                                            class="ribbon-btn"
                                                            data-word-align="left"
                                                            aria-pressed="false"
                                                        >
                                                            "Kiri"
                                                        </button>
                                                        <button
                                                            type="button"
                                                            class="ribbon-btn"
                                                            data-word-align="center"
                                                            aria-pressed="false"
                                                        >
                                                            "Tengah"
                                                        </button>
                                                        <button
                                                            type="button"
                                                            class="ribbon-btn"
                                                            data-word-align="right"
                                                            aria-pressed="false"
                                                        >
                                                            "Kanan"
                                                        </button>
                                                        <button
                                                            type="button"
                                                            class="ribbon-btn"
                                                            data-word-align="both"
                                                            aria-pressed="false"
                                                        >
                                                            "Rata"
                                                        </button>
                                                    </div>
                                                </div>
                                                <div class="ribbon-group">
                                                    <span class="ribbon-group-label">
                                                        "Blok Aktif"
                                                    </span>
                                                    <div class="ribbon-row">
                                                        <button
                                                            type="button"
                                                            id="btn-word-up"
                                                            class="ribbon-btn"
                                                        >
                                                            "Naik"
                                                        </button>
                                                        <button
                                                            type="button"
                                                            id="btn-word-down"
                                                            class="ribbon-btn"
                                                        >
                                                            "Turun"
                                                        </button>
                                                        <button
                                                            type="button"
                                                            id="btn-word-dup"
                                                            class="ribbon-btn"
                                                        >
                                                            "Duplikat"
                                                        </button>
                                                        <button
                                                            type="button"
                                                            id="btn-word-del"
                                                            class="ribbon-btn"
                                                        >
                                                            "Hapus"
                                                        </button>
                                                    </div>
                                                </div>
                                            </div>
                                            <div
                                                id="word-ribbon-insert"
                                                class="ribbon-panel"
                                                hidden
                                            >
                                                <div class="ribbon-group">
                                                    <span class="ribbon-group-label">
                                                        "Elemen Dokumen"
                                                    </span>
                                                    <div class="ribbon-row">
                                                        <button
                                                            type="button"
                                                            id="btn-word-add-heading"
                                                            class="ribbon-btn"
                                                        >
                                                            "+ Judul"
                                                        </button>
                                                        <button
                                                            type="button"
                                                            id="btn-word-add-para"
                                                            class="ribbon-btn"
                                                        >
                                                            "+ Paragraf"
                                                        </button>
                                                        <button
                                                            type="button"
                                                            id="btn-word-add-table"
                                                            class="ribbon-btn"
                                                        >
                                                            "+ Tabel"
                                                        </button>
                                                        <button
                                                            type="button"
                                                            id="btn-word-add-logo"
                                                            class="ribbon-btn"
                                                        >
                                                            "+ Logo"
                                                        </button>
                                                    </div>
                                                </div>
                                                <div
                                                    id="word-table-ribbon-group"
                                                    class="ribbon-group"
                                                >
                                                    <span class="ribbon-group-label">
                                                        "Tabel Aktif"
                                                    </span>
                                                    <div class="ribbon-row">
                                                        <button
                                                            type="button"
                                                            id="btn-word-tbl-add-row"
                                                            class="ribbon-btn"
                                                        >
                                                            "+ Baris"
                                                        </button>
                                                        <button
                                                            type="button"
                                                            id="btn-word-tbl-del-row"
                                                            class="ribbon-btn"
                                                        >
                                                            "Hapus Baris"
                                                        </button>
                                                        <button
                                                            type="button"
                                                            id="btn-word-tbl-add-col"
                                                            class="ribbon-btn"
                                                        >
                                                            "+ Kolom"
                                                        </button>
                                                        <button
                                                            type="button"
                                                            id="btn-word-tbl-del-col"
                                                            class="ribbon-btn"
                                                        >
                                                            "Hapus Kolom"
                                                        </button>
                                                        <button
                                                            type="button"
                                                            id="btn-word-tbl-shade"
                                                            class="ribbon-btn"
                                                            aria-pressed="false"
                                                        >
                                                            "Latar Header"
                                                        </button>
                                                    </div>
                                                </div>
                                                <div class="ribbon-group ribbon-group-wide">
                                                    <span class="ribbon-group-label">
                                                        "Sisipkan Token"
                                                    </span>
                                                    <div id="visual-word-chips" class="chips-row"></div>
                                                </div>
                                            </div>
                                            <div
                                                id="word-ribbon-layout"
                                                class="ribbon-panel"
                                                hidden
                                            >
                                                <div class="ribbon-group">
                                                    <span class="ribbon-group-label">
                                                        "Orientasi Halaman"
                                                    </span>
                                                    <div class="ribbon-row">
                                                        <button
                                                            type="button"
                                                            class="ribbon-btn"
                                                            data-word-orient="portrait"
                                                            aria-pressed="true"
                                                        >
                                                            "Potret A4"
                                                        </button>
                                                        <button
                                                            type="button"
                                                            class="ribbon-btn"
                                                            data-word-orient="landscape"
                                                            aria-pressed="false"
                                                        >
                                                            "Lanskap A4"
                                                        </button>
                                                    </div>
                                                </div>
                                                <div class="ribbon-group">
                                                    <span class="ribbon-group-label">"Margin"</span>
                                                    <div class="ribbon-row">
                                                        <button
                                                            type="button"
                                                            class="ribbon-btn"
                                                            data-word-margin="normal"
                                                            aria-pressed="true"
                                                        >
                                                            "Normal 2.5 cm"
                                                        </button>
                                                        <button
                                                            type="button"
                                                            class="ribbon-btn"
                                                            data-word-margin="narrow"
                                                            aria-pressed="false"
                                                        >
                                                            "Sempit 1.3 cm"
                                                        </button>
                                                        <button
                                                            type="button"
                                                            class="ribbon-btn"
                                                            data-word-margin="wide"
                                                            aria-pressed="false"
                                                        >
                                                            "Lebar 3.8 cm"
                                                        </button>
                                                    </div>
                                                </div>
                                            </div>
                                        </div>
                                        <div class="word-stage">
                                            <div
                                                id="word-ruler"
                                                class="word-ruler"
                                                aria-hidden="true"
                                            ></div>
                                            <div
                                                id="visual-word-canvas"
                                                class="word-page margin-normal"
                                                aria-label="Kanvas dokumen Word yang dapat diedit langsung"
                                            ></div>
                                        </div>
                                        <div class="office-statusbar">
                                            <span id="word-status-info" class="status-info">
                                                "Siap"
                                            </span>
                                            <div class="zoom-controls">
                                                <button
                                                    type="button"
                                                    id="btn-word-zoom-out"
                                                    class="ribbon-btn ribbon-btn-xs"
                                                    aria-label="Perkecil halaman"
                                                >
                                                    "-"
                                                </button>
                                                <span id="word-zoom-label" class="zoom-label">
                                                    "100%"
                                                </span>
                                                <button
                                                    type="button"
                                                    id="btn-word-zoom-in"
                                                    class="ribbon-btn ribbon-btn-xs"
                                                    aria-label="Perbesar halaman"
                                                >
                                                    "+"
                                                </button>
                                            </div>
                                        </div>
                                    </div>
                                    <div id="visual-xlsx-wrap" class="visual-wrap" hidden>
                                        <div class="office-titlebar">
                                            <div class="office-title-left">
                                                <span class="office-app-badge office-app-excel">
                                                    "CALC"
                                                </span>
                                                <span
                                                    id="visual-xlsx-target-label"
                                                    class="sub-label"
                                                >
                                                    "Editor Visual Excel (sheet1)"
                                                </span>
                                            </div>
                                            <div class="office-title-actions">
                                                <button
                                                    type="button"
                                                    id="btn-excel-sync-render"
                                                    class="btn btn-compact btn-outline-accent"
                                                >
                                                    "Terapkan & Render"
                                                </button>
                                                <button
                                                    type="button"
                                                    id="btn-excel-fullscreen"
                                                    class="btn btn-compact"
                                                    aria-pressed="false"
                                                >
                                                    "Layar Penuh"
                                                </button>
                                            </div>
                                        </div>
                                        <div
                                            id="visual-xlsx-upload-notice"
                                            class="visual-notice"
                                            hidden
                                        >
                                            <span class="visual-notice-text">
                                                "Anda sedang memakai file .xlsx unggahan. Muat isi sheet1 ke Editor Visual jika ingin mengedit sel dan formula langsung."
                                            </span>
                                            <button
                                                type="button"
                                                id="btn-import-xlsx-visual"
                                                class="btn btn-compact btn-outline-accent"
                                            >
                                                "Muat Isi File ke Editor Visual"
                                            </button>
                                        </div>
                                        <div class="office-ribbon">
                                            <div
                                                class="ribbon-tabs"
                                                role="tablist"
                                                aria-label="Menu Ribbon Excel"
                                            >
                                                <button
                                                    type="button"
                                                    role="tab"
                                                    class="ribbon-tab"
                                                    data-excel-ribbon="home"
                                                    aria-selected="true"
                                                >
                                                    "Beranda"
                                                </button>
                                                <button
                                                    type="button"
                                                    role="tab"
                                                    class="ribbon-tab"
                                                    data-excel-ribbon="formula"
                                                    aria-selected="false"
                                                >
                                                    "Rumus & Data"
                                                </button>
                                                <button
                                                    type="button"
                                                    role="tab"
                                                    class="ribbon-tab"
                                                    data-excel-ribbon="sheet"
                                                    aria-selected="false"
                                                >
                                                    "Baris & Kolom"
                                                </button>
                                            </div>
                                            <div id="excel-ribbon-home" class="ribbon-panel">
                                                <div class="ribbon-group">
                                                    <span class="ribbon-group-label">
                                                        "Riwayat"
                                                    </span>
                                                    <div class="ribbon-row">
                                                        <button
                                                            type="button"
                                                            id="btn-excel-undo"
                                                            class="ribbon-btn"
                                                            title="Undo (Ctrl+Z)"
                                                        >
                                                            "Undo"
                                                        </button>
                                                        <button
                                                            type="button"
                                                            id="btn-excel-redo"
                                                            class="ribbon-btn"
                                                            title="Redo (Ctrl+Y)"
                                                        >
                                                            "Redo"
                                                        </button>
                                                    </div>
                                                </div>
                                                <div class="ribbon-group">
                                                    <span class="ribbon-group-label">
                                                        "Sel & Gaya"
                                                    </span>
                                                    <div class="ribbon-row">
                                                        <button
                                                            type="button"
                                                            id="btn-excel-bold"
                                                            class="ribbon-btn ribbon-fmt-b"
                                                            aria-pressed="false"
                                                            title="Tebal"
                                                        >
                                                            "B"
                                                        </button>
                                                        <button
                                                            type="button"
                                                            id="btn-excel-italic"
                                                            class="ribbon-btn ribbon-fmt-i"
                                                            aria-pressed="false"
                                                            title="Miring"
                                                        >
                                                            "I"
                                                        </button>
                                                        <button
                                                            type="button"
                                                            class="ribbon-btn"
                                                            data-excel-align="left"
                                                            aria-pressed="false"
                                                        >
                                                            "Kiri"
                                                        </button>
                                                        <button
                                                            type="button"
                                                            class="ribbon-btn"
                                                            data-excel-align="center"
                                                            aria-pressed="false"
                                                        >
                                                            "Tengah"
                                                        </button>
                                                        <button
                                                            type="button"
                                                            class="ribbon-btn"
                                                            data-excel-align="right"
                                                            aria-pressed="false"
                                                        >
                                                            "Kanan"
                                                        </button>
                                                        <button
                                                            type="button"
                                                            id="btn-excel-clear-cell"
                                                            class="ribbon-btn"
                                                        >
                                                            "Bersihkan Sel"
                                                        </button>
                                                    </div>
                                                </div>
                                                <div class="ribbon-group">
                                                    <span class="ribbon-group-label">
                                                        "Struktur Cepat"
                                                    </span>
                                                    <div class="ribbon-row">
                                                        <button
                                                            type="button"
                                                            id="btn-excel-add-row"
                                                            class="ribbon-btn"
                                                        >
                                                            "+ Baris"
                                                        </button>
                                                        <button
                                                            type="button"
                                                            id="btn-excel-add-col"
                                                            class="ribbon-btn"
                                                        >
                                                            "+ Kolom"
                                                        </button>
                                                    </div>
                                                </div>
                                            </div>
                                            <div
                                                id="excel-ribbon-formula"
                                                class="ribbon-panel"
                                                hidden
                                            >
                                                <div class="ribbon-group">
                                                    <span class="ribbon-group-label">
                                                        "Rumus Cepat"
                                                    </span>
                                                    <div class="ribbon-row">
                                                        <button
                                                            type="button"
                                                            id="btn-excel-fn-sum"
                                                            class="ribbon-btn"
                                                        >
                                                            "AutoSUM"
                                                        </button>
                                                        <button
                                                            type="button"
                                                            id="btn-excel-fn-mul"
                                                            class="ribbon-btn"
                                                        >
                                                            "Kali (=C*D)"
                                                        </button>
                                                        <button
                                                            type="button"
                                                            id="btn-excel-fn-avg"
                                                            class="ribbon-btn"
                                                        >
                                                            "AVERAGE"
                                                        </button>
                                                        <button
                                                            type="button"
                                                            id="btn-excel-fn-count"
                                                            class="ribbon-btn"
                                                        >
                                                            "COUNT"
                                                        </button>
                                                    </div>
                                                </div>
                                                <div class="ribbon-group ribbon-group-wide">
                                                    <span class="ribbon-group-label">
                                                        "Sisipkan Token"
                                                    </span>
                                                    <div id="visual-excel-chips" class="chips-row"></div>
                                                </div>
                                            </div>
                                            <div
                                                id="excel-ribbon-sheet"
                                                class="ribbon-panel"
                                                hidden
                                            >
                                                <div class="ribbon-group">
                                                    <span class="ribbon-group-label">
                                                        "Baris Aktif"
                                                    </span>
                                                    <div class="ribbon-row">
                                                        <button
                                                            type="button"
                                                            id="btn-excel-ins-row-above"
                                                            class="ribbon-btn"
                                                        >
                                                            "+ Sisip Atas"
                                                        </button>
                                                        <button
                                                            type="button"
                                                            id="btn-excel-ins-row-below"
                                                            class="ribbon-btn"
                                                        >
                                                            "+ Sisip Bawah"
                                                        </button>
                                                        <button
                                                            type="button"
                                                            id="btn-excel-del-row"
                                                            class="ribbon-btn"
                                                        >
                                                            "Hapus Baris"
                                                        </button>
                                                    </div>
                                                </div>
                                                <div class="ribbon-group">
                                                    <span class="ribbon-group-label">
                                                        "Kolom Aktif"
                                                    </span>
                                                    <div class="ribbon-row">
                                                        <button
                                                            type="button"
                                                            id="btn-excel-ins-col-left"
                                                            class="ribbon-btn"
                                                        >
                                                            "+ Sisip Kiri"
                                                        </button>
                                                        <button
                                                            type="button"
                                                            id="btn-excel-ins-col-right"
                                                            class="ribbon-btn"
                                                        >
                                                            "+ Sisip Kanan"
                                                        </button>
                                                        <button
                                                            type="button"
                                                            id="btn-excel-del-col"
                                                            class="ribbon-btn"
                                                        >
                                                            "Hapus Kolom"
                                                        </button>
                                                    </div>
                                                </div>
                                                <div class="ribbon-group">
                                                    <span class="ribbon-group-label">
                                                        "Lebar Kolom"
                                                    </span>
                                                    <div class="ribbon-row">
                                                        <button
                                                            type="button"
                                                            class="ribbon-btn"
                                                            data-excel-colw="10"
                                                        >
                                                            "Sempit"
                                                        </button>
                                                        <button
                                                            type="button"
                                                            class="ribbon-btn"
                                                            data-excel-colw="16"
                                                        >
                                                            "Normal"
                                                        </button>
                                                        <button
                                                            type="button"
                                                            class="ribbon-btn"
                                                            data-excel-colw="34"
                                                        >
                                                            "Lebar"
                                                        </button>
                                                    </div>
                                                </div>
                                            </div>
                                        </div>
                                        <div class="excel-formula-bar">
                                            <label for="excel-active-cell" class="sr-only">
                                                "Koordinat sel aktif"
                                            </label>
                                            <input
                                                type="text"
                                                id="excel-active-cell"
                                                class="excel-cell-ref"
                                                value="A1"
                                                spellcheck="false"
                                            />
                                            <span class="excel-fx-label" aria-hidden="true">
                                                "fx"
                                            </span>
                                            <label for="excel-formula-input" class="sr-only">
                                                "Isi atau formula sel aktif"
                                            </label>
                                            <input
                                                type="text"
                                                id="excel-formula-input"
                                                class="excel-formula-input"
                                                spellcheck="false"
                                                placeholder="Teks, placeholder ${...}, formula =SUM(E4:E4), atau tempel data TSV dari Excel"
                                            />
                                        </div>
                                        <div class="excel-grid-wrap">
                                            <table
                                                id="visual-excel-grid"
                                                class="excel-grid"
                                                aria-label="Grid spreadsheet Excel yang dapat diedit langsung"
                                            ></table>
                                        </div>
                                        <div class="office-statusbar">
                                            <div class="sheet-tabs-row">
                                                <span class="sheet-tab is-active">"sheet1"</span>
                                                <span id="excel-status-info" class="status-info">
                                                    "Sel A1 | Siap"
                                                </span>
                                            </div>
                                            <span id="excel-grid-meta" class="status-info">
                                                "24 baris x 10 kolom"
                                            </span>
                                        </div>
                                    </div>
                                </div>
                                <div
                                    id="panel-src-preview"
                                    class="sheet-panel preview-template-panel"
                                    hidden
                                >
                                    <div class="sub-editor-head">
                                        <span id="tpl-preview-label" class="sub-label">
                                            "Pratinjau Template Asli (sebelum diisi data)"
                                        </span>
                                        <button
                                            type="button"
                                            id="btn-refresh-tpl-preview"
                                            class="btn btn-compact"
                                        >
                                            "Segarkan Pratinjau"
                                        </button>
                                    </div>
                                    <div class="tpl-preview-stage">
                                        <div
                                            id="tpl-preview-loading"
                                            class="state-box"
                                            aria-live="polite"
                                            hidden
                                        >
                                            <p class="state-title">
                                                "Menyiapkan pratinjau visual template..."
                                            </p>
                                            <p class="state-desc">
                                                "Mengonversi template mentah dengan renderer PDF Pure-Rust."
                                            </p>
                                        </div>
                                        <div id="tpl-preview-empty" class="state-box" hidden>
                                            <p class="state-title">"Template masih kosong"</p>
                                            <p class="state-desc">
                                                "Muat contoh preset atau unggah file template terlebih dahulu."
                                            </p>
                                        </div>
                                        <div
                                            id="tpl-preview-error"
                                            class="state-box state-error"
                                            role="alert"
                                            hidden
                                        >
                                            <p class="state-title">
                                                "Gagal merender pratinjau template"
                                            </p>
                                            <p id="tpl-preview-error-msg" class="state-desc"></p>
                                        </div>
                                        <iframe
                                            id="template-pdf-frame"
                                            class="pdf-frame pdf-frame-tpl"
                                            title="Pratinjau Visual Template Asli"
                                            width="100%"
                                            height="440"
                                            hidden
                                        ></iframe>
                                    </div>
                                </div>
                                <div id="panel-src-editor" class="sheet-panel">
                                    <div class="chips-strip">
                                        <span class="chips-label">"Sisipkan Token:"</span>
                                        <div id="token-chips" class="chips-row"></div>
                                    </div>
                                    <div class="sub-editor-wrap">
                                        <div class="sub-editor-head">
                                            <label
                                                id="template-label"
                                                for="template-editor"
                                                class="sub-label"
                                            >
                                                "Template TXT"
                                            </label>
                                            <div class="sheet-actions">
                                                <button
                                                    type="button"
                                                    id="btn-reset"
                                                    class="btn btn-compact"
                                                >
                                                    "Reset Preset"
                                                </button>
                                                <button
                                                    type="button"
                                                    id="btn-clear-editors"
                                                    class="btn btn-compact"
                                                >
                                                    "Kosongkan"
                                                </button>
                                            </div>
                                        </div>
                                        <textarea
                                            id="template-editor"
                                            class="code-editor"
                                            spellcheck="false"
                                        ></textarea>
                                    </div>
                                </div>
                                <div id="panel-src-upload" class="sheet-panel upload-panel" hidden>
                                    <div
                                        id="dropzone-main"
                                        class="dropzone"
                                        tabindex="0"
                                        role="region"
                                        aria-label="Area unggah file template"
                                    >
                                        <p id="upload-dropzone-title" class="dropzone-title">
                                            "Tarik dan letakkan file template Anda di sini"
                                        </p>
                                        <p id="upload-accept-hint" class="dropzone-hint">
                                            "Mendukung .docx, .xlsx, .txt, .csv, .xml, .json, dan .html (maks. 16 MB)."
                                        </p>
                                        <div class="dropzone-actions">
                                            <label
                                                for="input-template-file"
                                                class="btn btn-primary btn-compact"
                                            >
                                                "Pilih File Template"
                                            </label>
                                            <input
                                                type="file"
                                                id="input-template-file"
                                                class="sr-only"
                                                accept=".txt,.csv,.xml,.json,.html,.htm,.docx,.xlsx"
                                            />
                                        </div>
                                    </div>
                                    <div id="uploaded-main-info" class="file-pill" hidden>
                                        <div class="file-pill-meta">
                                            <strong id="uploaded-main-name" class="file-pill-name"></strong>
                                            <span id="uploaded-main-meta" class="file-pill-size"></span>
                                        </div>
                                        <button
                                            type="button"
                                            id="btn-clear-upload-main"
                                            class="btn btn-compact"
                                        >
                                            "Hapus File"
                                        </button>
                                    </div>
                                </div>
                            </article>
                            <article class="sheet">
                                <div class="sheet-head">
                                    <label for="payload-editor" class="sheet-label">
                                        "Data Payload JSON"
                                    </label>
                                    <div class="sheet-actions">
                                        <button
                                            type="button"
                                            id="btn-add-item"
                                            class="btn btn-compact"
                                        >
                                            "+ Tambah Item"
                                        </button>
                                        <button
                                            type="button"
                                            id="btn-download-json"
                                            class="btn btn-compact"
                                        >
                                            "Unduh JSON"
                                        </button>
                                        <label for="input-json-file" class="btn btn-compact">
                                            "Upload JSON"
                                        </label>
                                        <input
                                            type="file"
                                            id="input-json-file"
                                            class="sr-only"
                                            accept=".json,application/json"
                                        />
                                        <button
                                            type="button"
                                            id="btn-format-json"
                                            class="btn btn-compact"
                                        >
                                            "Format JSON"
                                        </button>
                                    </div>
                                </div>
                                <textarea
                                    id="payload-editor"
                                    class="code-editor code-editor-payload"
                                    spellcheck="false"
                                ></textarea>
                                <div id="logo-asset-bar" class="asset-bar" hidden>
                                    <label class="check-label check-inline" for="chk-include-logo">
                                        <input type="checkbox" id="chk-include-logo" checked />
                                        "Gunakan logo PNG bawaan"
                                    </label>
                                    <div class="asset-actions">
                                        <label for="input-logo-file" class="btn btn-compact">
                                            "Upload Logo (.png/.jpg)"
                                        </label>
                                        <input
                                            type="file"
                                            id="input-logo-file"
                                            class="sr-only"
                                            accept=".png,.jpg,.jpeg,image/png,image/jpeg"
                                        />
                                        <div id="uploaded-logo-pill" class="mini-pill" hidden>
                                            <span id="uploaded-logo-name"></span>
                                            <button
                                                type="button"
                                                id="btn-clear-logo"
                                                class="btn-inline-clear"
                                                aria-label="Hapus logo kustom"
                                            >
                                                "Hapus"
                                            </button>
                                        </div>
                                    </div>
                                </div>
                            </article>
                        </div>
                        <div class="pane-column pane-sticky">
                            <article class="sheet output-folio">
                                <div class="sheet-head">
                                    <h2 class="sheet-label">"Hasil Render"</h2>
                                    <div class="metrics-strip" aria-label="Metrik render aktual">
                                        <span>
                                            "Waktu: "
                                            <strong id="metric-ms" class="metric-val">"-"</strong>
                                        </span>
                                        <span>
                                            "Ukuran: "
                                            <strong id="metric-bytes" class="metric-val">
                                                "-"
                                            </strong>
                                        </span>
                                    </div>
                                </div>
                                <div class="output-toolbar">
                                    <div class="toolbar-group">
                                        <button
                                            type="button"
                                            id="btn-render"
                                            class="btn btn-primary"
                                        >
                                            "Render Dokumen "
                                            <span class="kbd-hint">"Ctrl+Enter"</span>
                                        </button>
                                        <label
                                            id="wrap-auto-render"
                                            class="check-label"
                                            for="chk-auto-render"
                                        >
                                            <input type="checkbox" id="chk-auto-render" checked />
                                            "Auto-render"
                                        </label>
                                        <div
                                            id="wrap-view-switch"
                                            class="segmented"
                                            role="group"
                                            aria-label="Mode tampilan hasil"
                                            hidden
                                        >
                                            <button
                                                type="button"
                                                id="btn-view-pdf"
                                                class="seg-btn"
                                                aria-pressed="true"
                                            >
                                                "Preview Hasil (PDF)"
                                            </button>
                                            <button
                                                type="button"
                                                id="btn-view-xml"
                                                class="seg-btn"
                                                aria-pressed="false"
                                            >
                                                "Inspeksi XML"
                                            </button>
                                        </div>
                                    </div>
                                    <div class="toolbar-group">
                                        <button
                                            type="button"
                                            id="btn-download-result"
                                            class="btn btn-compact"
                                        >
                                            "Unduh Hasil (.txt)"
                                        </button>
                                        <button
                                            type="button"
                                            id="btn-download-pdf"
                                            class="btn btn-compact"
                                            hidden
                                        >
                                            "Unduh PDF (.pdf)"
                                        </button>
                                        <button
                                            type="button"
                                            id="btn-copy-output"
                                            class="btn btn-compact"
                                        >
                                            "Salin Teks"
                                        </button>
                                    </div>
                                </div>
                                <div class="preview-body">
                                    <div
                                        id="state-loading"
                                        class="state-box"
                                        aria-live="polite"
                                        hidden
                                    >
                                        <p class="state-title">
                                            "Memproses dokumen di server Rust..."
                                        </p>
                                        <p class="state-desc">
                                            "Menjalankan engine dan menyiapkan pratinjau hasil render."
                                        </p>
                                    </div>
                                    <div id="state-empty" class="state-box" hidden>
                                        <p class="state-title">
                                            "Belum ada template atau payload untuk dirender"
                                        </p>
                                        <p class="state-desc">
                                            "Tulis template di editor, unggah file template Anda sendiri, atau muat contoh preset bawaan."
                                        </p>
                                        <button
                                            type="button"
                                            id="btn-load-preset-empty"
                                            class="btn btn-primary btn-compact"
                                        >
                                            "Muat Contoh Preset"
                                        </button>
                                    </div>
                                    <div
                                        id="state-error"
                                        class="state-box state-error"
                                        role="alert"
                                        hidden
                                    >
                                        <p class="state-title">"Gagal memproses template"</p>
                                        <p id="error-message" class="state-desc"></p>
                                    </div>
                                    <pre id="text-output" class="output-pre"></pre>
                                    <iframe
                                        id="pdf-frame"
                                        class="pdf-frame"
                                        title="Pratinjau PDF Hasil Render"
                                        width="100%"
                                        height="580"
                                        hidden
                                    ></iframe>
                                </div>
                            </article>
                        </div>
                    </section>
                </div>
            </main>
            <footer class="site-footer">
                <div class="container footer-inner">
                    <span>
                        "Ditenagai framework Proa dan crate doc-template-engine v0.1.1 secara in-memory."
                    </span>
                    <a
                        href="https://docs.rs/doc-template-engine/latest/doc_template_engine/"
                        target="_blank"
                        rel="noopener"
                    >
                        "Dokumentasi docs.rs"
                    </a>
                </div>
            </footer>
        }
        .render(cx)
    }
}

pub async fn handler() -> Result<impl IntoResponse, AppError> {
    let html = RouteResponse::ssr_async(RootDocument {
        title: "Doc Template Engine : Live Playground (v0.1.1)",
        content: proa::to_async(HomePage),
    });
    Ok(html)
}
