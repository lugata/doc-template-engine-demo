use crate::templates;
use axum::body::Body;
use axum::extract::Multipart;
use axum::http::{header, HeaderValue, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::Json;
use doc_template_engine::{
    DocxEngine, DocxMerger, GenerationPayload, PdfConverter, PdfEngine, TextEngine, TextFormat,
    XlsxEngine,
};
use serde::Deserialize;
use serde_json::{json, Value};
use std::io::{Cursor, Read, Write};
use std::path::Path;
use std::time::Instant;
use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, ZipArchive, ZipWriter};

const DEFAULT_PAYLOAD_JSON: &str = include_str!("../../data/payload.json");

#[derive(Debug, Deserialize)]
pub struct MergePart {
    pub label: Option<String>,
    pub xml: Option<String>,
    pub filename: Option<String>,
    pub file_base64: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct RenderRequest {
    pub mode: String,
    pub template: String,
    pub cover_template: Option<String>,
    pub cover_base64: Option<String>,
    pub attachments: Option<Vec<MergePart>>,
    pub payload: String,
    pub output_kind: Option<String>,
    pub include_logo: Option<bool>,
    pub custom_logo_base64: Option<String>,
    pub custom_logo_ext: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct TemplatePreviewRequest {
    pub format: String,
    pub template_xml: Option<String>,
    pub file_base64: Option<String>,
    pub cover_xml: Option<String>,
    pub cover_base64: Option<String>,
    pub attachments: Option<Vec<MergePart>>,
}

#[derive(Debug, Deserialize)]
pub struct TemplateDownloadRequest {
    pub mode: String,
    pub template: Option<String>,
    pub part: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct UploadedFile {
    pub filename: String,
    pub file_base64: String,
}

#[derive(Debug, Deserialize)]
pub struct ExtractXmlRequest {
    pub format: String,
    pub file_base64: String,
}

#[derive(Debug, Deserialize)]
pub struct UploadRenderRequest {
    pub mode: Option<String>,
    pub filename: String,
    pub file_base64: String,
    pub attachments: Option<Vec<UploadedFile>>,
    pub payload: String,
    pub output_kind: Option<String>,
    pub include_logo: Option<bool>,
    pub custom_logo_base64: Option<String>,
    pub custom_logo_ext: Option<String>,
}

pub async fn presets() -> Json<Value> {
    Json(json!({
        "payload": DEFAULT_PAYLOAD_JSON.trim(),
        "templates": {
            "txt": templates::default_txt_template(),
            "csv": templates::default_csv_template(),
            "xml": templates::default_xml_template(),
            "docx": templates::default_invoice_document_xml(),
            "docx_cover": templates::default_cover_document_xml(),
            "docx_merge": templates::default_invoice_document_xml(),
            "xlsx": templates::default_invoice_sheet_xml(),
        }
    }))
}

pub async fn preview_template(Json(req): Json<TemplatePreviewRequest>) -> impl IntoResponse {
    let outcome = tokio::task::spawn_blocking(move || execute_preview_template(req)).await;
    finish_render_outcome(outcome)
}

pub async fn extract_xml(Json(req): Json<ExtractXmlRequest>) -> impl IntoResponse {
    let entry_name = match req.format.as_str() {
        "docx" => "word/document.xml",
        "xlsx" => "xl/worksheets/sheet1.xml",
        other => {
            return json_error(
                StatusCode::BAD_REQUEST,
                &format!("Format ekstraksi XML tidak dikenal: {}", other),
            );
        }
    };

    let bytes = match decode_base64(&req.file_base64) {
        Ok(b) => b,
        Err(e) => {
            return json_error(
                StatusCode::BAD_REQUEST,
                &format!("Base64 file tidak valid: {}", e),
            );
        }
    };

    match extract_zip_entry(&bytes, entry_name) {
        Ok(xml) => build_binary_response(
            "application/xml; charset=utf-8",
            None,
            xml,
            "0.00".to_string(),
        ),
        Err(e) => json_error(
            StatusCode::UNPROCESSABLE_ENTITY,
            &format!("Gagal mengekstrak {}: {}", entry_name, e),
        ),
    }
}

fn execute_preview_template(
    req: TemplatePreviewRequest,
) -> Result<RenderedOutput, (StatusCode, String)> {
    let start = Instant::now();
    let (ext, raw_bytes) = match req.format.as_str() {
        "docx" => {
            let bytes = resolve_docx_source(
                req.file_base64.as_deref(),
                req.template_xml.as_deref(),
                "Template DOCX kosong.",
            )
            .map_err(|e| (StatusCode::BAD_REQUEST, e))?;
            ("docx", bytes)
        }
        "xlsx" => {
            let bytes = if let Some(b64) = req.file_base64.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
                decode_base64(b64).map_err(|e| (StatusCode::BAD_REQUEST, format!("Base64 XLSX tidak valid: {}", e)))?
            } else if let Some(xml) = req.template_xml.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
                templates::build_xlsx_bytes(xml)
                    .map_err(|e| (StatusCode::UNPROCESSABLE_ENTITY, e.to_string()))?
            } else {
                return Err((StatusCode::BAD_REQUEST, "Template XLSX kosong.".to_string()));
            };
            ("xlsx", bytes)
        }
        "docx_merge" => {
            let cover_bytes = resolve_docx_source(
                req.cover_base64.as_deref(),
                req.cover_xml.as_deref().or(Some(templates::default_cover_document_xml())),
                "Template Cover DOCX kosong.",
            )
            .map_err(|e| (StatusCode::BAD_REQUEST, e))?;

            let mut children = Vec::new();
            if let Some(parts) = req.attachments.as_ref().filter(|p| !p.is_empty()) {
                for (idx, part) in parts.iter().enumerate() {
                    let label = part
                        .label
                        .as_deref()
                        .or(part.filename.as_deref())
                        .unwrap_or("Lampiran");
                    let b = resolve_merge_part_bytes(part).map_err(|e| {
                        (
                            StatusCode::BAD_REQUEST,
                            format!("{} #{}: {}", label, idx + 1, e),
                        )
                    })?;
                    children.push(b);
                }
            } else if let Some(xml) = req.template_xml.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
                let b = templates::build_docx_bytes(xml)
                    .map_err(|e| (StatusCode::UNPROCESSABLE_ENTITY, e.to_string()))?;
                children.push(b);
            }

            let merged = if children.is_empty() {
                cover_bytes
            } else {
                DocxMerger::merge_from_bytes(&cover_bytes, &children)
                    .map_err(|e| (StatusCode::UNPROCESSABLE_ENTITY, e.to_string()))?
            };
            ("docx", merged)
        }
        other => {
            return Err((
                StatusCode::BAD_REQUEST,
                format!("Format pratinjau tidak didukung: {}", other),
            ));
        }
    };

