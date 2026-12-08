use base64::{engine::general_purpose::STANDARD, Engine as _};
use doc_template_engine::{
    DocxEngine, DocxMerger, GenerationPayload, PdfConverter, PdfEngine, TextEngine, TextFormat,
    XlsxEngine,
};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::io::{Cursor, Read, Write};
use std::path::Path;
use wasm_bindgen::prelude::*;
use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, ZipArchive, ZipWriter};

#[path = "../../src/templates.rs"]
#[allow(dead_code)]
mod templates;

const DEFAULT_PAYLOAD_JSON: &str = include_str!("../../data/payload.json");

#[derive(Serialize)]
struct WasmResponse {
    ok: bool,
    status: u16,
    content_type: &'static str,
    disposition: Option<String>,
    body_base64: String,
    error: Option<String>,
}

#[derive(Debug, Deserialize)]
struct MergePart {
    label: Option<String>,
    xml: Option<String>,
    filename: Option<String>,
    file_base64: Option<String>,
}

#[derive(Debug, Deserialize)]
struct RenderRequest {
    mode: String,
    template: String,
    cover_template: Option<String>,
    cover_base64: Option<String>,
    attachments: Option<Vec<MergePart>>,
    payload: String,
    output_kind: Option<String>,
    include_logo: Option<bool>,
    custom_logo_base64: Option<String>,
    custom_logo_ext: Option<String>,
}

#[derive(Debug, Deserialize)]
struct TemplatePreviewRequest {
    format: String,
    template_xml: Option<String>,
    file_base64: Option<String>,
    cover_xml: Option<String>,
    cover_base64: Option<String>,
    attachments: Option<Vec<MergePart>>,
}

#[derive(Debug, Deserialize)]
struct TemplateDownloadRequest {
    mode: String,
    template: Option<String>,
    part: Option<String>,
}

#[derive(Debug, Deserialize)]
struct ExtractXmlRequest {
    format: String,
    file_base64: String,
}

#[derive(Debug, Deserialize)]
struct UploadedFile {
    filename: String,
    file_base64: String,
}

#[derive(Debug, Deserialize)]
struct UploadRenderRequest {
    mode: Option<String>,
    filename: String,
    file_base64: String,
    attachments: Option<Vec<UploadedFile>>,
    payload: String,
    output_kind: Option<String>,
    include_logo: Option<bool>,
    custom_logo_base64: Option<String>,
    custom_logo_ext: Option<String>,
}

fn ok_envelope(content_type: &'static str, disposition: Option<String>, bytes: &[u8]) -> String {
    serde_json::to_string(&WasmResponse {
        ok: true,
        status: 200,
        content_type,
        disposition,
        body_base64: STANDARD.encode(bytes),
        error: None,
    })
    .unwrap_or_else(|e| err_envelope(500, &e.to_string()))
}

fn err_envelope(status: u16, message: &str) -> String {
    serde_json::to_string(&WasmResponse {
        ok: false,
        status,
        content_type: "application/json; charset=utf-8",
        disposition: None,
        body_base64: String::new(),
        error: Some(message.to_string()),
    })
    .unwrap_or_else(|_| "{\"ok\":false,\"status\":500,\"error\":\"serialization error\"}".to_string())
}

fn decode_base64(input: &str) -> Result<Vec<u8>, String> {
    let trimmed = input.trim();
    let b64 = if let Some(idx) = trimmed.find(";base64,") {
        &trimmed[idx + 8..]
    } else {
        trimmed
    };
    let clean: String = b64.chars().filter(|c| !c.is_ascii_whitespace()).collect();
    if clean.is_empty() {
        return Err("Data base64 kosong".to_string());
    }
    STANDARD
        .decode(clean.as_bytes())
        .map_err(|e| format!("Base64 tidak valid: {}", e))
}

