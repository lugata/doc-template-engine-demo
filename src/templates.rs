use std::fs;
use std::io::{Cursor, Write};
use std::path::Path;
use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, ZipWriter};

pub fn default_txt_template() -> &'static str {
    "\
==================================================
${perusahaan}
==================================================
No. Dokumen : ${no_dokumen}
Tanggal     : ${tanggal}
Pelanggan   : ${pelanggan}

Rincian Item:
$Mulai_Ulang{items}
- [${no}] ${nama} (Qty: ${qty} x Rp ${harga}) = Rp ${subtotal}
$Akhir_Ulang

Catatan: ${catatan}
"
}

pub fn default_csv_template() -> &'static str {
    "\
Dokumen,${no_dokumen}
Perusahaan,${perusahaan}
Pelanggan,${pelanggan}
Tanggal,${tanggal}

No,Nama Item,Qty,Harga,Subtotal
$Ulang_Grup{items.no},$Ulang_Grup{items.nama},$Ulang_Grup{items.qty},$Ulang_Grup{items.harga},$Ulang_Grup{items.subtotal}
"
}

pub fn default_xml_template() -> &'static str {
    r#"<?xml version="1.0" encoding="UTF-8"?>
<laporan dokumen="${no_dokumen}" perusahaan="${perusahaan}" tanggal="${tanggal}">
  <pelanggan>${pelanggan}</pelanggan>
  <daftar_cabang>
<!-- $Ulang_Grup{cabang} -->
    <cabang nama="${nama}" kota="${kota}">
<!-- $Ulang_Grup{produk} -->
      <produk kode="${kode}" stok="${stok}">${nama}</produk>
<!-- $Akhir_Ulang -->
    </cabang>
<!-- $Akhir_Ulang -->
  </daftar_cabang>
  <catatan>${catatan}</catatan>
</laporan>
"#
}

pub fn default_cover_document_xml() -> &'static str {
    r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<w:document xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main" xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships">
  <w:body>
    <w:p>
      <w:pPr><w:jc w:val="center"/></w:pPr>
      <w:r><w:t>${Gambar[logo, 18x18]}</w:t></w:r>
    </w:p>
    <w:p>
      <w:pPr><w:pStyle w:val="Heading1"/><w:jc w:val="center"/></w:pPr>
      <w:r><w:t>LAPORAN &amp; INVOICE</w:t></w:r>
    </w:p>
    <w:p>
      <w:pPr><w:jc w:val="center"/></w:pPr>
      <w:r><w:rPr><w:b/></w:rPr><w:t>${perusahaan}</w:t></w:r>
    </w:p>
    <w:p><w:r><w:t>Nomor: ${no_dokumen}</w:t></w:r></w:p>
    <w:p><w:r><w:t>Tanggal: ${tanggal}</w:t></w:r></w:p>
    <w:p><w:r><w:t>Pelanggan: ${pelanggan}</w:t></w:r></w:p>
    <w:sectPr>
      <w:pgSz w:w="11906" w:h="16838"/>
      <w:pgMar w:top="1440" w:right="1440" w:bottom="1440" w:left="1440" w:header="708" w:footer="708" w:gutter="0"/>
    </w:sectPr>
  </w:body>
</w:document>"#
}