    let pdf = PdfConverter::convert_from_bytes_with_engine(&raw_bytes, ext, PdfEngine::Pure)
        .map_err(|e| (StatusCode::UNPROCESSABLE_ENTITY, e.to_string()))?;

    let elapsed_ms = format!("{:.2}", start.elapsed().as_secs_f64() * 1000.0);
    Ok(RenderedOutput {
        content_type: "application/pdf",
        disposition: Some("inline; filename=\"template_preview.pdf\"".to_string()),
        bytes: pdf,
        elapsed_ms,
    })
}

fn resolve_docx_source(
    file_base64: Option<&str>,
    xml: Option<&str>,
    empty_msg: &str,
) -> Result<Vec<u8>, String> {
    if let Some(b64) = file_base64.map(str::trim).filter(|s| !s.is_empty()) {
        decode_base64(b64).map_err(|e| format!("Base64 DOCX tidak valid: {}", e))
    } else if let Some(xml_str) = xml.map(str::trim).filter(|s| !s.is_empty()) {
        templates::build_docx_bytes(xml_str).map_err(|e| e.to_string())
    } else {
        Err(empty_msg.to_string())
    }
}

fn resolve_merge_part_bytes(part: &MergePart) -> Result<Vec<u8>, String> {
    if let Some(b64) = part.file_base64.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
        if let Some(fname) = part.filename.as_deref() {
            let ext = Path::new(fname)
                .extension()
                .and_then(|s| s.to_str())
                .map(|s| s.to_ascii_lowercase())
                .unwrap_or_default();
            if !ext.is_empty() && ext != "docx" {
                return Err(format!("File '{}' harus berformat .docx.", sanitize_filename(fname)));
            }
        }
        decode_base64(b64).map_err(|e| format!("Base64 tidak valid: {}", e))
    } else if let Some(xml) = part.xml.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
        templates::build_docx_bytes(xml).map_err(|e| e.to_string())
    } else {
        Err("Konten lampiran tidak boleh kosong.".to_string())
    }
}

pub async fn download_template(Json(req): Json<TemplateDownloadRequest>) -> impl IntoResponse {
    let part = req.part.as_deref().unwrap_or("main");
    let tpl_override = req
        .template
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty());

    let built: Result<(&'static str, String, Vec<u8>), String> = match req.mode.as_str() {
        "txt" => {
            let content = tpl_override.unwrap_or(templates::default_txt_template());
            Ok((
                "text/plain; charset=utf-8",
                "template_invoice.txt".to_string(),
                content.as_bytes().to_vec(),
            ))
        }
        "csv" => {
            let content = tpl_override.unwrap_or(templates::default_csv_template());
            Ok((
                "text/csv; charset=utf-8",
                "template_invoice.csv".to_string(),
                content.as_bytes().to_vec(),
            ))
        }
        "xml" => {
            let content = tpl_override.unwrap_or(templates::default_xml_template());
            Ok((
                "application/xml; charset=utf-8",
                "template_report.xml".to_string(),
                content.as_bytes().to_vec(),
            ))
        }
        "docx" => {
            let xml = tpl_override.unwrap_or(templates::default_invoice_document_xml());
            templates::build_docx_bytes(xml)
                .map(|bytes| {
                    (
                        "application/vnd.openxmlformats-officedocument.wordprocessingml.document",
                        "template_invoice.docx".to_string(),
                        bytes,
                    )
                })
                .map_err(|e| e.to_string())
        }
        "docx_merge" => {
            let (xml, filename) = if part == "cover" {
                (
                    tpl_override.unwrap_or(templates::default_cover_document_xml()),
                    "template_cover.docx".to_string(),
                )
            } else {
                (
                    tpl_override.unwrap_or(templates::default_invoice_document_xml()),
                    "template_lampiran.docx".to_string(),
                )
            };
            templates::build_docx_bytes(xml)
                .map(|bytes| {
                    (
                        "application/vnd.openxmlformats-officedocument.wordprocessingml.document",
                        filename,
                        bytes,
                    )
                })
                .map_err(|e| e.to_string())
        }
        "xlsx" => {
            let xml = tpl_override.unwrap_or(templates::default_invoice_sheet_xml());
            templates::build_xlsx_bytes(xml)
                .map(|bytes| {
                    (
                        "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet",
                        "template_invoice.xlsx".to_string(),
                        bytes,
                    )
                })
                .map_err(|e| e.to_string())
        }
        other => Err(format!("Mode template tidak dikenal: {}", other)),
    };

    match built {
        Ok((content_type, filename, bytes)) => {
            let disposition = format!("attachment; filename=\"{}\"", filename);
            build_binary_response(content_type, Some(disposition), bytes, "0.00".to_string())
        }
        Err(msg) => json_error(StatusCode::BAD_REQUEST, &msg),
    }
}