fn normalize_image_ext(raw: &str) -> String {
    match raw.trim().trim_start_matches('.').to_ascii_lowercase().as_str() {
        "jpeg" | "jpg" | "image/jpeg" => "jpeg".to_string(),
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

fn extract_zip_entry(zip_bytes: &[u8], entry_name: &str) -> Result<Vec<u8>, String> {
    let mut archive = ZipArchive::new(Cursor::new(zip_bytes)).map_err(|e| e.to_string())?;
    let mut entry = archive.by_name(entry_name).map_err(|e| e.to_string())?;
    let mut out = Vec::new();
    entry.read_to_end(&mut out).map_err(|e| e.to_string())?;
    Ok(out)
}

fn prepare_payload(
    raw_json: &str,
    include_logo: bool,
    custom_logo_base64: Option<&str>,
    custom_logo_ext: Option<&str>,
) -> Result<GenerationPayload, String> {
    let mut payload = GenerationPayload::from_json_str(raw_json)
        .map_err(|e| format!("Payload JSON tidak valid: {}", e))?;
    payload.disallow_disk_images();

    if let Some(logo_b64) = custom_logo_base64.map(str::trim).filter(|s| !s.is_empty()) {
        let bytes = decode_base64(logo_b64)?;
        let ext = normalize_image_ext(custom_logo_ext.unwrap_or("png"));
        payload.image_blobs.insert("logo".into(), (ext, bytes));
    } else if include_logo {
        payload
            .image_blobs
            .insert("logo".into(), ("png".into(), templates::sample_logo_png()));
    }
    Ok(payload)
}

fn resolve_docx_source(
    file_base64: Option<&str>,
    xml: Option<&str>,
    empty_msg: &str,
) -> Result<Vec<u8>, String> {
    if let Some(b64) = file_base64.map(str::trim).filter(|s| !s.is_empty()) {
        decode_base64(b64)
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
        decode_base64(b64)
    } else if let Some(xml) = part.xml.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
        templates::build_docx_bytes(xml).map_err(|e| e.to_string())
    } else {
        Err("Konten lampiran tidak boleh kosong.".to_string())
    }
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

fn render_text_content(
    template: &str,
    payload: &GenerationPayload,
    format: TextFormat,
    output_kind: &str,
    download_name: &str,
) -> Result<(&'static str, Option<String>, Vec<u8>), (u16, String)> {
    let rendered =
        TextEngine::process_content(template, payload, format).map_err(|e| (422, e.to_string()))?;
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

#[wasm_bindgen]
pub fn wasm_presets() -> String {
    let body: Value = json!({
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
    });
    ok_envelope("application/json; charset=utf-8", None, body.to_string().as_bytes())
}

#[wasm_bindgen]
pub fn wasm_render(req_json: &str) -> String {
    let req: RenderRequest = match serde_json::from_str(req_json) {
        Ok(r) => r,
        Err(e) => return err_envelope(400, &format!("Request JSON tidak valid: {}", e)),
    };
    if req.mode != "docx_merge" && req.template.trim().is_empty() {
        return err_envelope(400, "Template tidak boleh kosong.");
    }
    let payload = match prepare_payload(
        &req.payload,
        req.include_logo.unwrap_or(true),
        req.custom_logo_base64.as_deref(),
        req.custom_logo_ext.as_deref(),
    ) {
        Ok(p) => p,
        Err(msg) => return err_envelope(400, &msg),
    };
    let output_kind = req.output_kind.as_deref().unwrap_or("text");

    let rendered: Result<(&'static str, Option<String>, Vec<u8>), (u16, String)> =
        match req.mode.as_str() {
            "txt" => render_text_content(&req.template, &payload, TextFormat::Txt, output_kind, "rendered_invoice.txt"),
            "csv" => render_text_content(&req.template, &payload, TextFormat::Csv, output_kind, "rendered_invoice.csv"),
            "xml" => render_text_content(&req.template, &payload, TextFormat::Xml, output_kind, "rendered_report.xml"),
            "docx" => templates::build_docx_bytes(&req.template)
                .map_err(|e| (422, e.to_string()))
                .and_then(|tpl| DocxEngine::generate_from_bytes(&tpl, &payload).map_err(|e| (422, e.to_string())))
                .and_then(|docx| finalize_docx(docx, output_kind, "rendered_invoice.docx").map_err(|e| (422, e))),
            "docx_merge" => {
                let cover_tpl = match resolve_docx_source(
                    req.cover_base64.as_deref(),
                    req.cover_template.as_deref().or(Some(templates::default_cover_document_xml())),
                    "Template Cover DOCX tidak boleh kosong pada mode DOCX Merge.",
                ) {
                    Ok(v) => v,
                    Err(e) => return err_envelope(400, &e),
                };
                let cover_out = match DocxEngine::generate_from_bytes(&cover_tpl, &payload) {
                    Ok(v) => v,
                    Err(e) => return err_envelope(422, &e.to_string()),
                };
                let mut children_out = Vec::new();
                if let Some(parts) = req.attachments.as_ref().filter(|p| !p.is_empty()) {
                    for (idx, part) in parts.iter().enumerate() {
                        let label = part.label.as_deref().or(part.filename.as_deref()).unwrap_or("Lampiran");
                        let raw_part = match resolve_merge_part_bytes(part) {
                            Ok(v) => v,
                            Err(e) => return err_envelope(400, &format!("{} #{}: {}", label, idx + 1, e)),
                        };
                        match DocxEngine::generate_from_bytes(&raw_part, &payload) {
                            Ok(v) => children_out.push(v),
                            Err(e) => return err_envelope(422, &e.to_string()),
                        }
                    }
                } else {
                    if req.template.trim().is_empty() {
                        return err_envelope(400, "Minimal harus ada satu lampiran DOCX.");
                    }
                    let invoice_tpl = match templates::build_docx_bytes(&req.template) {
                        Ok(v) => v,
                        Err(e) => return err_envelope(422, &e.to_string()),
                    };
                    match DocxEngine::generate_from_bytes(&invoice_tpl, &payload) {
                        Ok(v) => children_out.push(v),
                        Err(e) => return err_envelope(422, &e.to_string()),
                    }
                }
                DocxMerger::merge_from_bytes(&cover_out, &children_out)
                    .map_err(|e| (422, e.to_string()))
                    .and_then(|merged| finalize_docx(merged, output_kind, "rendered_merged_report.docx").map_err(|e| (422, e)))
            }
            "xlsx" => templates::build_xlsx_bytes(&req.template)
                .map_err(|e| (422, e.to_string()))
                .and_then(|tpl| XlsxEngine::generate_from_bytes(&tpl, &payload).map_err(|e| (422, e.to_string())))
                .and_then(|xlsx| finalize_xlsx(xlsx, output_kind, "rendered_invoice.xlsx").map_err(|e| (422, e))),
            other => Err((400, format!("Mode render tidak dikenal: {}", other))),
        };

    match rendered {
        Ok((ct, disp, bytes)) => ok_envelope(ct, disp, &bytes),
        Err((status, msg)) => err_envelope(status, &msg),
    }
}

#[wasm_bindgen]
pub fn wasm_render_upload(req_json: &str) -> String {
    let req: UploadRenderRequest = match serde_json::from_str(req_json) {
        Ok(r) => r,
        Err(e) => return err_envelope(400, &format!("Request JSON tidak valid: {}", e)),
    };
    if req.file_base64.trim().is_empty() {
        return err_envelope(400, "File template unggahan masih kosong.");
    }
    let payload = match prepare_payload(
        &req.payload,
        req.include_logo.unwrap_or(true),
        req.custom_logo_base64.as_deref(),
        req.custom_logo_ext.as_deref(),
    ) {
        Ok(p) => p,
        Err(msg) => return err_envelope(400, &msg),
    };
    let main_bytes = match decode_base64(&req.file_base64) {
        Ok(b) => b,
        Err(msg) => return err_envelope(400, &msg),
    };
    let safe_name = sanitize_filename(&req.filename);
    let ext = Path::new(&safe_name)
        .extension()
        .and_then(|s| s.to_str())
        .map(|s| s.to_ascii_lowercase())
        .unwrap_or_default();
    let output_kind = req.output_kind.as_deref().unwrap_or("text");
    let attachments = req.attachments.unwrap_or_default();
    let is_merge = req.mode.as_deref() == Some("docx_merge") || !attachments.is_empty();

    let rendered: Result<(&'static str, Option<String>, Vec<u8>), (u16, String)> = if is_merge {
        if ext != "docx" {
            return err_envelope(400, "Mode DOCX Merge memerlukan file sampul berformat .docx.");
        }
        let cover_out = match DocxEngine::generate_from_bytes(&main_bytes, &payload) {
            Ok(v) => v,
            Err(e) => return err_envelope(422, &e.to_string()),
        };
        let mut children_out = Vec::with_capacity(attachments.len().max(1));
        if attachments.is_empty() {
            let default_app = match templates::build_docx_bytes(templates::default_invoice_document_xml()) {
                Ok(v) => v,
                Err(e) => return err_envelope(422, &e.to_string()),
            };
            match DocxEngine::generate_from_bytes(&default_app, &payload) {
                Ok(v) => children_out.push(v),
                Err(e) => return err_envelope(422, &e.to_string()),
            }
        } else {
            for att in &attachments {
                let att_ext = Path::new(&att.filename)
                    .extension()
                    .and_then(|s| s.to_str())
                    .map(|s| s.to_ascii_lowercase())
                    .unwrap_or_default();
                if att_ext != "docx" {
                    return err_envelope(
                        400,
                        &format!("Lampiran '{}' harus berformat .docx.", sanitize_filename(&att.filename)),
                    );
                }
                let att_bytes = match decode_base64(&att.file_base64) {
                    Ok(v) => v,
                    Err(e) => return err_envelope(400, &e),
                };
                match DocxEngine::generate_from_bytes(&att_bytes, &payload) {
                    Ok(v) => children_out.push(v),
                    Err(e) => return err_envelope(422, &e.to_string()),
                }
            }
        }
        DocxMerger::merge_from_bytes(&cover_out, &children_out)
            .map_err(|e| (422, e.to_string()))
            .and_then(|merged| finalize_docx(merged, output_kind, &format!("merged_{}", safe_name)).map_err(|e| (422, e)))
    } else if ext == "docx" {
        DocxEngine::generate_from_bytes(&main_bytes, &payload)
            .map_err(|e| (422, e.to_string()))
            .and_then(|docx| finalize_docx(docx, output_kind, &format!("rendered_{}", safe_name)).map_err(|e| (422, e)))
    } else if ext == "xlsx" {
        XlsxEngine::generate_from_bytes(&main_bytes, &payload)
            .map_err(|e| (422, e.to_string()))
            .and_then(|xlsx| finalize_xlsx(xlsx, output_kind, &format!("rendered_{}", safe_name)).map_err(|e| (422, e)))
    } else if let Some(fmt) = TextFormat::from_ext(&ext) {
        TextEngine::generate_from_bytes(&main_bytes, fmt, &payload)
            .map_err(|e| (422, e.to_string()))
            .map(|out| {
                let disp = if output_kind == "binary" {
                    Some(format!("attachment; filename=\"rendered_{}\"", safe_name))
                } else {
                    None
                };
                (text_mime_for_ext(&ext), disp, out)
            })
    } else {
        Err((400, format!("Format file '.{}' tidak didukung.", ext)))
    };

    match rendered {
        Ok((ct, disp, bytes)) => ok_envelope(ct, disp, &bytes),
        Err((status, msg)) => err_envelope(status, &msg),
    }
}

#[wasm_bindgen]
pub fn wasm_preview_template(req_json: &str) -> String {
    let req: TemplatePreviewRequest = match serde_json::from_str(req_json) {
        Ok(r) => r,
        Err(e) => return err_envelope(400, &format!("Request JSON tidak valid: {}", e)),
    };

    let (ext, raw_bytes): (&str, Vec<u8>) = match req.format.as_str() {
        "docx" => {
            let bytes = match resolve_docx_source(
                req.file_base64.as_deref(),
                req.template_xml.as_deref(),
                "Template DOCX kosong.",
            ) {
                Ok(v) => v,
                Err(e) => return err_envelope(400, &e),
            };
            ("docx", bytes)
        }
        "xlsx" => {
            let bytes = if let Some(b64) = req.file_base64.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
                match decode_base64(b64) {
                    Ok(v) => v,
                    Err(e) => return err_envelope(400, &e),
                }
            } else if let Some(xml) = req.template_xml.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
                match templates::build_xlsx_bytes(xml) {
                    Ok(v) => v,
                    Err(e) => return err_envelope(422, &e.to_string()),
                }
            } else {
                return err_envelope(400, "Template XLSX kosong.");
            };
            ("xlsx", bytes)
        }
        "docx_merge" => {
            let cover_bytes = match resolve_docx_source(
                req.cover_base64.as_deref(),
                req.cover_xml.as_deref().or(Some(templates::default_cover_document_xml())),
                "Template Cover DOCX kosong.",
            ) {
                Ok(v) => v,
                Err(e) => return err_envelope(400, &e),
            };
            let mut children = Vec::new();
            if let Some(parts) = req.attachments.as_ref().filter(|p| !p.is_empty()) {
                for (idx, part) in parts.iter().enumerate() {
                    let label = part.label.as_deref().or(part.filename.as_deref()).unwrap_or("Lampiran");
                    match resolve_merge_part_bytes(part) {
                        Ok(v) => children.push(v),
                        Err(e) => return err_envelope(400, &format!("{} #{}: {}", label, idx + 1, e)),
                    }
                }
            }
            let merged = if children.is_empty() {
                cover_bytes
            } else {
                match DocxMerger::merge_from_bytes(&cover_bytes, &children) {
                    Ok(v) => v,
                    Err(e) => return err_envelope(422, &e.to_string()),
                }
            };
            ("docx", merged)
        }
        other => return err_envelope(400, &format!("Format pratinjau tidak didukung: {}", other)),
    };

    match PdfConverter::convert_from_bytes_with_engine(&raw_bytes, ext, PdfEngine::Pure) {
        Ok(pdf) => ok_envelope("application/pdf", Some("inline; filename=\"template_preview.pdf\"".to_string()), &pdf),
        Err(e) => err_envelope(422, &e.to_string()),
    }
}

#[wasm_bindgen]
pub fn wasm_extract_xml(req_json: &str) -> String {
    let req: ExtractXmlRequest = match serde_json::from_str(req_json) {
        Ok(r) => r,
        Err(e) => return err_envelope(400, &format!("Request JSON tidak valid: {}", e)),
    };
    let entry = match req.format.as_str() {
        "docx" => "word/document.xml",
        "xlsx" => "xl/worksheets/sheet1.xml",
        other => return err_envelope(400, &format!("Format ekstraksi XML tidak dikenal: {}", other)),
    };
    let bytes = match decode_base64(&req.file_base64) {
        Ok(b) => b,
        Err(e) => return err_envelope(400, &e),
    };
    match extract_zip_entry(&bytes, entry) {
        Ok(xml) => ok_envelope("application/xml; charset=utf-8", None, &xml),
        Err(e) => err_envelope(422, &format!("Gagal mengekstrak {}: {}", entry, e)),
    }
}

#[wasm_bindgen]
pub fn wasm_download_template(req_json: &str) -> String {
    let req: TemplateDownloadRequest = match serde_json::from_str(req_json) {
        Ok(r) => r,
        Err(e) => return err_envelope(400, &format!("Request JSON tidak valid: {}", e)),
    };
    let part = req.part.as_deref().unwrap_or("main");
    let tpl_override = req.template.as_deref().map(str::trim).filter(|s| !s.is_empty());

    let built: Result<(&'static str, String, Vec<u8>), String> = match req.mode.as_str() {
        "txt" => Ok((
            "text/plain; charset=utf-8",
            "template_invoice.txt".to_string(),
            tpl_override.unwrap_or(templates::default_txt_template()).as_bytes().to_vec(),
        )),
        "csv" => Ok((
            "text/csv; charset=utf-8",
            "template_invoice.csv".to_string(),
            tpl_override.unwrap_or(templates::default_csv_template()).as_bytes().to_vec(),
        )),
        "xml" => Ok((
            "application/xml; charset=utf-8",
            "template_report.xml".to_string(),
            tpl_override.unwrap_or(templates::default_xml_template()).as_bytes().to_vec(),
        )),
        "docx" => templates::build_docx_bytes(tpl_override.unwrap_or(templates::default_invoice_document_xml()))
            .map(|b| ("application/vnd.openxmlformats-officedocument.wordprocessingml.document", "template_invoice.docx".to_string(), b))
            .map_err(|e| e.to_string()),
        "docx_merge" => {
            let (xml, filename) = if part == "cover" {
                (tpl_override.unwrap_or(templates::default_cover_document_xml()), "template_cover.docx".to_string())
            } else {
                (tpl_override.unwrap_or(templates::default_invoice_document_xml()), "template_lampiran.docx".to_string())
            };
            templates::build_docx_bytes(xml)
                .map(|b| ("application/vnd.openxmlformats-officedocument.wordprocessingml.document", filename, b))
                .map_err(|e| e.to_string())
        }
        "xlsx" => templates::build_xlsx_bytes(tpl_override.unwrap_or(templates::default_invoice_sheet_xml()))
            .map(|b| ("application/vnd.openxmlformats-officedocument.spreadsheetml.sheet", "template_invoice.xlsx".to_string(), b))
            .map_err(|e| e.to_string()),
        other => Err(format!("Mode template tidak dikenal: {}", other)),
    };

    match built {
        Ok((ct, fname, bytes)) => ok_envelope(ct, Some(format!("attachment; filename=\"{}\"", fname)), &bytes),
        Err(msg) => err_envelope(400, &msg),
    }
}

#[wasm_bindgen]
pub fn wasm_get_template_file(file: &str) -> String {
    let built: Result<(&'static str, &'static str, Vec<u8>), (u16, String)> = match file {
        "template_invoice.txt" => Ok(("text/plain; charset=utf-8", "template_invoice.txt", templates::default_txt_template().as_bytes().to_vec())),
        "template_invoice.csv" => Ok(("text/csv; charset=utf-8", "template_invoice.csv", templates::default_csv_template().as_bytes().to_vec())),
        "template_report.xml" => Ok(("application/xml; charset=utf-8", "template_report.xml", templates::default_xml_template().as_bytes().to_vec())),
        "template_invoice.docx" => templates::build_docx_bytes(templates::default_invoice_document_xml())
            .map(|b| ("application/vnd.openxmlformats-officedocument.wordprocessingml.document", "template_invoice.docx", b))
            .map_err(|e| (500, e.to_string())),
        "template_cover.docx" => templates::build_docx_bytes(templates::default_cover_document_xml())
            .map(|b| ("application/vnd.openxmlformats-officedocument.wordprocessingml.document", "template_cover.docx", b))
            .map_err(|e| (500, e.to_string())),
        "template_lampiran.docx" => templates::build_docx_bytes(templates::default_invoice_document_xml())
            .map(|b| ("application/vnd.openxmlformats-officedocument.wordprocessingml.document", "template_lampiran.docx", b))
            .map_err(|e| (500, e.to_string())),
        "template_invoice.xlsx" => templates::build_xlsx_bytes(templates::default_invoice_sheet_xml())
            .map(|b| ("application/vnd.openxmlformats-officedocument.spreadsheetml.sheet", "template_invoice.xlsx", b))
            .map_err(|e| (500, e.to_string())),
        "payload.json" => Ok(("application/json; charset=utf-8", "payload.json", DEFAULT_PAYLOAD_JSON.trim().as_bytes().to_vec())),
        "semua_template.zip" => build_all_templates_zip().map(|b| ("application/zip", "semua_template.zip", b)).map_err(|e| (500, e)),
        _ => Err((404, "Template tidak ditemukan.".to_string())),
    };

    match built {
        Ok((ct, fname, bytes)) => ok_envelope(ct, Some(format!("attachment; filename=\"{}\"", fname)), &bytes),
        Err((status, msg)) => err_envelope(status, &msg),
    }
}