pub fn default_invoice_document_xml() -> &'static str {
    r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<w:document xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main" xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships">
  <w:body>
    <w:p>
      <w:pPr><w:pStyle w:val="Heading1"/></w:pPr>
      <w:r><w:t>Rincian Transaksi ${no_dokumen}</w:t></w:r>
    </w:p>
    <w:p><w:r><w:t>Kepada: ${pelanggan}</w:t></w:r></w:p>
    <w:tbl>
      <w:tblPr>
        <w:tblW w:w="9000" w:type="dxa"/>
        <w:tblBorders>
          <w:top w:val="single" w:sz="4" w:space="0" w:color="CCCCCC"/>
          <w:left w:val="single" w:sz="4" w:space="0" w:color="CCCCCC"/>
          <w:bottom w:val="single" w:sz="4" w:space="0" w:color="CCCCCC"/>
          <w:right w:val="single" w:sz="4" w:space="0" w:color="CCCCCC"/>
          <w:insideH w:val="single" w:sz="4" w:space="0" w:color="CCCCCC"/>
          <w:insideV w:val="single" w:sz="4" w:space="0" w:color="CCCCCC"/>
        </w:tblBorders>
      </w:tblPr>
      <w:tblGrid>
        <w:gridCol w:w="700"/>
        <w:gridCol w:w="3800"/>
        <w:gridCol w:w="900"/>
        <w:gridCol w:w="1800"/>
        <w:gridCol w:w="1800"/>
      </w:tblGrid>
      <w:tr>
        <w:tc><w:p><w:r><w:rPr><w:b/></w:rPr><w:t>No</w:t></w:r></w:p></w:tc>
        <w:tc><w:p><w:r><w:rPr><w:b/></w:rPr><w:t>Item</w:t></w:r></w:p></w:tc>
        <w:tc><w:p><w:r><w:rPr><w:b/></w:rPr><w:t>Qty</w:t></w:r></w:p></w:tc>
        <w:tc><w:p><w:r><w:rPr><w:b/></w:rPr><w:t>Harga</w:t></w:r></w:p></w:tc>
        <w:tc><w:p><w:r><w:rPr><w:b/></w:rPr><w:t>Subtotal</w:t></w:r></w:p></w:tc>
      </w:tr>
      <w:tr>
        <w:tc><w:p><w:r><w:t>$Ulang_Grup{items.no}</w:t></w:r></w:p></w:tc>
        <w:tc><w:p><w:r><w:t>$Ulang_Grup{items.nama}</w:t></w:r></w:p></w:tc>
        <w:tc><w:p><w:r><w:t>$Ulang_Grup{items.qty}</w:t></w:r></w:p></w:tc>
        <w:tc><w:p><w:r><w:t>$Ulang_Grup{items.harga}</w:t></w:r></w:p></w:tc>
        <w:tc><w:p><w:r><w:t>$Ulang_Grup{items.subtotal}</w:t></w:r></w:p></w:tc>
      </w:tr>
    </w:tbl>
    <w:p><w:r><w:t>Catatan: ${catatan}</w:t></w:r></w:p>
    <w:sectPr>
      <w:pgSz w:w="11906" w:h="16838"/>
      <w:pgMar w:top="1440" w:right="1440" w:bottom="1440" w:left="1440" w:header="708" w:footer="708" w:gutter="0"/>
    </w:sectPr>
  </w:body>
</w:document>"#
}

pub fn default_invoice_sheet_xml() -> &'static str {
    r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<worksheet xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main">
  <cols>
    <col min="1" max="1" width="8" customWidth="1"/>
    <col min="2" max="2" width="36" customWidth="1"/>
    <col min="3" max="3" width="10" customWidth="1"/>
    <col min="4" max="4" width="16" customWidth="1"/>
    <col min="5" max="5" width="18" customWidth="1"/>
  </cols>
  <sheetData>
    <row r="1">
      <c r="A1" t="inlineStr"><is><t>Invoice ${no_dokumen} - ${perusahaan}</t></is></c>
    </row>
    <row r="2">
      <c r="A2" t="inlineStr"><is><t>Pelanggan: ${pelanggan} | Tanggal: ${tanggal}</t></is></c>
    </row>
    <row r="3">
      <c r="A3" t="inlineStr"><is><t>No</t></is></c>
      <c r="B3" t="inlineStr"><is><t>Nama Item</t></is></c>
      <c r="C3" t="inlineStr"><is><t>Qty</t></is></c>
      <c r="D3" t="inlineStr"><is><t>Harga</t></is></c>
      <c r="E3" t="inlineStr"><is><t>Total</t></is></c>
    </row>
    <row r="4">
      <c r="A4" t="inlineStr"><is><t>$Ulang_Grup{items.no}</t></is></c>
      <c r="B4" t="inlineStr"><is><t>$Ulang_Grup{items.nama}</t></is></c>
      <c r="C4" t="inlineStr"><is><t>$Ulang_Grup{items.qty}</t></is></c>
      <c r="D4" t="inlineStr"><is><t>$Ulang_Grup{items.harga}</t></is></c>
      <c r="E4"><f>C4*D4</f><v>0</v></c>
    </row>
    <row r="5">
      <c r="D5" t="inlineStr"><is><t>GRAND TOTAL</t></is></c>
      <c r="E5"><f>SUM(E4:E4)</f><v>0</v></c>
    </row>
  </sheetData>
</worksheet>"#
}