pub async fn get_template_file(
    axum::extract::Path(file): axum::extract::Path<String>,
) -> impl IntoResponse {
    let built: Result<(&'static str, &'static str, Vec<u8>), (StatusCode, String)> =
        match file.as_str() {
            "template_invoice.txt" => Ok((
                "text/plain; charset=utf-8",
                "template_invoice.txt",
                templates::default_txt_template().as_bytes().to_vec(),
            )),
            "template_invoice.csv" => Ok((
                "text/csv; charset=utf-8",
                "template_invoice.csv",
                templates::default_csv_template().as_bytes().to_vec(),
            )),
            "template_report.xml" => Ok((
                "application/xml; charset=utf-8",
                "template_report.xml",
                templates::default_xml_template().as_bytes().to_vec(),
            )),
            "template_invoice.docx" => {
                templates::build_docx_bytes(templates::default_invoice_document_xml())
                    .map(|b| (
                        "application/vnd.openxmlformats-officedocument.wordprocessingml.document",
                        "template_invoice.docx",
                        b,
                    ))
                    .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))
            }
            "template_cover.docx" => {
                templates::build_docx_bytes(templates::default_cover_document_xml())
                    .map(|b| (
                        "application/vnd.openxmlformats-officedocument.wordprocessingml.document",
                        "template_cover.docx",
                        b,
                    ))
                    .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))
            }
            "template_lampiran.docx" => {
                templates::build_docx_bytes(templates::default_invoice_document_xml())
                    .map(|b| (
                        "application/vnd.openxmlformats-officedocument.wordprocessingml.document",
                        "template_lampiran.docx",
                        b,
                    ))
                    .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))
            }
            "template_invoice.xlsx" => {
                templates::build_xlsx_bytes(templates::default_invoice_sheet_xml())
                    .map(|b| (
                        "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet",
                        "template_invoice.xlsx",
                        b,
                    ))
                    .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))
            }
            "payload.json" => Ok((
                "application/json; charset=utf-8",
                "payload.json",
                DEFAULT_PAYLOAD_JSON.trim().as_bytes().to_vec(),
            )),
            "semua_template.zip" => build_all_templates_zip()
                .map(|b| ("application/zip", "semua_template.zip", b))
                .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e)),
            _ => Err((StatusCode::NOT_FOUND, "Template tidak ditemukan.".to_string())),
        };

    match built {
        Ok((content_type, filename, bytes)) => {
            let disposition = format!("attachment; filename=\"{}\"", filename);
            build_binary_response(content_type, Some(disposition), bytes, "0.00".to_string())
        }
        Err((status, msg)) => json_error(status, &msg),
    }
}

fn build_all_templates_zip() -> Result<Vec<u8>, String> {
    let invoice_docx = templates::build_docx_bytes(templates::default_invoice_document_xml())
        .map_err(|e| e.to_string())?;
    let cover_docx = templates::build_docx_bytes(templates::default_cover_document_xml())
        .map_err(|e| e.to_string())?;
    let lampiran_docx = invoice_docx.clone();
    let invoice_xlsx = templates::build_xlsx_bytes(templates::default_invoice_sheet_xml())
        .map_err(|e| e.to_string())?;

    let mut cursor = Cursor::new(Vec::new());
    {
        let mut zip = ZipWriter::new(&mut cursor);
        let opts = SimpleFileOptions::default().compression_method(CompressionMethod::Deflated);
        let items: [(&str, &[u8]); 8] = [
            ("template_invoice.txt", templates::default_txt_template().as_bytes()),
            ("template_invoice.csv", templates::default_csv_template().as_bytes()),
            ("template_report.xml", templates::default_xml_template().as_bytes()),
            ("template_invoice.docx", &invoice_docx),
            ("template_cover.docx", &cover_docx),
            ("template_lampiran.docx", &lampiran_docx),
            ("template_invoice.xlsx", &invoice_xlsx),
            ("payload.json", DEFAULT_PAYLOAD_JSON.trim().as_bytes()),
        ];
        for (name, data) in items {
            zip.start_file(name, opts).map_err(|e| e.to_string())?;
            zip.write_all(data).map_err(|e| e.to_string())?;
        }
        zip.finish().map_err(|e| e.to_string())?;
    }
    Ok(cursor.into_inner())
}