/// Generate all 6 demo templates inside `dir` (used by `--cli` mode).
#[allow(dead_code)]
pub fn ensure_templates(dir: &Path) -> Result<(), Box<dyn std::error::Error>> {
    fs::create_dir_all(dir)?;

    fs::write(dir.join("invoice.txt"), default_txt_template())?;
    fs::write(dir.join("invoice.csv"), default_csv_template())?;
    fs::write(dir.join("report.xml"), default_xml_template())?;
    fs::write(
        dir.join("cover.docx"),
        build_docx_bytes(default_cover_document_xml())?,
    )?;
    fs::write(
        dir.join("invoice.docx"),
        build_docx_bytes(default_invoice_document_xml())?,
    )?;
    fs::write(
        dir.join("invoice.xlsx"),
        build_xlsx_bytes(default_invoice_sheet_xml())?,
    )?;

    Ok(())
}

/// Pack a minimal valid OOXML DOCX archive in memory around `document_xml`.
pub fn build_docx_bytes(document_xml: &str) -> Result<Vec<u8>, Box<dyn std::error::Error>> {
    let content_types = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types">
  <Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/>
  <Default Extension="xml" ContentType="application/xml"/>
  <Override PartName="/word/document.xml" ContentType="application/vnd.openxmlformats-officedocument.wordprocessingml.document.main+xml"/>
  <Override PartName="/word/styles.xml" ContentType="application/vnd.openxmlformats-officedocument.wordprocessingml.styles+xml"/>
</Types>"#;

    let root_rels = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">
  <Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument" Target="word/document.xml"/>
</Relationships>"#;

    let doc_rels = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">
  <Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/styles" Target="styles.xml"/>
</Relationships>"#;

    let styles_xml = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<w:styles xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main">
  <w:style w:type="paragraph" w:default="1" w:styleId="Normal">
    <w:name w:val="Normal"/>
    <w:rPr>
      <w:sz w:val="22"/>
    </w:rPr>
  </w:style>
  <w:style w:type="paragraph" w:styleId="Heading1">
    <w:name w:val="heading 1"/>
    <w:basedOn w:val="Normal"/>
    <w:rPr>
      <w:b/>
      <w:sz w:val="32"/>
    </w:rPr>
  </w:style>
  <w:style w:type="paragraph" w:styleId="Heading2">
    <w:name w:val="heading 2"/>
    <w:basedOn w:val="Normal"/>
    <w:rPr>
      <w:b/>
      <w:sz w:val="26"/>
    </w:rPr>
  </w:style>
</w:styles>"#;

    pack_zip_entries(&[
        ("[Content_Types].xml", content_types),
        ("_rels/.rels", root_rels),
        ("word/_rels/document.xml.rels", doc_rels),
        ("word/styles.xml", styles_xml),
        ("word/document.xml", document_xml),
    ])
}

/// Pack a minimal valid OOXML XLSX archive in memory around `sheet1_xml`.
pub fn build_xlsx_bytes(sheet1_xml: &str) -> Result<Vec<u8>, Box<dyn std::error::Error>> {
    let content_types = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types">
  <Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/>
  <Default Extension="xml" ContentType="application/xml"/>
  <Override PartName="/xl/workbook.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.sheet.main+xml"/>
  <Override PartName="/xl/worksheets/sheet1.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.worksheet+xml"/>
  <Override PartName="/xl/styles.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.styles+xml"/>
</Types>"#;

    let root_rels = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">
  <Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument" Target="xl/workbook.xml"/>
</Relationships>"#;

    let workbook_xml = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<workbook xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main" xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships">
  <sheets>
    <sheet name="Invoice" sheetId="1" r:id="rId1"/>
  </sheets>
</workbook>"#;

    let workbook_rels = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">
  <Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/worksheet" Target="worksheets/sheet1.xml"/>
  <Relationship Id="rId2" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/styles" Target="styles.xml"/>
</Relationships>"#;

    let styles_xml = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<styleSheet xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main">
  <fonts count="1">
    <font><sz val="11"/><name val="Calibri"/></font>
  </fonts>
  <fills count="2">
    <fill><patternFill patternType="none"/></fill>
    <fill><patternFill patternType="gray125"/></fill>
  </fills>
  <borders count="1">
    <border><left/><right/><top/><bottom/><diagonal/></border>
  </borders>
  <cellStyleXfs count="1">
    <xf numFmtId="0" fontId="0" fillId="0" borderId="0"/>
  </cellStyleXfs>
  <cellXfs count="1">
    <xf numFmtId="0" fontId="0" fillId="0" borderId="0" xfId="0"/>
  </cellXfs>
</styleSheet>"#;

    pack_zip_entries(&[
        ("[Content_Types].xml", content_types),
        ("_rels/.rels", root_rels),
        ("xl/workbook.xml", workbook_xml),
        ("xl/_rels/workbook.xml.rels", workbook_rels),
        ("xl/styles.xml", styles_xml),
        ("xl/worksheets/sheet1.xml", sheet1_xml),
    ])
}