pub async fn render(Json(req): Json<RenderRequest>) -> impl IntoResponse {
    if req.mode != "docx_merge" && req.template.trim().is_empty() {
        return json_error(StatusCode::BAD_REQUEST, "Template tidak boleh kosong.");
    }

    let payload = match prepare_payload(
        &req.payload,
        req.include_logo.unwrap_or(true),
        req.custom_logo_base64.as_deref(),
        req.custom_logo_ext.as_deref(),
    ) {
        Ok(p) => p,
        Err(msg) => return json_error(StatusCode::BAD_REQUEST, &msg),
    };

    let outcome = tokio::task::spawn_blocking(move || execute_render(req, payload)).await;
    finish_render_outcome(outcome)
}

pub async fn generate_multipart(mut multipart: Multipart) -> impl IntoResponse {
    let mut main_file: Option<(String, Vec<u8>)> = None;
    let mut raw_data: Option<String> = None;
    let mut output_kind = "binary".to_string();
    let mut mode: Option<String> = None;
    let mut attachments: Vec<(String, Vec<u8>)> = Vec::new();
    let mut custom_logo: Option<(String, Vec<u8>)> = None;
    let mut include_logo = true;

    loop {
        let next = multipart.next_field().await;
        let field = match next {
            Ok(Some(f)) => f,
            Ok(None) => break,
            Err(e) => {
                return json_error(
                    StatusCode::BAD_REQUEST,
                    &format!("Multipart form-data tidak valid: {}", e),
                );
            }
        };

        let name = field.name().unwrap_or("").to_ascii_lowercase();
        let file_name = field.file_name().map(ToOwned::to_owned);
        let content_type = field.content_type().map(ToOwned::to_owned);

        let bytes = match field.bytes().await {
            Ok(b) => b.to_vec(),
            Err(e) => {
                return json_error(
                    StatusCode::BAD_REQUEST,
                    &format!("Gagal membaca field '{}': {}", name, e),
                );
            }
        };

        match name.as_str() {
            "file" | "template" => {
                if bytes.is_empty() {
                    return json_error(
                        StatusCode::BAD_REQUEST,
                        "File template pada form-data tidak boleh kosong.",
                    );
                }
                let fname = file_name
                    .as_deref()
                    .map(str::trim)
                    .filter(|s| !s.is_empty())
                    .map(ToOwned::to_owned)
                    .unwrap_or_else(|| infer_filename_from_mime(content_type.as_deref()).to_string());
                main_file = Some((fname, bytes));
            }
            "data" | "payload" | "json" => {
                let text = match String::from_utf8(bytes) {
                    Ok(s) => s,
                    Err(_) => {
                        return json_error(
                            StatusCode::BAD_REQUEST,
                            "Field JSON data harus berupa teks UTF-8.",
                        );
                    }
                };
                raw_data = Some(text);
            }
            "output" | "output_kind" => {
                let text = String::from_utf8_lossy(&bytes).trim().to_ascii_lowercase();
                if !text.is_empty() {
                    output_kind = text;
                }
            }
            "mode" => {
                let text = String::from_utf8_lossy(&bytes).trim().to_ascii_lowercase();
                if !text.is_empty() {
                    mode = Some(text);
                }
            }
            "attachments" | "attachment" | "lampiran" => {
                if !bytes.is_empty() {
                    let fname = file_name
                        .as_deref()
                        .map(str::trim)
                        .filter(|s| !s.is_empty())
                        .map(ToOwned::to_owned)
                        .unwrap_or_else(|| format!("lampiran_{}.docx", attachments.len() + 1));
                    attachments.push((fname, bytes));
                }
            }
            "logo" => {
                if !bytes.is_empty() {
                    let ext = file_name
                        .as_deref()
                        .and_then(|n| Path::new(n).extension().and_then(|s| s.to_str()))
                        .or(content_type.as_deref())
                        .unwrap_or("png");
                    custom_logo = Some((normalize_image_ext(ext), bytes));
                }
            }
            "include_logo" => {
                let text = String::from_utf8_lossy(&bytes).trim().to_ascii_lowercase();
                include_logo = !matches!(text.as_str(), "false" | "0" | "no");
            }
            _ => {}
        }
    }

    let (filename, main_bytes) = match main_file {
        Some(v) => v,
        None => {
            return json_error(
                StatusCode::BAD_REQUEST,
                "Field 'file' (blob/file template) wajib dikirim.",
            );
        }
    };

    let raw_json = match raw_data {
        Some(s) if !s.trim().is_empty() => s,
        _ => {
            return json_error(
                StatusCode::BAD_REQUEST,
                "Field 'data' (atau 'payload') JSON wajib dikirim dan tidak boleh kosong.",
            );
        }
    };

    let payload = match prepare_payload_with_logo_bytes(&raw_json, include_logo, custom_logo) {
        Ok(p) => p,
        Err(msg) => return json_error(StatusCode::BAD_REQUEST, &msg),
    };

    let outcome = tokio::task::spawn_blocking(move || {
        execute_file_render_bytes(
            mode.as_deref(),
            &filename,
            main_bytes,
            attachments,
            payload,
            &output_kind,
        )
    })
    .await;
    finish_render_outcome(outcome)
}

pub async fn render_upload(Json(req): Json<UploadRenderRequest>) -> impl IntoResponse {
    if req.file_base64.trim().is_empty() {
        return json_error(StatusCode::BAD_REQUEST, "File template unggahan masih kosong.");
    }

    let payload = match prepare_payload(
        &req.payload,
        req.include_logo.unwrap_or(true),
        req.custom_logo_base64.as_deref(),
        req.custom_logo_ext.as_deref(),
    ) {
        Ok(p) => p,
        Err(msg) => return json_error(StatusCode::BAD_REQUEST, &msg),
    };

    let outcome = tokio::task::spawn_blocking(move || execute_upload_render(req, payload)).await;
    finish_render_outcome(outcome)
}

fn prepare_payload(
    raw_json: &str,
    include_logo: bool,
    custom_logo_base64: Option<&str>,
    custom_logo_ext: Option<&str>,
) -> Result<GenerationPayload, String> {
    let custom_logo = if let Some(logo_b64) = custom_logo_base64.map(str::trim).filter(|s| !s.is_empty()) {
        let bytes = decode_base64(logo_b64)
            .map_err(|e| format!("Logo unggahan tidak valid: {}", e))?;
        Some((normalize_image_ext(custom_logo_ext.unwrap_or("png")), bytes))
    } else {
        None
    };

    prepare_payload_with_logo_bytes(raw_json, include_logo, custom_logo)
}

fn prepare_payload_with_logo_bytes(
    raw_json: &str,
    include_logo: bool,
    custom_logo: Option<(String, Vec<u8>)>,
) -> Result<GenerationPayload, String> {
    let mut payload = GenerationPayload::from_json_str(raw_json)
        .map_err(|e| format!("Payload JSON tidak valid: {}", e))?;
    payload.disallow_disk_images();

    if let Some((ext, bytes)) = custom_logo {
        payload.image_blobs.insert("logo".into(), (ext, bytes));
    } else if include_logo {
        payload
            .image_blobs
            .insert("logo".into(), ("png".into(), templates::sample_logo_png()));
    }

    Ok(payload)
}

fn infer_filename_from_mime(content_type: Option<&str>) -> &'static str {
    let mime = content_type.unwrap_or("").to_ascii_lowercase();
    if mime.contains("wordprocessingml") {
        "template.docx"
    } else if mime.contains("spreadsheetml") {
        "template.xlsx"
    } else if mime.contains("csv") {
        "template.csv"
    } else if mime.contains("xml") {
        "template.xml"
    } else if mime.contains("json") {
        "template.json"
    } else if mime.contains("html") {
        "template.html"
    } else {
        "template.txt"
    }
}

fn finish_render_outcome(
    outcome: Result<Result<RenderedOutput, (StatusCode, String)>, tokio::task::JoinError>,
) -> Response {
    match outcome {
        Ok(Ok(rendered)) => build_binary_response(
            rendered.content_type,
            rendered.disposition,
            rendered.bytes,
            rendered.elapsed_ms,
        ),
        Ok(Err((status, msg))) => json_error(status, &msg),
        Err(join_err) => json_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            &format!("Task render terhenti: {}", join_err),
        ),
    }
}

fn build_binary_response(
    content_type: &'static str,
    disposition: Option<String>,
    bytes: Vec<u8>,
    elapsed_ms: String,
) -> Response {
    let mut builder = Response::builder()
        .status(StatusCode::OK)
        .header(header::CONTENT_TYPE, content_type)
        .header(header::CACHE_CONTROL, "no-store")
        .header("X-Render-Ms", elapsed_ms)
        .header("X-Output-Bytes", bytes.len().to_string());

    if let Some(disp) = disposition {
        if let Ok(val) = HeaderValue::from_str(&disp) {
            builder = builder.header(header::CONTENT_DISPOSITION, val);
        }
    }

    builder.body(Body::from(bytes)).unwrap_or_else(|e| {
        json_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            &format!("Gagal menyusun response: {}", e),
        )
    })
}

struct RenderedOutput {
    content_type: &'static str,
    disposition: Option<String>,
    bytes: Vec<u8>,
    elapsed_ms: String,
}