fn pack_zip_entries(entries: &[(&str, &str)]) -> Result<Vec<u8>, Box<dyn std::error::Error>> {
    let mut cursor = Cursor::new(Vec::new());
    {
        let mut zip = ZipWriter::new(&mut cursor);
        let opts = SimpleFileOptions::default().compression_method(CompressionMethod::Deflated);
        for (name, content) in entries {
            zip.start_file(*name, opts)?;
            zip.write_all(content.as_bytes())?;
        }
        zip.finish()?;
    }
    Ok(cursor.into_inner())
}

/// Build a valid 32x32 RGB PNG logo in memory (uncompressed zlib stored block + valid CRC32/Adler32).
pub fn sample_logo_png() -> Vec<u8> {
    const W: u32 = 32;
    const H: u32 = 32;

    let mut raw = Vec::with_capacity((H * (1 + W * 3)) as usize);
    for y in 0..H {
        raw.push(0); // filter type 0 (None)
        for x in 0..W {
            let border = x < 2 || x >= W - 2 || y < 2 || y >= H - 2;
            let inner = x >= 9 && x < 23 && y >= 9 && y < 23;
            let (r, g, b) = if border {
                (20, 72, 160)
            } else if inner {
                (255, 196, 40)
            } else {
                (45, 125, 225)
            };
            raw.extend_from_slice(&[r, g, b]);
        }
    }

    let len = raw.len() as u16;
    let nlen = !len;
    let mut zlib = Vec::with_capacity(2 + 5 + raw.len() + 4);
    zlib.extend_from_slice(&[0x78, 0x01]);
    zlib.push(0x01);
    zlib.extend_from_slice(&len.to_le_bytes());
    zlib.extend_from_slice(&nlen.to_le_bytes());
    zlib.extend_from_slice(&raw);
    zlib.extend_from_slice(&adler32(&raw).to_be_bytes());

    let mut ihdr = Vec::with_capacity(13);
    ihdr.extend_from_slice(&W.to_be_bytes());
    ihdr.extend_from_slice(&H.to_be_bytes());
    ihdr.extend_from_slice(&[8, 2, 0, 0, 0]);

    let mut png = Vec::new();
    png.extend_from_slice(&[137, 80, 78, 71, 13, 10, 26, 10]);
    push_png_chunk(&mut png, b"IHDR", &ihdr);
    push_png_chunk(&mut png, b"IDAT", &zlib);
    push_png_chunk(&mut png, b"IEND", &[]);
    png
}

fn push_png_chunk(out: &mut Vec<u8>, kind: &[u8; 4], data: &[u8]) {
    out.extend_from_slice(&(data.len() as u32).to_be_bytes());
    out.extend_from_slice(kind);
    out.extend_from_slice(data);
    let mut crc_input = Vec::with_capacity(4 + data.len());
    crc_input.extend_from_slice(kind);
    crc_input.extend_from_slice(data);
    out.extend_from_slice(&crc32(&crc_input).to_be_bytes());
}

fn crc32(data: &[u8]) -> u32 {
    let mut crc = 0xFFFF_FFFFu32;
    for &b in data {
        crc ^= u32::from(b);
        for _ in 0..8 {
            let mask = (crc & 1).wrapping_neg();
            crc = (crc >> 1) ^ (0xEDB8_8320 & mask);
        }
    }
    !crc
}

fn adler32(data: &[u8]) -> u32 {
    const MOD: u32 = 65521;
    let mut s1 = 1u32;
    let mut s2 = 0u32;
    for &b in data {
        s1 = (s1 + u32::from(b)) % MOD;
        s2 = (s2 + s1) % MOD;
    }
    (s2 << 16) | s1
}