fn execute_render(
    req: RenderRequest,
    payload: GenerationPayload,
) -> Result<RenderedOutput, (StatusCode, String)> {
    let output_kind = req.output_kind.as_deref().unwrap_or("text");
    let start = Instant::now();

    let (content_type, disposition, bytes) = match req.mode.as_str() {
        "txt" => render_text_content(&req.template, &payload, TextFormat::Txt, output_kind, "rendered_invoice.txt")?,
        "csv" => render_text_content(&req.template, &payload, TextFormat::Csv, output_kind, "rendered_invoice.csv")?,
        "xml" => render_text_content(&req.template, &payload, TextFormat::Xml, output_kind, "rendered_report.xml")?,
        "docx" => {
            let tpl = templates::build_docx_bytes(&req.template)
                .map_err(|e| (StatusCode::UNPROCESSABLE_ENTITY, e.to_string()))?;
            let docx = DocxEngine::generate_from_bytes(&tpl, &payload)
                .map_err(|e| (StatusCode::UNPROCESSABLE_ENTITY, e.to_string()))?;
            finalize_docx(docx, output_kind, "rendered_invoice.docx")
                .map_err(|e| (StatusCode::UNPROCESSABLE_ENTITY, e))?
        }
        "docx_merge" => {
            let cover_tpl = resolve_docx_source(
                req.cover_base64.as_deref(),
                req.cover_template.as_deref().or(Some(templates::default_cover_document_xml())),
                "Template Cover DOCX tidak boleh kosong pada mode DOCX Merge.",
            )
            .map_err(|e| (StatusCode::BAD_REQUEST, e))?;
            let cover_out = DocxEngine::generate_from_bytes(&cover_tpl, &payload)
                .map_err(|e| (StatusCode::UNPROCESSABLE_ENTITY, e.to_string()))?;

            let mut children_out = Vec::new();
            if let Some(parts) = req.attachments.as_ref().filter(|p| !p.is_empty()) {
                for (idx, part) in parts.iter().enumerate() {
                    let label = part
                        .label
                        .as_deref()
                        .or(part.filename.as_deref())
                        .unwrap_or("Lampiran");
                    let raw_part = resolve_merge_part_bytes(part).map_err(|e| {
                        (
                            StatusCode::BAD_REQUEST,
                            format!("{} #{}: {}", label, idx + 1, e),
                        )
                    })?;
                    let rendered_part = DocxEngine::generate_from_bytes(&raw_part, &payload)
                        .map_err(|e| (StatusCode::UNPROCESSABLE_ENTITY, e.to_string()))?;
                    children_out.push(rendered_part);
                }
            } else {
                if req.template.trim().is_empty() {
                    return Err((
                        StatusCode::BAD_REQUEST,
                        "Minimal harus ada satu lampiran DOCX.".to_string(),
                    ));
                }
                let invoice_tpl = templates::build_docx_bytes(&req.template)
                    .map_err(|e| (StatusCode::UNPROCESSABLE_ENTITY, e.to_string()))?;
                let invoice_out = DocxEngine::generate_from_bytes(&invoice_tpl, &payload)
                    .map_err(|e| (StatusCode::UNPROCESSABLE_ENTITY, e.to_string()))?;
                children_out.push(invoice_out);
            }

            let merged = DocxMerger::merge_from_bytes(&cover_out, &children_out)
                .map_err(|e| (StatusCode::UNPROCESSABLE_ENTITY, e.to_string()))?;
            finalize_docx(merged, output_kind, "rendered_merged_report.docx")
                .map_err(|e| (StatusCode::UNPROCESSABLE_ENTITY, e))?
        }
        "xlsx" => {
            let tpl = templates::build_xlsx_bytes(&req.template)
                .map_err(|e| (StatusCode::UNPROCESSABLE_ENTITY, e.to_string()))?;
            let xlsx = XlsxEngine::generate_from_bytes(&tpl, &payload)
                .map_err(|e| (StatusCode::UNPROCESSABLE_ENTITY, e.to_string()))?;
            finalize_xlsx(xlsx, output_kind, "rendered_invoice.xlsx")
                .map_err(|e| (StatusCode::UNPROCESSABLE_ENTITY, e))?
        }
        other => {
            return Err((
                StatusCode::BAD_REQUEST,
                format!("Mode render tidak dikenal: {}", other),
            ));
        }
    };

    let elapsed_ms = format!("{:.2}", start.elapsed().as_secs_f64() * 1000.0);
    Ok(RenderedOutput {
        content_type,
        disposition,
        bytes,
        elapsed_ms,
    })
}

fn execute_upload_render(
    req: UploadRenderRequest,
    payload: GenerationPayload,
) -> Result<RenderedOutput, (StatusCode, String)> {
    let main_bytes = decode_base64(&req.file_base64)
        .map_err(|e| (StatusCode::BAD_REQUEST, format!("Base64 file utama tidak valid: {}", e)))?;
    let mut decoded_attachments = Vec::new();
    for att in req.attachments.unwrap_or_default() {
        let att_bytes = decode_base64(&att.file_base64).map_err(|e| {
            (
                StatusCode::BAD_REQUEST,
                format!("Base64 lampiran '{}' tidak valid: {}", sanitize_filename(&att.filename), e),
            )
        })?;
        decoded_attachments.push((att.filename, att_bytes));
    }

    execute_file_render_bytes(
        req.mode.as_deref(),
        &req.filename,
        main_bytes,
        decoded_attachments,
        payload,
        req.output_kind.as_deref().unwrap_or("text"),
    )
}

fn execute_file_render_bytes(
    mode: Option<&str>,
    filename: &str,
    main_bytes: Vec<u8>,
    attachments: Vec<(String, Vec<u8>)>,
    payload: GenerationPayload,
    output_kind: &str,
) -> Result<RenderedOutput, (StatusCode, String)> {
    let safe_name = sanitize_filename(filename);
    let ext = Path::new(&safe_name)
        .extension()
        .and_then(|s| s.to_str())
        .map(|s| s.to_ascii_lowercase())
        .unwrap_or_default();
    let is_merge = mode == Some("docx_merge") || !attachments.is_empty();

    let start = Instant::now();

    let (content_type, disposition, bytes) = if is_merge {
        if ext != "docx" {
            return Err((
                StatusCode::BAD_REQUEST,
                "Mode DOCX Merge memerlukan file sampul berformat .docx.".to_string(),
            ));
        }
        let cover_out = DocxEngine::generate_from_bytes(&main_bytes, &payload)
            .map_err(|e| (StatusCode::UNPROCESSABLE_ENTITY, e.to_string()))?;

        let mut children_out = Vec::with_capacity(attachments.len().max(1));
        if attachments.is_empty() {
            let default_app = templates::build_docx_bytes(templates::default_invoice_document_xml())
                .map_err(|e| (StatusCode::UNPROCESSABLE_ENTITY, e.to_string()))?;
            let rendered_default = DocxEngine::generate_from_bytes(&default_app, &payload)
                .map_err(|e| (StatusCode::UNPROCESSABLE_ENTITY, e.to_string()))?;
            children_out.push(rendered_default);
        } else {
            for (att_name, att_bytes) in &attachments {
                let att_ext = Path::new(att_name)
                    .extension()
                    .and_then(|s| s.to_str())
                    .map(|s| s.to_ascii_lowercase())
                    .unwrap_or_default();
                if att_ext != "docx" {
                    return Err((
                        StatusCode::BAD_REQUEST,
                        format!("Lampiran '{}' harus berformat .docx.", sanitize_filename(att_name)),
                    ));
                }
                let rendered_att = DocxEngine::generate_from_bytes(att_bytes, &payload)
                    .map_err(|e| (StatusCode::UNPROCESSABLE_ENTITY, e.to_string()))?;
                children_out.push(rendered_att);
            }
        }

        let merged = DocxMerger::merge_from_bytes(&cover_out, &children_out)
            .map_err(|e| (StatusCode::UNPROCESSABLE_ENTITY, e.to_string()))?;
        finalize_docx(merged, output_kind, &format!("merged_{}", safe_name))
            .map_err(|e| (StatusCode::UNPROCESSABLE_ENTITY, e))?
    } else if ext == "docx" {
        let docx = DocxEngine::generate_from_bytes(&main_bytes, &payload)
            .map_err(|e| (StatusCode::UNPROCESSABLE_ENTITY, e.to_string()))?;
        finalize_docx(docx, output_kind, &format!("rendered_{}", safe_name))
            .map_err(|e| (StatusCode::UNPROCESSABLE_ENTITY, e))?
    } else if ext == "xlsx" {
        let xlsx = XlsxEngine::generate_from_bytes(&main_bytes, &payload)
            .map_err(|e| (StatusCode::UNPROCESSABLE_ENTITY, e.to_string()))?;
        finalize_xlsx(xlsx, output_kind, &format!("rendered_{}", safe_name))
            .map_err(|e| (StatusCode::UNPROCESSABLE_ENTITY, e))?
    } else if let Some(fmt) = TextFormat::from_ext(&ext) {
        let out_bytes = TextEngine::generate_from_bytes(&main_bytes, fmt, &payload)
            .map_err(|e| (StatusCode::UNPROCESSABLE_ENTITY, e.to_string()))?;
        let mime = text_mime_for_ext(&ext);
        let disp = if output_kind == "binary" {
            Some(format!("attachment; filename=\"rendered_{}\"", safe_name))
        } else {
            None
        };
        (mime, disp, out_bytes)
    } else {
        return Err((
            StatusCode::BAD_REQUEST,
            format!(
                "Format file '.{}' tidak didukung. Gunakan .docx, .xlsx, .txt, .csv, .xml, .json, atau .html.",
                ext
            ),
        ));
    };

    let elapsed_ms = format!("{:.2}", start.elapsed().as_secs_f64() * 1000.0);
    Ok(RenderedOutput {
        content_type,
        disposition,
        bytes,
        elapsed_ms,
    })
}

fn render_text_content(
    template: &str,
    payload: &GenerationPayload,
    format: TextFormat,
    output_kind: &str,
    download_name: &str,
) -> Result<(&'static str, Option<String>, Vec<u8>), (StatusCode, String)> {
    let rendered = TextEngine::process_content(template, payload, format)
        .map_err(|e| (StatusCode::UNPROCESSABLE_ENTITY, e.to_string()))?;
    let mime = match format {
        TextFormat::Txt => "text/plain; charset=utf-8",
        TextFormat::Csv => "text/csv; charset=utf-8",
        TextFormat::Xml => "application/xml; charset=utf-8",
    };
    let disp = if output_kind == "binary" {
        Some(format!("attachment; filename=\"{}\"", download_name))
    } else {
        None
    };
    Ok((mime, disp, rendered.into_bytes()))
}

fn finalize_docx(
    docx_bytes: Vec<u8>,
    output_kind: &str,
    download_name: &str,
) -> Result<(&'static str, Option<String>, Vec<u8>), String> {
    match output_kind {
        "pdf" => {
            let pdf =
                PdfConverter::convert_from_bytes_with_engine(&docx_bytes, "docx", PdfEngine::Pure)
                    .map_err(|e| e.to_string())?;
            let pdf_name = download_name.trim_end_matches(".docx").to_string() + ".pdf";
            Ok((
                "application/pdf",
                Some(format!("inline; filename=\"{}\"", pdf_name)),
                pdf,
            ))
        }
        "inspect_xml" => {
            let xml = extract_zip_entry(&docx_bytes, "word/document.xml")?;
            Ok(("application/xml; charset=utf-8", None, xml))
        }
        _ => Ok((
            "application/vnd.openxmlformats-officedocument.wordprocessingml.document",
            Some(format!("attachment; filename=\"{}\"", download_name)),
            docx_bytes,
        )),
    }
}

fn finalize_xlsx(
    xlsx_bytes: Vec<u8>,
    output_kind: &str,
    download_name: &str,
) -> Result<(&'static str, Option<String>, Vec<u8>), String> {
    match output_kind {
        "pdf" => {
            let pdf =
                PdfConverter::convert_from_bytes_with_engine(&xlsx_bytes, "xlsx", PdfEngine::Pure)
                    .map_err(|e| e.to_string())?;
            let pdf_name = download_name.trim_end_matches(".xlsx").to_string() + ".pdf";
            Ok((
                "application/pdf",
                Some(format!("inline; filename=\"{}\"", pdf_name)),
                pdf,
            ))
        }
        "inspect_xml" => {
            let xml = extract_zip_entry(&xlsx_bytes, "xl/worksheets/sheet1.xml")?;
            Ok(("application/xml; charset=utf-8", None, xml))
        }
        _ => Ok((
            "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet",
            Some(format!("attachment; filename=\"{}\"", download_name)),
            xlsx_bytes,
        )),
    }
}

fn text_mime_for_ext(ext: &str) -> &'static str {
    match ext {
        "csv" => "text/csv; charset=utf-8",
        "xml" => "application/xml; charset=utf-8",
        "json" => "application/json; charset=utf-8",
        "html" | "htm" => "text/html; charset=utf-8",
        _ => "text/plain; charset=utf-8",
    }
}

fn normalize_image_ext(raw: &str) -> String {
    let lower = raw.trim().trim_start_matches('.').to_ascii_lowercase();
    match lower.as_str() {
        "jpeg" | "jpg" | "image/jpeg" => "jpeg".to_string(),
        "png" | "image/png" => "png".to_string(),
        _ => "png".to_string(),
    }
}

fn sanitize_filename(name: &str) -> String {
    let base = Path::new(name)
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or("template.bin");
    let clean: String = base
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '.' || c == '-' || c == '_' {
                c
            } else {
                '_'
            }
        })
        .collect();
    if clean.is_empty() {
        "template.bin".to_string()
    } else {
        clean
    }
}

fn decode_base64(input: &str) -> Result<Vec<u8>, String> {
    let trimmed = input.trim();
    let b64 = if let Some(idx) = trimmed.find(";base64,") {
        &trimmed[idx + 8..]
    } else {
        trimmed
    };

    let mut clean = Vec::with_capacity(b64.len());
    for b in b64.bytes() {
        if !b.is_ascii_whitespace() {
            clean.push(b);
        }
    }

    if clean.is_empty() {
        return Err("Data base64 kosong".into());
    }
    if clean.len() % 4 != 0 {
        return Err("Panjang base64 tidak valid".into());
    }

    let mut out = Vec::with_capacity((clean.len() / 4) * 3);
    for (idx, chunk) in clean.chunks_exact(4).enumerate() {
        let is_last = (idx + 1) * 4 == clean.len();
        let a = b64_val(chunk[0])?;
        let b = b64_val(chunk[1])?;
        let c = if chunk[2] == b'=' {
            if !is_last || chunk[3] != b'=' {
                return Err("Padding base64 tidak valid".into());
            }
            None
        } else {
            Some(b64_val(chunk[2])?)
        };
        let d = if chunk[3] == b'=' {
            if !is_last {
                return Err("Padding base64 di tengah stream".into());
            }
            None
        } else {
            Some(b64_val(chunk[3])?)
        };

        out.push((a << 2) | (b >> 4));
        if let Some(cv) = c {
            out.push((b << 4) | (cv >> 2));
            if let Some(dv) = d {
                out.push((cv << 6) | dv);
            }
        }
    }

    Ok(out)
}

fn b64_val(byte: u8) -> Result<u8, String> {
    match byte {
        b'A'..=b'Z' => Ok(byte - b'A'),
        b'a'..=b'z' => Ok(byte - b'a' + 26),
        b'0'..=b'9' => Ok(byte - b'0' + 52),
        b'+' => Ok(62),
        b'/' => Ok(63),
        other => Err(format!("Karakter base64 tidak sah: 0x{:02X}", other)),
    }
}

fn extract_zip_entry(zip_bytes: &[u8], entry_name: &str) -> Result<Vec<u8>, String> {
    let mut archive = ZipArchive::new(Cursor::new(zip_bytes)).map_err(|e| e.to_string())?;
    let mut entry = archive.by_name(entry_name).map_err(|e| e.to_string())?;
    let mut out = Vec::new();
    entry.read_to_end(&mut out).map_err(|e| e.to_string())?;
    Ok(out)
}

fn json_error(status: StatusCode, message: &str) -> Response {
    let body = json!({ "error": message }).to_string();
    Response::builder()
        .status(status)
        .header(header::CONTENT_TYPE, "application/json; charset=utf-8")
        .body(Body::from(body))
        .unwrap_or_else(|_| (status, message.to_string()).into_response())
}
