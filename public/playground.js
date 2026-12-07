(function () {
  const VE = window.DteVisualEditors;

  const MODE_META = {
    txt: {
      label: "Template TXT",
      ext: "txt",
      summary: "TextEngine memproses teks polos dengan substitusi skalar dan loop blok $Mulai_Ulang.",
      chips: ["${no_dokumen}", "${perusahaan}", "${pelanggan}", "$Mulai_Ulang{items}\n- ${no}: ${nama}\n$Akhir_Ulang"]
    },
    csv: {
      label: "Template CSV",
      ext: "csv",
      summary: "TextEngine merender CSV sesuai RFC 4180 dengan pengutipan koma otomatis pada nilai skalar dan baris.",
      chips: ["${no_dokumen}", "${pelanggan}", "$Ulang_Grup{items.no}", "$Ulang_Grup{items.nama}", "$Ulang_Grup{items.subtotal}"]
    },
    xml: {
      label: "Template XML",
      ext: "xml",
      summary: "TextEngine mendukung loop bersarang rekursif (sub_groups) dan escaping entitas XML (&amp;, &lt;) otomatis.",
      chips: ["${no_dokumen}", "${perusahaan}", "<!-- $Ulang_Grup{cabang} -->", "<!-- $Ulang_Grup{produk} -->", "<!-- $Akhir_Ulang -->"]
    },
    docx: {
      label: "Template DOCX (word/document.xml)",
      ext: "docx",
      summary: "DocxEngine mengekspansi baris tabel Word, menyematkan gambar PNG/JPEG in-memory, dan merender PDF Pure-Rust.",
      chips: ["${no_dokumen}", "${perusahaan}", "${pelanggan}", "${Gambar[logo, 18x18]}", "$Ulang_Grup{items.no}", "$Ulang_Grup{items.nama}", "$Ulang_Grup{items.subtotal}"]
    },
    docx_merge: {
      label: "Editor XML Bagian Dokumen",
      ext: "docx",
      summary: "DocxMerger menggabungkan Cover dan satu atau lebih Lampiran .docx secara in-memory sebelum konversi PDF.",
      chips: ["${no_dokumen}", "${perusahaan}", "${Gambar[logo, 18x18]}", "$Ulang_Grup{items.no}", "$Ulang_Grup{items.nama}", "${catatan}"]
    },
    xlsx: {
      label: "Template XLSX (xl/worksheets/sheet1.xml)",
      ext: "xlsx",
      summary: "XlsxEngine mengekspansi baris Excel dan menggeser formula (C4*D4, SUM(E4:E4)) secara dinamis.",
      chips: ["${no_dokumen}", "$Ulang_Grup{items.no}", "$Ulang_Grup{items.nama}", "$Ulang_Grup{items.qty}", "$Ulang_Grup{items.harga}", "=C4*D4", "=SUM(E4:E4)"]
    }
  };

  function makeAppendixXml(index, docTitle) {
    return `<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<w:document xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main" xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships">
  <w:body>
    <w:p>
      <w:pPr><w:pStyle w:val="Heading1"/></w:pPr>
      <w:r><w:t>${docTitle} \${no_dokumen}</w:t></w:r>
    </w:p>
    <w:p><w:r><w:t>Perusahaan: \${perusahaan}</w:t></w:r></w:p>
    <w:p><w:r><w:t>Pelanggan: \${pelanggan} | Tanggal: \${tanggal}</w:t></w:r></w:p>
    <w:p><w:r><w:t>Lampiran ${index} siap dikustomisasi atau diganti dengan file .docx Anda sendiri.</w:t></w:r></w:p>
    <w:p><w:r><w:t>Catatan: \${catatan}</w:t></w:r></w:p>
    <w:sectPr>
      <w:pgSz w:w="11906" w:h="16838"/>
      <w:pgMar w:top="1440" w:right="1440" w:bottom="1440" w:left="1440" w:header="708" w:footer="708" w:gutter="0"/>
    </w:sectPr>
  </w:body>
</w:document>`;
  }

  const state = {
    mode: "docx",
    sourceMode: "visual",
    viewKind: "pdf",
    presets: null,
    drafts: {},
    payloadDraft: "",
    uploadedMain: null,
    mergeCover: { xml: "", uploadedFile: null },
    mergeAppendices: [],
    nextAppendixId: 2,
    activeMergeTarget: "cover",
    replacePartTarget: null,
    customLogo: null,
    lastTextOutput: "",
    lastPdfBlob: null,
    pdfObjectUrl: null,
    tplPdfObjectUrl: null,
    debounceTimer: null,
    visualRenderTimer: null,
    renderSeq: 0,
    tplPreviewSeq: 0,
    wordModel: null,
    wordController: null,
    excelModel: null,
    excelController: null,
    isFullscreen: false
  };

  const htmlEl = document.documentElement;
  const btnSyntax = document.getElementById("btn-syntax");
  const btnCloseSyntax = document.getElementById("btn-close-syntax");
  const syntaxDrawer = document.getElementById("syntax-drawer");
  const btnTheme = document.getElementById("btn-theme");
  const tabButtons = Array.from(document.querySelectorAll('.tab-btn[data-mode]'));
  const modeSummary = document.getElementById("mode-summary");

  const btnSrcVisual = document.getElementById("btn-src-visual");
  const btnSrcPreview = document.getElementById("btn-src-preview");
  const btnSrcEditor = document.getElementById("btn-src-editor");
  const btnSrcUpload = document.getElementById("btn-src-upload");

  const officeTemplateBar = document.getElementById("office-template-bar");
  const btnDownloadTpl = document.getElementById("btn-download-tpl");
  const btnAddAppendix = document.getElementById("btn-add-appendix");
  const lblAddAppendixFile = document.getElementById("lbl-add-appendix-file");
  const inputAddAppendixFile = document.getElementById("input-add-appendix-file");
  const btnDownloadCover = document.getElementById("btn-download-cover");
  const linkDownloadZip = document.getElementById("link-download-zip");

  const mergeDocsStrip = document.getElementById("merge-docs-strip");
  const mergePartsList = document.getElementById("merge-parts-list");
  const inputReplacePartFile = document.getElementById("input-replace-part-file");

  const panelSrcVisual = document.getElementById("panel-src-visual");
  const visualDocxWrap = document.getElementById("visual-docx-wrap");
  const visualDocxTargetLabel = document.getElementById("visual-docx-target-label");
  const wordMergePartSelect = document.getElementById("word-merge-part-select");
  const btnWordSyncRender = document.getElementById("btn-word-sync-render");
  const btnWordFullscreen = document.getElementById("btn-word-fullscreen");
  const visualUploadNotice = document.getElementById("visual-upload-notice");
  const btnImportUploadVisual = document.getElementById("btn-import-upload-visual");
  const wordRibbonTabs = Array.from(document.querySelectorAll("[data-word-ribbon]"));
  const wordRibbonPanels = {
    home: document.getElementById("word-ribbon-home"),
    insert: document.getElementById("word-ribbon-insert"),
    layout: document.getElementById("word-ribbon-layout")
  };
  const btnWordUndo = document.getElementById("btn-word-undo");
  const btnWordRedo = document.getElementById("btn-word-redo");
  const selWordStyle = document.getElementById("sel-word-style");
  const selWordSize = document.getElementById("sel-word-size");
  const btnWordBold = document.getElementById("btn-word-bold");
  const btnWordItalic = document.getElementById("btn-word-italic");
  const btnWordUnderline = document.getElementById("btn-word-underline");
  const selWordColor = document.getElementById("sel-word-color");
  const wordAlignBtns = Array.from(document.querySelectorAll("[data-word-align]"));
  const btnWordUp = document.getElementById("btn-word-up");
  const btnWordDown = document.getElementById("btn-word-down");
  const btnWordDup = document.getElementById("btn-word-dup");
  const btnWordDel = document.getElementById("btn-word-del");
  const btnWordAddHeading = document.getElementById("btn-word-add-heading");
  const btnWordAddPara = document.getElementById("btn-word-add-para");
  const btnWordAddTable = document.getElementById("btn-word-add-table");
  const btnWordAddLogo = document.getElementById("btn-word-add-logo");
  const btnWordTblAddRow = document.getElementById("btn-word-tbl-add-row");
  const btnWordTblDelRow = document.getElementById("btn-word-tbl-del-row");
  const btnWordTblAddCol = document.getElementById("btn-word-tbl-add-col");
  const btnWordTblDelCol = document.getElementById("btn-word-tbl-del-col");
  const btnWordTblShade = document.getElementById("btn-word-tbl-shade");
  const wordOrientBtns = Array.from(document.querySelectorAll("[data-word-orient]"));
  const wordMarginBtns = Array.from(document.querySelectorAll("[data-word-margin]"));
  const visualWordChips = document.getElementById("visual-word-chips");
  const wordRuler = document.getElementById("word-ruler");
  const visualWordCanvas = document.getElementById("visual-word-canvas");
  const wordStatusInfo = document.getElementById("word-status-info");
  const btnWordZoomOut = document.getElementById("btn-word-zoom-out");
  const wordZoomLabel = document.getElementById("word-zoom-label");
  const btnWordZoomIn = document.getElementById("btn-word-zoom-in");

  const visualXlsxWrap = document.getElementById("visual-xlsx-wrap");
  const btnExcelSyncRender = document.getElementById("btn-excel-sync-render");
  const btnExcelFullscreen = document.getElementById("btn-excel-fullscreen");
  const visualXlsxUploadNotice = document.getElementById("visual-xlsx-upload-notice");
  const btnImportXlsxVisual = document.getElementById("btn-import-xlsx-visual");
  const excelRibbonTabs = Array.from(document.querySelectorAll("[data-excel-ribbon]"));
  const excelRibbonPanels = {
    home: document.getElementById("excel-ribbon-home"),
    formula: document.getElementById("excel-ribbon-formula"),
    sheet: document.getElementById("excel-ribbon-sheet")
  };
  const btnExcelUndo = document.getElementById("btn-excel-undo");
  const btnExcelRedo = document.getElementById("btn-excel-redo");
  const btnExcelBold = document.getElementById("btn-excel-bold");
  const btnExcelItalic = document.getElementById("btn-excel-italic");
  const excelAlignBtns = Array.from(document.querySelectorAll("[data-excel-align]"));
  const btnExcelClearCell = document.getElementById("btn-excel-clear-cell");
  const btnExcelAddRow = document.getElementById("btn-excel-add-row");
  const btnExcelDelRow = document.getElementById("btn-excel-del-row");
  const btnExcelAddCol = document.getElementById("btn-excel-add-col");
  const btnExcelDelCol = document.getElementById("btn-excel-del-col");
  const btnExcelFnSum = document.getElementById("btn-excel-fn-sum");
  const btnExcelFnMul = document.getElementById("btn-excel-fn-mul");
  const btnExcelFnAvg = document.getElementById("btn-excel-fn-avg");
  const btnExcelFnCount = document.getElementById("btn-excel-fn-count");
  const btnExcelInsRowAbove = document.getElementById("btn-excel-ins-row-above");
  const btnExcelInsRowBelow = document.getElementById("btn-excel-ins-row-below");
  const btnExcelInsColLeft = document.getElementById("btn-excel-ins-col-left");
  const btnExcelInsColRight = document.getElementById("btn-excel-ins-col-right");
  const excelColWidthBtns = Array.from(document.querySelectorAll("[data-excel-colw]"));
  const excelActiveCell = document.getElementById("excel-active-cell");
  const excelFormulaInput = document.getElementById("excel-formula-input");
  const visualExcelChips = document.getElementById("visual-excel-chips");
  const visualExcelGrid = document.getElementById("visual-excel-grid");
  const excelStatusInfo = document.getElementById("excel-status-info");
  const excelGridMeta = document.getElementById("excel-grid-meta");

  const panelSrcPreview = document.getElementById("panel-src-preview");
  const tplPreviewLabel = document.getElementById("tpl-preview-label");
  const btnRefreshTplPreview = document.getElementById("btn-refresh-tpl-preview");
  const tplPreviewLoading = document.getElementById("tpl-preview-loading");
  const tplPreviewEmpty = document.getElementById("tpl-preview-empty");
  const tplPreviewError = document.getElementById("tpl-preview-error");
  const tplPreviewErrorMsg = document.getElementById("tpl-preview-error-msg");
  const templatePdfFrame = document.getElementById("template-pdf-frame");

  const panelSrcEditor = document.getElementById("panel-src-editor");
  const tokenChips = document.getElementById("token-chips");
  const templateLabel = document.getElementById("template-label");
  const templateEditor = document.getElementById("template-editor");
  const btnReset = document.getElementById("btn-reset");
  const btnClearEditors = document.getElementById("btn-clear-editors");

  const panelSrcUpload = document.getElementById("panel-src-upload");
  const dropzoneMain = document.getElementById("dropzone-main");
  const uploadDropzoneTitle = document.getElementById("upload-dropzone-title");
  const uploadAcceptHint = document.getElementById("upload-accept-hint");
  const inputTemplateFile = document.getElementById("input-template-file");
  const uploadedMainInfo = document.getElementById("uploaded-main-info");
  const uploadedMainName = document.getElementById("uploaded-main-name");
  const uploadedMainMeta = document.getElementById("uploaded-main-meta");
  const btnClearUploadMain = document.getElementById("btn-clear-upload-main");

  const btnAddItem = document.getElementById("btn-add-item");
  const btnDownloadJson = document.getElementById("btn-download-json");
  const inputJsonFile = document.getElementById("input-json-file");
  const btnFormatJson = document.getElementById("btn-format-json");
  const payloadEditor = document.getElementById("payload-editor");
  const logoAssetBar = document.getElementById("logo-asset-bar");
  const chkIncludeLogo = document.getElementById("chk-include-logo");
  const inputLogoFile = document.getElementById("input-logo-file");
  const uploadedLogoPill = document.getElementById("uploaded-logo-pill");
  const uploadedLogoName = document.getElementById("uploaded-logo-name");
  const btnClearLogo = document.getElementById("btn-clear-logo");

  const metricMs = document.getElementById("metric-ms");
  const metricBytes = document.getElementById("metric-bytes");
  const btnRender = document.getElementById("btn-render");
  const wrapAutoRender = document.getElementById("wrap-auto-render");
  const chkAutoRender = document.getElementById("chk-auto-render");
  const wrapViewSwitch = document.getElementById("wrap-view-switch");
  const btnViewPdf = document.getElementById("btn-view-pdf");
  const btnViewXml = document.getElementById("btn-view-xml");
  const btnDownloadResult = document.getElementById("btn-download-result");
  const btnDownloadPdf = document.getElementById("btn-download-pdf");
  const btnCopyOutput = document.getElementById("btn-copy-output");

  const stateLoading = document.getElementById("state-loading");
  const stateEmpty = document.getElementById("state-empty");
  const btnLoadPresetEmpty = document.getElementById("btn-load-preset-empty");
  const stateError = document.getElementById("state-error");
  const errorMessage = document.getElementById("error-message");
  const textOutput = document.getElementById("text-output");
  const pdfFrame = document.getElementById("pdf-frame");

  function applyTheme(theme) {
    const next = theme === "dark" ? "dark" : "light";
    htmlEl.setAttribute("data-theme", next);
    btnTheme.setAttribute("aria-pressed", next === "dark" ? "true" : "false");
    btnTheme.textContent = next === "dark" ? "Mode Terang" : "Mode Gelap";
    try {
      localStorage.setItem("dte-theme", next);
    } catch (_) {}
  }

  function initTheme() {
    let saved = "light";
    try {
      const s = localStorage.getItem("dte-theme");
      if (s === "dark" || s === "light") saved = s;
    } catch (_) {}
    applyTheme(saved);
  }

  function toggleSyntaxDrawer(open) {
    const willOpen = typeof open === "boolean" ? open : syntaxDrawer.hidden;
    syntaxDrawer.hidden = !willOpen;
    btnSyntax.setAttribute("aria-expanded", willOpen ? "true" : "false");
    if (!willOpen && open === false) {
      btnSyntax.focus();
    }
  }

  function currentMeta() {
    return MODE_META[state.mode] || MODE_META.txt;
  }

  function isOfficeMode() {
    return state.mode === "docx" || state.mode === "docx_merge" || state.mode === "xlsx";
  }

  function isOfficeRender() {
    if (state.mode !== "docx_merge" && state.sourceMode === "upload" && state.uploadedMain) {
      const ext = state.uploadedMain.ext;
      return ext === "docx" || ext === "xlsx";
    }
    return isOfficeMode();
  }

  function activeExt() {
    if (state.mode !== "docx_merge" && state.sourceMode === "upload" && state.uploadedMain?.ext) {
      return state.uploadedMain.ext;
    }
    return currentMeta().ext;
  }

  function revokePdfUrl() {
    if (state.pdfObjectUrl) {
      URL.revokeObjectURL(state.pdfObjectUrl);
      state.pdfObjectUrl = null;
    }
    state.lastPdfBlob = null;
  }

  function revokeTplPdfUrl() {
    if (state.tplPdfObjectUrl) {
      URL.revokeObjectURL(state.tplPdfObjectUrl);
      state.tplPdfObjectUrl = null;
    }
  }

  function resetMetrics() {
    metricMs.textContent = "-";
    metricBytes.textContent = "-";
  }

  function showState(kind, msg) {
    stateLoading.hidden = kind !== "loading";
    stateEmpty.hidden = kind !== "empty";
    stateError.hidden = kind !== "error";
    textOutput.hidden = kind !== "text";
    pdfFrame.hidden = kind !== "pdf";

    if (kind === "error") {
      errorMessage.textContent = msg || "Terjadi kesalahan saat merender.";
      resetMetrics();
    } else if (kind === "empty") {
      resetMetrics();
    }
    btnCopyOutput.disabled = kind !== "text";
  }

  function showTplPreviewState(kind, msg) {
    tplPreviewLoading.hidden = kind !== "loading";
    tplPreviewEmpty.hidden = kind !== "empty";
    tplPreviewError.hidden = kind !== "error";
    templatePdfFrame.hidden = kind !== "pdf";
    if (kind === "error") {
      tplPreviewErrorMsg.textContent = msg || "Gagal membuat pratinjau template.";
    }
  }

  function renderChipStrip(container, chips, onSelect) {
    container.innerHTML = "";
    for (const token of chips || []) {
      const btn = document.createElement("button");
      btn.type = "button";
      btn.className = "chip-btn";
      btn.textContent = token.replace(/\n/g, " ");
      btn.title = "Sisipkan " + token;
      btn.addEventListener("click", () => onSelect(token));
      container.appendChild(btn);
    }
  }

  function renderTokenChips() {
    const chips = currentMeta().chips || [];
    renderChipStrip(tokenChips, chips, (token) => {
      insertAtCursor(templateEditor, token);
      saveCurrentDraft();
      scheduleAutoRender();
    });
    renderChipStrip(visualWordChips, MODE_META.docx.chips, (token) => {
      if (state.wordController) state.wordController.insertToken(token);
    });
    renderChipStrip(visualExcelChips, MODE_META.xlsx.chips, (token) => {
      if (state.excelController) state.excelController.insertToken(token);
    });
  }

  function insertAtCursor(textarea, text) {
    const start = textarea.selectionStart ?? textarea.value.length;
    const end = textarea.selectionEnd ?? textarea.value.length;
    const before = textarea.value.slice(0, start);
    const after = textarea.value.slice(end);
    textarea.value = before + text + after;
    const nextPos = start + text.length;
    textarea.focus();
    textarea.setSelectionRange(nextPos, nextPos);
  }

  function activeMergeAppendix() {
    if (state.activeMergeTarget === "cover") {
      return state.mergeAppendices[0] || null;
    }
    return state.mergeAppendices.find((a) => a.id === state.activeMergeTarget) || state.mergeAppendices[0] || null;
  }

  function loadEditorForActiveMergePart() {
    if (state.mode !== "docx_merge") return;
    if (state.activeMergeTarget === "cover") {
      templateLabel.textContent = "Edit XML: Cover DOCX (word/document.xml)";
      templateEditor.value = state.mergeCover.xml;
    } else {
      const app = activeMergeAppendix();
      if (app) {
        templateLabel.textContent = "Edit XML: " + app.title + " (word/document.xml)";
        templateEditor.value = app.xml;
      }
    }
  }

  function scheduleVisualRender() {
    clearTimeout(state.visualRenderTimer);
    state.visualRenderTimer = setTimeout(() => {
      runRender();
    }, 650);
  }

  function syncVisualXmlBack(nextXml) {
    if (state.mode === "docx_merge") {
      if (state.activeMergeTarget === "cover") {
        state.mergeCover.xml = nextXml;
        state.mergeCover.uploadedFile = null;
      } else {
        const app = activeMergeAppendix();
        if (app) {
          app.xml = nextXml;
          app.uploadedFile = null;
        }
      }
      templateEditor.value = nextXml;
    } else {
      state.drafts[state.mode] = nextXml;
      state.uploadedMain = null;
      templateEditor.value = nextXml;
    }
    scheduleVisualRender();
  }

  function setVisualFullscreen(open) {
    state.isFullscreen = !!open;
    panelSrcVisual.classList.toggle("is-fullscreen", state.isFullscreen);
    document.body.classList.toggle("office-fullscreen-open", state.isFullscreen);
    for (const btn of [btnWordFullscreen, btnExcelFullscreen]) {
      if (!btn) continue;
      btn.setAttribute("aria-pressed", state.isFullscreen ? "true" : "false");
      btn.textContent = state.isFullscreen ? "Keluar Layar Penuh" : "Layar Penuh";
    }
  }

  function switchWordRibbon(tabName) {
    for (const tab of wordRibbonTabs) {
      const active = tab.dataset.wordRibbon === tabName;
      tab.setAttribute("aria-selected", active ? "true" : "false");
    }
    for (const [k, panel] of Object.entries(wordRibbonPanels)) {
      if (panel) panel.hidden = k !== tabName;
    }
  }

  function switchExcelRibbon(tabName) {
    for (const tab of excelRibbonTabs) {
      const active = tab.dataset.excelRibbon === tabName;
      tab.setAttribute("aria-selected", active ? "true" : "false");
    }
    for (const [k, panel] of Object.entries(excelRibbonPanels)) {
      if (panel) panel.hidden = k !== tabName;
    }
  }

  function syncWordRibbonState(info) {
    if (!info) return;
    const blk = info.activeBlock;
    const isPara = blk && blk.type === "paragraph";
    btnWordUndo.disabled = !info.canUndo;
    btnWordRedo.disabled = !info.canRedo;
    selWordStyle.disabled = !isPara;
    selWordSize.disabled = !isPara;
    selWordColor.disabled = !isPara;
    btnWordUnderline.disabled = !isPara;

    if (isPara) {
      selWordStyle.value = blk.style || "Normal";
      selWordSize.value = blk.sizePt ? String(blk.sizePt) : "";
      selWordColor.value = blk.color || "";
      btnWordBold.setAttribute("aria-pressed", blk.bold ? "true" : "false");
      btnWordItalic.setAttribute("aria-pressed", blk.italic ? "true" : "false");
      btnWordUnderline.setAttribute("aria-pressed", blk.underline ? "true" : "false");
      for (const b of wordAlignBtns) {
        b.setAttribute("aria-pressed", (blk.align || "left") === b.dataset.wordAlign ? "true" : "false");
      }
    } else if (info.isTable && info.rowIdx !== null) {
      const cell = blk.rows[info.rowIdx]?.[info.colIdx];
      btnWordBold.setAttribute("aria-pressed", cell && cell.bold ? "true" : "false");
      btnWordItalic.setAttribute("aria-pressed", cell && cell.italic ? "true" : "false");
      btnWordUnderline.setAttribute("aria-pressed", "false");
      for (const b of wordAlignBtns) b.setAttribute("aria-pressed", "false");
    }

    btnWordUp.disabled = info.blockIndex <= 0;
    btnWordDown.disabled = info.blockIndex >= info.blockCount - 1;
    btnWordDel.disabled = info.blockCount <= 1;

    btnWordTblAddRow.disabled = !info.isTable;
    btnWordTblDelRow.disabled = !info.isTable || (blk?.rows?.length || 1) <= 1;
    btnWordTblAddCol.disabled = !info.isTable;
    btnWordTblDelCol.disabled = !info.isTable || (blk?.rows?.[0]?.length || 1) <= 1;
    btnWordTblShade.disabled = !info.isTable;
    if (info.isTable && info.rowIdx !== null) {
      const shaded = !!blk.rows[info.rowIdx]?.some((c) => c.shade);
      btnWordTblShade.setAttribute("aria-pressed", shaded ? "true" : "false");
    } else {
      btnWordTblShade.setAttribute("aria-pressed", "false");
    }

    for (const b of wordOrientBtns) {
      b.setAttribute("aria-pressed", info.page.orientation === b.dataset.wordOrient ? "true" : "false");
    }
    for (const b of wordMarginBtns) {
      b.setAttribute("aria-pressed", info.page.margin === b.dataset.wordMargin ? "true" : "false");
    }

    wordZoomLabel.textContent = info.zoom + "%";
    const kindLabel = info.isTable
      ? "Tabel (Baris " + ((info.rowIdx ?? 0) + 1) + ", Kol " + ((info.colIdx ?? 0) + 1) + ")"
      : "Blok " + (info.blockIndex + 1) + "/" + info.blockCount;
    const orientTxt = info.page.orientation === "landscape" ? "A4 Lanskap" : "A4 Potret";
    wordStatusInfo.textContent = kindLabel + " | " + info.wordCount + " kata | " + orientTxt;
  }

  function syncExcelRibbonState(info) {
    if (!info) return;
    btnExcelUndo.disabled = !info.canUndo;
    btnExcelRedo.disabled = !info.canRedo;
    btnExcelBold.setAttribute("aria-pressed", info.style?.bold ? "true" : "false");
    btnExcelItalic.setAttribute("aria-pressed", info.style?.italic ? "true" : "false");
    const align = info.style?.align || "left";
    for (const b of excelAlignBtns) {
      b.setAttribute("aria-pressed", align === b.dataset.excelAlign ? "true" : "false");
    }
    excelStatusInfo.textContent = "Sel " + info.coord + " | Siap";
    excelGridMeta.textContent = info.numRows + " baris x " + info.numCols + " kolom";
  }

  function loadVisualEditor() {
    if (!isOfficeMode() || !VE) return;

    if (state.mode === "xlsx") {
      visualDocxWrap.hidden = true;
      visualXlsxWrap.hidden = false;
      const hasUpload = !!(state.uploadedMain && state.uploadedMain.ext === "xlsx");
      visualXlsxUploadNotice.hidden = !hasUpload;

      const xml = state.drafts.xlsx ?? templateEditor.value ?? "";
      try {
        state.excelModel = VE.parseXlsxXml(xml);
        state.excelController = VE.renderExcelEditor(
          visualExcelGrid,
          excelFormulaInput,
          excelActiveCell,
          state.excelModel,
          { onStateChange: syncExcelRibbonState },
          { onChange: syncVisualXmlBack }
        );
      } catch (err) {
        showState("error", err?.message || String(err));
      }
      return;
    }

    visualDocxWrap.hidden = false;
    visualXlsxWrap.hidden = true;

    let xml = "";
    let hasUpload = false;

    if (state.mode === "docx_merge") {
      if (state.activeMergeTarget === "cover") {
        visualDocxTargetLabel.textContent = "Editor Visual Word: Cover Dokumen";
        hasUpload = !!state.mergeCover.uploadedFile;
        xml = state.mergeCover.xml || (state.presets?.templates.docx_cover ?? "");
      } else {
        const app = activeMergeAppendix();
        visualDocxTargetLabel.textContent = "Editor Visual Word: " + (app ? app.title : "Lampiran");
        hasUpload = !!(app && app.uploadedFile);
        xml = (app && app.xml) ? app.xml : (state.presets?.templates.docx_merge ?? "");
      }
    } else {
      visualDocxTargetLabel.textContent = "Editor Visual Word: template_invoice.docx";
      hasUpload = !!(state.uploadedMain && state.uploadedMain.ext === "docx");
      xml = state.drafts.docx ?? templateEditor.value ?? "";
    }

    visualUploadNotice.hidden = !hasUpload;
    try {
      state.wordModel = VE.parseDocxXml(xml);
      state.wordController = VE.renderWordEditor(
        visualWordCanvas,
        state.wordModel,
        { rulerEl: wordRuler, onStateChange: syncWordRibbonState },
        { onChange: syncVisualXmlBack }
      );
    } catch (err) {
      showState("error", err?.message || String(err));
    }
  }

  function renderMergePartsStrip() {
    mergePartsList.innerHTML = "";
    wordMergePartSelect.innerHTML = "";
    if (state.mode !== "docx_merge") {
      wordMergePartSelect.hidden = true;
      return;
    }

    wordMergePartSelect.hidden = false;
    const optCover = document.createElement("option");
    optCover.value = "cover";
    optCover.textContent = "Cover Dokumen";
    wordMergePartSelect.appendChild(optCover);
    for (const app of state.mergeAppendices) {
      const opt = document.createElement("option");
      opt.value = app.id;
      opt.textContent = app.title;
      wordMergePartSelect.appendChild(opt);
    }
    wordMergePartSelect.value = state.activeMergeTarget;

    const parts = [
      {
        key: "cover",
        title: "Cover Dokumen",
        sub: state.mergeCover.uploadedFile
          ? "File unggahan: " + state.mergeCover.uploadedFile.filename
          : "Template XML bawaan (template_cover.docx)",
        canDownload: true,
        canReplace: true,
        canDelete: false
      },
      ...state.mergeAppendices.map((app) => ({
        key: app.id,
        title: app.title,
        sub: app.uploadedFile
          ? "File unggahan: " + app.uploadedFile.filename
          : "Template XML bawaan (.docx)",
        canDownload: true,
        canReplace: true,
        canDelete: state.mergeAppendices.length > 1
      }))
    ];

    for (const part of parts) {

      const row = document.createElement("div");
      row.className = "merge-part-row" + (state.activeMergeTarget === part.key ? " is-active" : "");

      const selectBtn = document.createElement("button");
      selectBtn.type = "button";
      selectBtn.className = "merge-part-select";
      const nameSpan = document.createElement("span");
      nameSpan.className = "merge-part-name";
      nameSpan.textContent = part.title;
      const subSpan = document.createElement("span");
      subSpan.className = "merge-part-sub";
      subSpan.textContent = part.sub;
      selectBtn.appendChild(nameSpan);
      selectBtn.appendChild(subSpan);
      selectBtn.addEventListener("click", () => {
        saveCurrentDraft();
        state.activeMergeTarget = part.key;
        loadEditorForActiveMergePart();
        renderMergePartsStrip();
        if (state.sourceMode === "visual") {
          loadVisualEditor();
        } else if (state.sourceMode === "preview") {
          renderTemplatePreview();
        }
      });
      row.appendChild(selectBtn);

      const actions = document.createElement("div");
      actions.className = "merge-part-actions";

      if (part.canReplace) {
        const replaceBtn = document.createElement("button");
        replaceBtn.type = "button";
        replaceBtn.className = "btn btn-compact";
        replaceBtn.textContent = "Ganti .docx";
        replaceBtn.addEventListener("click", () => {
          state.replacePartTarget = part.key;
          inputReplacePartFile.click();
        });
        actions.appendChild(replaceBtn);
      }

      if (part.canDownload) {
        const dlBtn = document.createElement("button");
        dlBtn.type = "button";
        dlBtn.className = "btn btn-compact";
        dlBtn.textContent = "Unduh .docx";
        dlBtn.addEventListener("click", () => downloadMergePart(part.key));
        actions.appendChild(dlBtn);
      }

      if (part.canDelete) {
        const rmBtn = document.createElement("button");
        rmBtn.type = "button";
        rmBtn.className = "btn btn-compact";
        rmBtn.textContent = "Hapus";
        rmBtn.addEventListener("click", () => {
          const idx = state.mergeAppendices.findIndex((a) => a.id === part.key);
          if (idx >= 0) {
            state.mergeAppendices.splice(idx, 1);
            if (state.activeMergeTarget === part.key) {
              state.activeMergeTarget = state.mergeAppendices[0]?.id || "cover";
            }
            renderMergePartsStrip();
            loadEditorForActiveMergePart();
            if (state.sourceMode === "visual") loadVisualEditor();
            if (state.sourceMode === "preview") renderTemplatePreview();
            runRender();
          }
        });
        actions.appendChild(rmBtn);
      }

      if (actions.childNodes.length > 0) {
        row.appendChild(actions);
      }
      mergePartsList.appendChild(row);
    }
  }

  function syncModeControls() {
    const meta = currentMeta();
    const officeMode = isOfficeMode();
    const officeOut = isOfficeRender();
    const isMerge = state.mode === "docx_merge";
    const showLogo =
      state.mode === "docx" ||
      isMerge ||
      (state.sourceMode === "upload" && state.uploadedMain?.ext === "docx");
    const ext = activeExt();

    if (!officeMode && (state.sourceMode === "preview" || state.sourceMode === "visual")) {
      state.sourceMode = "editor";
    }

    modeSummary.textContent = meta.summary;
    if (!isMerge) {
      templateLabel.textContent = meta.label;
    }

    btnSrcVisual.hidden = !officeMode;
    btnSrcPreview.hidden = !officeMode;
    btnSrcEditor.textContent = officeMode ? "Edit XML" : "Editor Teks";
    btnSrcVisual.setAttribute("aria-pressed", state.sourceMode === "visual" ? "true" : "false");
    btnSrcPreview.setAttribute("aria-pressed", state.sourceMode === "preview" ? "true" : "false");
    btnSrcEditor.setAttribute("aria-pressed", state.sourceMode === "editor" ? "true" : "false");
    btnSrcUpload.setAttribute("aria-pressed", state.sourceMode === "upload" ? "true" : "false");

    officeTemplateBar.hidden = !officeMode;
    btnDownloadTpl.hidden = !officeMode || isMerge;
    btnDownloadTpl.textContent = "Unduh Template (." + meta.ext + ")";
    btnAddAppendix.hidden = !isMerge;
    lblAddAppendixFile.hidden = !isMerge;
    btnDownloadCover.hidden = !isMerge;
    linkDownloadZip.hidden = !officeMode;

    mergeDocsStrip.hidden = !isMerge;

    if (!(officeMode && state.sourceMode === "visual") && state.isFullscreen) {
      setVisualFullscreen(false);
    }

    panelSrcVisual.hidden = !(officeMode && state.sourceMode === "visual");
    panelSrcPreview.hidden = !(officeMode && state.sourceMode === "preview");
    panelSrcEditor.hidden = state.sourceMode !== "editor";
    panelSrcUpload.hidden = state.sourceMode !== "upload";

    if (isMerge) {
      uploadDropzoneTitle.textContent = "Unggah atau ganti file Cover (.docx)";
      uploadAcceptHint.textContent = "Untuk menambah lampiran .docx, gunakan tombol '+ Upload Lampiran (.docx)' di atas.";
    } else {
      uploadDropzoneTitle.textContent = "Tarik dan letakkan file template Anda di sini";
      uploadAcceptHint.textContent = "Mendukung .docx, .xlsx, .txt, .csv, .xml, .json, dan .html (maks. 16 MB).";
    }

    wrapAutoRender.hidden = officeOut || state.sourceMode === "upload";
    wrapViewSwitch.hidden = !officeOut;
    logoAssetBar.hidden = !showLogo;

    btnDownloadResult.textContent = "Unduh Hasil (." + ext + ")";
    btnDownloadPdf.hidden = !officeOut;
    btnViewXml.textContent = ext === "xlsx" ? "Inspeksi sheet1.xml" : "Inspeksi XML";

    btnViewPdf.setAttribute("aria-pressed", state.viewKind === "pdf" ? "true" : "false");
    btnViewXml.setAttribute("aria-pressed", state.viewKind === "inspect_xml" ? "true" : "false");

    for (const tab of tabButtons) {
      const active = tab.dataset.mode === state.mode;
      tab.setAttribute("aria-selected", active ? "true" : "false");
    }

    renderMergePartsStrip();
    renderTokenChips();
  }

  function saveCurrentDraft() {
    state.payloadDraft = payloadEditor.value;
    if (state.mode === "docx_merge") {
      if (state.sourceMode === "editor") {
        if (state.activeMergeTarget === "cover") {
          state.mergeCover.xml = templateEditor.value;
        } else {
          const app = activeMergeAppendix();
          if (app && !app.uploadedFile) {
            app.xml = templateEditor.value;
          }
        }
      }
    } else if (state.sourceMode === "editor") {
      state.drafts[state.mode] = templateEditor.value;
    }
  }

  function loadModeIntoEditors(mode) {
    state.mode = mode;
    if (mode === "docx" || mode === "docx_merge" || mode === "xlsx") {
      state.sourceMode = "visual";
    } else {
      state.sourceMode = "editor";
    }

    if (state.presets) {
      if (mode === "docx_merge") {
        if (
          state.activeMergeTarget !== "cover" &&
          !state.mergeAppendices.some((a) => a.id === state.activeMergeTarget)
        ) {
          state.activeMergeTarget = "cover";
        }
        loadEditorForActiveMergePart();
      } else {
        templateEditor.value = state.drafts[mode] ?? state.presets.templates[mode] ?? "";
      }
      if (!payloadEditor.value && state.payloadDraft) {
        payloadEditor.value = state.payloadDraft;
      }
    }
    syncModeControls();
    if (isOfficeMode()) {
      if (state.sourceMode === "preview") {
        renderTemplatePreview();
      } else if (state.sourceMode === "visual") {
        loadVisualEditor();
      }
    }
  }

  function effectiveOutputKind() {
    if (!isOfficeRender()) return "text";
    return state.viewKind === "inspect_xml" ? "inspect_xml" : "pdf";
  }

  function triggerDownload(blob, filename) {
    const url = URL.createObjectURL(blob);
    const a = document.createElement("a");
    a.href = url;
    a.download = filename;
    document.body.appendChild(a);
    a.click();
    a.remove();
    setTimeout(() => URL.revokeObjectURL(url), 1000);
  }

  function parseFilenameFromHeader(headerVal, fallback) {
    if (!headerVal) return fallback;
    const match = /filename="([^"]+)"/i.exec(headerVal);
    return match && match[1] ? match[1] : fallback;
  }

  function base64ToBlob(base64, mime) {
    const bin = atob(base64);
    const bytes = new Uint8Array(bin.length);
    for (let i = 0; i < bin.length; i++) {
      bytes[i] = bin.charCodeAt(i);
    }
    return new Blob([bytes], { type: mime });
  }

  async function downloadTemplate(part) {
    saveCurrentDraft();
    const tplText =
      state.mode === "docx_merge"
        ? (part === "cover" ? state.mergeCover.xml : (state.mergeAppendices[0]?.xml || ""))
        : (state.drafts[state.mode] ?? templateEditor.value);

    try {
      const res = await fetch("/api/template-download", {
        method: "POST",
        headers: { "Content-Type": "application/json" },
        body: JSON.stringify({
          mode: state.mode,
          template: tplText,
          part: part || "main"
        })
      });
      if (!res.ok) {
        let msg = "Gagal mengunduh template (" + res.status + ")";
        try {
          const j = await res.json();
          if (j && j.error) msg = j.error;
        } catch (_) {}
        showState("error", msg);
        return;
      }
      const blob = await res.blob();
      const disp = res.headers.get("Content-Disposition");
      const fallback = "template_" + state.mode + "." + currentMeta().ext;
      triggerDownload(blob, parseFilenameFromHeader(disp, fallback));
    } catch (err) {
      showState("error", "Gagal mengunduh template: " + (err?.message || String(err)));
    }
  }

  async function downloadMergePart(key) {
    const docxMime = "application/vnd.openxmlformats-officedocument.wordprocessingml.document";
    if (key === "cover") {
      if (state.mergeCover.uploadedFile) {
        triggerDownload(
          base64ToBlob(state.mergeCover.uploadedFile.base64, docxMime),
          state.mergeCover.uploadedFile.filename
        );
        return;
      }
      await downloadTemplate("cover");
      return;
    }

    const app = state.mergeAppendices.find((a) => a.id === key);
    if (!app) return;
    if (app.uploadedFile) {
      triggerDownload(
        base64ToBlob(app.uploadedFile.base64, docxMime),
        app.uploadedFile.filename
      );
      return;
    }
    try {
      const res = await fetch("/api/template-download", {
        method: "POST",
        headers: { "Content-Type": "application/json" },
        body: JSON.stringify({
          mode: "docx_merge",
          template: app.xml,
          part: "invoice"
        })
      });
      if (!res.ok) return;
      const blob = await res.blob();
      const slug = app.title.toLowerCase().replace(/[^a-z0-9]+/g, "_");
      triggerDownload(blob, "template_" + slug + ".docx");
    } catch (_) {}
  }

  async function importUploadedToVisual(format) {
    const isMerge = state.mode === "docx_merge";
    let b64 = null;
    if (isMerge) {
      if (state.activeMergeTarget === "cover" && state.mergeCover.uploadedFile) {
        b64 = state.mergeCover.uploadedFile.base64;
      } else {
        const app = activeMergeAppendix();
        if (app && app.uploadedFile) b64 = app.uploadedFile.base64;
      }
    } else if (state.uploadedMain && state.uploadedMain.ext === format) {
      b64 = state.uploadedMain.base64;
    }
    if (!b64) return;

    try {
      const res = await fetch("/api/extract-xml", {
        method: "POST",
        headers: { "Content-Type": "application/json" },
        body: JSON.stringify({ format, file_base64: b64 })
      });
      if (!res.ok) {
        let msg = "HTTP " + res.status;
        try {
          const j = await res.json();
          if (j && j.error) msg = j.error;
        } catch (_) {}
        showState("error", msg);
        return;
      }
      const xml = await res.text();
      if (isMerge) {
        if (state.activeMergeTarget === "cover") {
          state.mergeCover.xml = xml;
          state.mergeCover.uploadedFile = null;
        } else {
          const app = activeMergeAppendix();
          if (app) {
            app.xml = xml;
            app.uploadedFile = null;
          }
        }
        loadEditorForActiveMergePart();
      } else {
        state.drafts[format] = xml;
        state.uploadedMain = null;
        templateEditor.value = xml;
      }
      renderUploadInfo();
      syncModeControls();
      loadVisualEditor();
      runRender();
    } catch (err) {
      showState("error", err?.message || String(err));
    }
  }

  async function renderTemplatePreview() {
    if (!isOfficeMode()) return;

    const seq = ++state.tplPreviewSeq;
    let payloadBody = null;

    if (state.mode === "docx_merge") {
      if (state.activeMergeTarget === "cover") {
        tplPreviewLabel.textContent = "Pratinjau Template Asli: Cover DOCX";
        if (!state.mergeCover.uploadedFile && !state.mergeCover.xml.trim()) {
          showTplPreviewState("empty");
          return;
        }
        payloadBody = {
          format: "docx",
          template_xml: state.mergeCover.uploadedFile ? null : state.mergeCover.xml,
          file_base64: state.mergeCover.uploadedFile ? state.mergeCover.uploadedFile.base64 : null
        };
      } else {
        const app = activeMergeAppendix();
        if (!app) {
          showTplPreviewState("empty");
          return;
        }
        tplPreviewLabel.textContent = "Pratinjau Template Asli: " + app.title;
        payloadBody = {
          format: "docx",
          template_xml: app.uploadedFile ? null : app.xml,
          file_base64: app.uploadedFile ? app.uploadedFile.base64 : null
        };
      }
    } else if (state.uploadedMain && state.uploadedMain.ext === state.mode) {
      tplPreviewLabel.textContent = "Pratinjau File Unggahan: " + state.uploadedMain.filename;
      payloadBody = {
        format: state.mode,
        file_base64: state.uploadedMain.base64
      };
    } else {
      const tplXml = state.drafts[state.mode] ?? templateEditor.value;
      if (!tplXml.trim()) {
        showTplPreviewState("empty");
        return;
      }
      tplPreviewLabel.textContent =
        "Pratinjau Template Asli: template_invoice." + currentMeta().ext + " (sebelum diisi data)";
      payloadBody = {
        format: state.mode,
        template_xml: tplXml
      };
    }

    showTplPreviewState("loading");
    try {
      const res = await fetch("/api/preview-template", {
        method: "POST",
        headers: { "Content-Type": "application/json" },
        body: JSON.stringify(payloadBody)
      });
      if (seq !== state.tplPreviewSeq) return;
      if (!res.ok) {
        let errText = "HTTP " + res.status;
        try {
          const j = await res.json();
          if (j && j.error) errText = j.error;
        } catch (_) {}
        showTplPreviewState("error", errText);
        return;
      }
      const blob = await res.blob();
      if (seq !== state.tplPreviewSeq) return;
      revokeTplPdfUrl();
      state.tplPdfObjectUrl = URL.createObjectURL(blob);
      templatePdfFrame.src = state.tplPdfObjectUrl;
      showTplPreviewState("pdf");
    } catch (err) {
      if (seq !== state.tplPreviewSeq) return;
      showTplPreviewState("error", err?.message || String(err));
    }
  }

  async function runRender(overrideOutputKind) {
    const payloadVal = payloadEditor.value;
    if (!payloadVal.trim()) {
      showState("empty");
      return;
    }

    const useUploadSingle =
      state.mode !== "docx_merge" &&
      state.uploadedMain &&
      state.uploadedMain.ext === activeExt() &&
      (state.sourceMode === "upload" || state.sourceMode === "preview" || state.sourceMode === "visual");

    if (!useUploadSingle && state.mode !== "docx_merge") {
      const tplText = state.drafts[state.mode] ?? templateEditor.value;
      if (!tplText.trim()) {
        showState("empty");
        return;
      }
    }

    if (state.mode === "docx_merge" && state.mergeAppendices.length === 0) {
      showState("empty");
      return;
    }

    const seq = ++state.renderSeq;
    const kind =
      overrideOutputKind === "download_pdf"
        ? "pdf"
        : (overrideOutputKind || effectiveOutputKind());
    const isDownloadAction = overrideOutputKind === "binary" || overrideOutputKind === "download_pdf";

    if (!isDownloadAction) {
      showState("loading");
    }

    const endpoint = useUploadSingle ? "/api/render-upload" : "/api/render";
    let bodyObj;
    if (useUploadSingle) {
      bodyObj = {
        mode: null,
        filename: state.uploadedMain.filename,
        file_base64: state.uploadedMain.base64,
        attachments: [],
        payload: payloadVal,
        output_kind: kind,
        include_logo: chkIncludeLogo.checked,
        custom_logo_base64: state.customLogo ? state.customLogo.base64 : null,
        custom_logo_ext: state.customLogo ? state.customLogo.ext : null
      };
    } else if (state.mode === "docx_merge") {
      bodyObj = {
        mode: "docx_merge",
        template: state.mergeAppendices[0]?.xml || "",
        cover_template: state.mergeCover.uploadedFile ? null : state.mergeCover.xml,
        cover_base64: state.mergeCover.uploadedFile ? state.mergeCover.uploadedFile.base64 : null,
        attachments: state.mergeAppendices.map((a) => ({
          label: a.title,
          xml: a.uploadedFile ? null : a.xml,
          filename: a.uploadedFile ? a.uploadedFile.filename : null,
          file_base64: a.uploadedFile ? a.uploadedFile.base64 : null
        })),
        payload: payloadVal,
        output_kind: kind,
        include_logo: chkIncludeLogo.checked,
        custom_logo_base64: state.customLogo ? state.customLogo.base64 : null,
        custom_logo_ext: state.customLogo ? state.customLogo.ext : null
      };
    } else {
      bodyObj = {
        mode: state.mode,
        template: state.drafts[state.mode] ?? templateEditor.value,
        payload: payloadVal,
        output_kind: kind,
        include_logo: chkIncludeLogo.checked,
        custom_logo_base64: state.customLogo ? state.customLogo.base64 : null,
        custom_logo_ext: state.customLogo ? state.customLogo.ext : null
      };
    }

    try {
      const res = await fetch(endpoint, {
        method: "POST",
        headers: { "Content-Type": "application/json" },
        body: JSON.stringify(bodyObj)
      });

      if (seq !== state.renderSeq && !isDownloadAction) return;

      if (!res.ok) {
        let errText = "HTTP " + res.status;
        try {
          const errJson = await res.json();
          if (errJson && errJson.error) errText = errJson.error;
        } catch (_) {}
        showState("error", errText);
        return;
      }

      const ms = res.headers.get("X-Render-Ms");
      const bytes = res.headers.get("X-Output-Bytes");
      const disp = res.headers.get("Content-Disposition");

      if (overrideOutputKind === "binary") {
        const blob = await res.blob();
        const fallback = "rendered_" + state.mode + "." + activeExt();
        triggerDownload(blob, parseFilenameFromHeader(disp, fallback));
        return;
      }

      if (overrideOutputKind === "download_pdf") {
        const blob = await res.blob();
        const fallback = "rendered_" + state.mode + ".pdf";
        triggerDownload(blob, parseFilenameFromHeader(disp, fallback));
        return;
      }

      if (ms !== null) metricMs.textContent = ms + " ms";
      if (bytes !== null) metricBytes.textContent = Number(bytes).toLocaleString("id-ID") + " byte";

      if (kind === "pdf") {
        const blob = await res.blob();
        revokePdfUrl();
        state.lastPdfBlob = blob;
        state.pdfObjectUrl = URL.createObjectURL(blob);
        pdfFrame.src = state.pdfObjectUrl;
        showState("pdf");
      } else {
        const txt = await res.text();
        state.lastTextOutput = txt;
        textOutput.textContent = txt;
        showState("text");
      }
    } catch (err) {
      if (seq !== state.renderSeq && !isDownloadAction) return;
      showState("error", "Koneksi ke server lokal gagal: " + (err?.message || String(err)));
    }
  }

  function readFileAsBase64(file) {
    return new Promise((resolve, reject) => {
      const reader = new FileReader();
      reader.onload = () => {
        const result = String(reader.result || "");
        const idx = result.indexOf(";base64,");
        resolve(idx >= 0 ? result.slice(idx + 8) : result);
      };
      reader.onerror = () => reject(reader.error || new Error("Gagal membaca file."));
      reader.readAsDataURL(file);
    });
  }

  function extOf(filename) {
    const dot = filename.lastIndexOf(".");
    return dot >= 0 ? filename.slice(dot + 1).toLowerCase() : "";
  }

  function renderUploadInfo() {
    if (state.mode === "docx_merge") {
      if (state.mergeCover.uploadedFile) {
        uploadedMainInfo.hidden = false;
        uploadedMainName.textContent = "Cover: " + state.mergeCover.uploadedFile.filename;
        uploadedMainMeta.textContent =
          Number(state.mergeCover.uploadedFile.size).toLocaleString("id-ID") + " byte (.docx)";
      } else {
        uploadedMainInfo.hidden = true;
      }
      return;
    }

    if (state.uploadedMain) {
      uploadedMainInfo.hidden = false;
      uploadedMainName.textContent = state.uploadedMain.filename;
      uploadedMainMeta.textContent =
        Number(state.uploadedMain.size).toLocaleString("id-ID") + " byte (." + state.uploadedMain.ext + ")";
    } else {
      uploadedMainInfo.hidden = true;
    }
  }

  async function handleMainTemplateUpload(file) {
    if (!file) return;
    const ext = extOf(file.name);
    const allowed = ["txt", "csv", "xml", "json", "html", "htm", "docx", "xlsx"];
    if (!allowed.includes(ext)) {
      showState("error", "Format file '." + ext + "' tidak didukung. Gunakan .docx, .xlsx, .txt, .csv, .xml, .json, atau .html.");
      return;
    }

    try {
      const base64 = await readFileAsBase64(file);
      if (state.mode === "docx_merge") {
        if (ext !== "docx") {
          showState("error", "Cover pada DOCX Merge harus berformat .docx.");
          return;
        }
        state.mergeCover.uploadedFile = { filename: file.name, base64, size: file.size };
        state.sourceMode = "visual";
        state.activeMergeTarget = "cover";
        renderUploadInfo();
        syncModeControls();
        loadVisualEditor();
        await runRender();
        return;
      }

      state.uploadedMain = { filename: file.name, base64, size: file.size, ext };
      if (ext === "xlsx") {
        state.mode = "xlsx";
        state.sourceMode = "visual";
      } else if (ext === "docx") {
        state.mode = "docx";
        state.sourceMode = "visual";
      } else if (ext === "csv") {
        state.mode = "csv";
        state.sourceMode = "upload";
      } else if (ext === "xml") {
        state.mode = "xml";
        state.sourceMode = "upload";
      } else {
        state.mode = "txt";
        state.sourceMode = "upload";
      }

      renderUploadInfo();
      syncModeControls();
      if (isOfficeMode() && state.sourceMode === "visual") {
        loadVisualEditor();
      }
      await runRender();
    } catch (err) {
      showState("error", err?.message || String(err));
    }
  }

  async function handleAddAppendixFiles(files) {
    for (const file of Array.from(files || [])) {
      const ext = extOf(file.name);
      if (ext !== "docx") {
        showState("error", "Lampiran '" + file.name + "' harus berformat .docx.");
        continue;
      }
      try {
        const base64 = await readFileAsBase64(file);
        const id = "app-" + state.nextAppendixId++;
        const title = "Lampiran " + (state.mergeAppendices.length + 1);
        state.mergeAppendices.push({
          id,
          title,
          xml: "",
          uploadedFile: { filename: file.name, base64, size: file.size }
        });
        state.activeMergeTarget = id;
      } catch (err) {
        showState("error", err?.message || String(err));
      }
    }
    syncModeControls();
    if (state.sourceMode === "visual") {
      loadVisualEditor();
    } else if (state.sourceMode === "preview") {
      await renderTemplatePreview();
    }
    await runRender();
  }

  async function handleReplacePartFile(file) {
    if (!file || !state.replacePartTarget) return;
    if (extOf(file.name) !== "docx") {
      showState("error", "File pengganti harus berformat .docx.");
      return;
    }
    try {
      const base64 = await readFileAsBase64(file);
      const uploadedFile = { filename: file.name, base64, size: file.size };
      if (state.replacePartTarget === "cover") {
        state.mergeCover.uploadedFile = uploadedFile;
      } else {
        const app = state.mergeAppendices.find((a) => a.id === state.replacePartTarget);
        if (app) app.uploadedFile = uploadedFile;
      }
      state.activeMergeTarget = state.replacePartTarget;
      renderUploadInfo();
      syncModeControls();
      if (state.sourceMode === "visual") {
        loadVisualEditor();
      } else if (state.sourceMode === "preview") {
        await renderTemplatePreview();
      }
      await runRender();
    } catch (err) {
      showState("error", err?.message || String(err));
    }
  }

  function setupDropzone(el, onFiles) {
    ["dragenter", "dragover"].forEach((evt) => {
      el.addEventListener(evt, (e) => {
        e.preventDefault();
        el.classList.add("is-dragover");
      });
    });
    ["dragleave", "drop"].forEach((evt) => {
      el.addEventListener(evt, (e) => {
        e.preventDefault();
        el.classList.remove("is-dragover");
      });
    });
    el.addEventListener("drop", (e) => {
      if (e.dataTransfer && e.dataTransfer.files && e.dataTransfer.files.length > 0) {
        onFiles(e.dataTransfer.files);
      }
    });
  }

  function scheduleAutoRender() {
    if (state.sourceMode === "upload" || isOfficeRender() || !chkAutoRender.checked) return;
    clearTimeout(state.debounceTimer);
    state.debounceTimer = setTimeout(() => {
      runRender();
    }, 280);
  }

  async function initPresets() {
    showState("loading");
    try {
      const res = await fetch("/api/presets");
      if (!res.ok) throw new Error("Gagal memuat preset (" + res.status + ")");
      state.presets = await res.json();
      state.payloadDraft = state.presets.payload;
      for (const key of Object.keys(state.presets.templates)) {
        state.drafts[key] = state.presets.templates[key];
      }
      state.mergeCover = {
        xml: state.presets.templates.docx_cover,
        uploadedFile: null
      };
      state.mergeAppendices = [
        {
          id: "app-1",
          title: "Lampiran 1",
          xml: state.presets.templates.docx_merge,
          uploadedFile: null
        }
      ];
      state.nextAppendixId = 2;
      payloadEditor.value = state.payloadDraft;
      loadModeIntoEditors("docx");
      await runRender();
    } catch (err) {
      showState("error", err?.message || String(err));
    }
  }

  // Header & Keyboard
  btnTheme.addEventListener("click", () => {
    const cur = htmlEl.getAttribute("data-theme");
    applyTheme(cur === "dark" ? "light" : "dark");
  });

  btnSyntax.addEventListener("click", () => toggleSyntaxDrawer());
  btnCloseSyntax.addEventListener("click", () => toggleSyntaxDrawer(false));

  document.addEventListener("keydown", (e) => {
    if (e.key === "Escape") {
      if (!syntaxDrawer.hidden) {
        toggleSyntaxDrawer(false);
      } else if (state.isFullscreen) {
        setVisualFullscreen(false);
      }
    }
    if ((e.ctrlKey || e.metaKey) && e.key === "Enter") {
      e.preventDefault();
      saveCurrentDraft();
      runRender();
    }
  });

  // Mode Tabs
  for (const tab of tabButtons) {
    tab.addEventListener("click", () => {
      const nextMode = tab.dataset.mode;
      if (!nextMode || nextMode === state.mode) return;
      saveCurrentDraft();
      loadModeIntoEditors(nextMode);
      renderUploadInfo();
      runRender();
    });
  }

  // Left Source Switcher (Editor Visual / Pratinjau PDF / Edit XML / Upload File)
  btnSrcVisual.addEventListener("click", () => {
    if (!isOfficeMode() || state.sourceMode === "visual") return;
    saveCurrentDraft();
    state.sourceMode = "visual";
    syncModeControls();
    loadVisualEditor();
  });

  btnSrcPreview.addEventListener("click", () => {
    if (!isOfficeMode() || state.sourceMode === "preview") return;
    saveCurrentDraft();
    state.sourceMode = "preview";
    syncModeControls();
    renderTemplatePreview();
  });

  btnSrcEditor.addEventListener("click", () => {
    if (state.sourceMode === "editor") return;
    saveCurrentDraft();
    state.sourceMode = "editor";
    loadEditorForActiveMergePart();
    syncModeControls();
    if (state.mode !== "docx_merge") {
      templateEditor.value = state.drafts[state.mode] ?? "";
    }
  });

  btnSrcUpload.addEventListener("click", () => {
    if (state.sourceMode === "upload") return;
    saveCurrentDraft();
    state.sourceMode = "upload";
    renderUploadInfo();
    syncModeControls();
  });

  btnRefreshTplPreview.addEventListener("click", () => {
    saveCurrentDraft();
    renderTemplatePreview();
  });

  // Office Visual Ribbon, Fullscreen & Toolbar Actions
  for (const tab of wordRibbonTabs) {
    tab.addEventListener("click", () => switchWordRibbon(tab.dataset.wordRibbon));
  }
  for (const tab of excelRibbonTabs) {
    tab.addEventListener("click", () => switchExcelRibbon(tab.dataset.excelRibbon));
  }

  btnWordFullscreen.addEventListener("click", () => setVisualFullscreen(!state.isFullscreen));
  btnExcelFullscreen.addEventListener("click", () => setVisualFullscreen(!state.isFullscreen));

  wordMergePartSelect.addEventListener("change", () => {
    if (state.mode !== "docx_merge") return;
    saveCurrentDraft();
    state.activeMergeTarget = wordMergePartSelect.value;
    loadEditorForActiveMergePart();
    renderMergePartsStrip();
    loadVisualEditor();
  });

  btnWordUndo.addEventListener("click", () => state.wordController?.undo());
  btnWordRedo.addEventListener("click", () => state.wordController?.redo());
  selWordStyle.addEventListener("change", () => state.wordController?.setStyle(selWordStyle.value));
  selWordSize.addEventListener("change", () => state.wordController?.setSize(selWordSize.value));
  btnWordBold.addEventListener("click", () => state.wordController?.toggleBold());
  btnWordItalic.addEventListener("click", () => state.wordController?.toggleItalic());
  btnWordUnderline.addEventListener("click", () => state.wordController?.toggleUnderline());
  selWordColor.addEventListener("change", () => state.wordController?.setColor(selWordColor.value));
  for (const btn of wordAlignBtns) {
    btn.addEventListener("click", () => state.wordController?.setAlign(btn.dataset.wordAlign));
  }
  btnWordUp.addEventListener("click", () => state.wordController?.moveBlock(-1));
  btnWordDown.addEventListener("click", () => state.wordController?.moveBlock(1));
  btnWordDup.addEventListener("click", () => state.wordController?.duplicateBlock());
  btnWordDel.addEventListener("click", () => state.wordController?.deleteBlock());

  btnWordAddHeading.addEventListener("click", () => state.wordController?.addHeading());
  btnWordAddPara.addEventListener("click", () => state.wordController?.addParagraph());
  btnWordAddTable.addEventListener("click", () => state.wordController?.addTable());
  btnWordAddLogo.addEventListener("click", () => state.wordController?.addLogo());

  btnWordTblAddRow.addEventListener("click", () => state.wordController?.tableAddRow());
  btnWordTblDelRow.addEventListener("click", () => state.wordController?.tableDelRow());
  btnWordTblAddCol.addEventListener("click", () => state.wordController?.tableAddCol());
  btnWordTblDelCol.addEventListener("click", () => state.wordController?.tableDelCol());
  btnWordTblShade.addEventListener("click", () => state.wordController?.tableToggleShade());

  for (const btn of wordOrientBtns) {
    btn.addEventListener("click", () => state.wordController?.setOrientation(btn.dataset.wordOrient));
  }
  for (const btn of wordMarginBtns) {
    btn.addEventListener("click", () => state.wordController?.setMargin(btn.dataset.wordMargin));
  }
  btnWordZoomOut.addEventListener("click", () => state.wordController?.setZoom(-25));
  btnWordZoomIn.addEventListener("click", () => state.wordController?.setZoom(25));

  btnWordSyncRender.addEventListener("click", () => {
    clearTimeout(state.visualRenderTimer);
    runRender();
  });

  btnExcelSyncRender.addEventListener("click", () => {
    clearTimeout(state.visualRenderTimer);
    runRender();
  });

  btnExcelUndo.addEventListener("click", () => state.excelController?.undo());
  btnExcelRedo.addEventListener("click", () => state.excelController?.redo());
  btnExcelBold.addEventListener("click", () => state.excelController?.toggleCellBold());
  btnExcelItalic.addEventListener("click", () => state.excelController?.toggleCellItalic());
  for (const btn of excelAlignBtns) {
    btn.addEventListener("click", () => state.excelController?.setCellAlign(btn.dataset.excelAlign));
  }
  btnExcelClearCell.addEventListener("click", () => state.excelController?.clearActiveCell());

  btnExcelAddRow.addEventListener("click", () => state.excelController?.addRow());
  btnExcelDelRow.addEventListener("click", () => state.excelController?.deleteActiveRow());
  btnExcelAddCol.addEventListener("click", () => state.excelController?.addCol());
  btnExcelDelCol.addEventListener("click", () => state.excelController?.deleteActiveCol());

  btnExcelFnSum.addEventListener("click", () => state.excelController?.insertAutoSum());
  btnExcelFnMul.addEventListener("click", () => state.excelController?.insertFormula("=C4*D4"));
  btnExcelFnAvg.addEventListener("click", () => state.excelController?.insertFormula("=AVERAGE(E4:E4)"));
  btnExcelFnCount.addEventListener("click", () => state.excelController?.insertFormula("=COUNT(A4:A4)"));

  btnExcelInsRowAbove.addEventListener("click", () => state.excelController?.insertRow(0));
  btnExcelInsRowBelow.addEventListener("click", () => state.excelController?.insertRow(1));
  btnExcelInsColLeft.addEventListener("click", () => state.excelController?.insertCol(0));
  btnExcelInsColRight.addEventListener("click", () => state.excelController?.insertCol(1));
  for (const btn of excelColWidthBtns) {
    btn.addEventListener("click", () => state.excelController?.setActiveColWidth(btn.dataset.excelColw));
  }

  btnImportUploadVisual.addEventListener("click", () => importUploadedToVisual("docx"));
  btnImportXlsxVisual.addEventListener("click", () => importUploadedToVisual("xlsx"));

  // Office bar actions
  btnDownloadTpl.addEventListener("click", () => downloadTemplate("main"));
  btnDownloadCover.addEventListener("click", () => downloadMergePart("cover"));

  btnAddAppendix.addEventListener("click", () => {
    saveCurrentDraft();
    const num = state.mergeAppendices.length + 1;
    const id = "app-" + state.nextAppendixId++;
    const docTitle = "Lampiran Tambahan " + num + " : Ringkasan";
    state.mergeAppendices.push({
      id,
      title: "Lampiran " + num,
      xml: makeAppendixXml(num, docTitle),
      uploadedFile: null
    });
    state.activeMergeTarget = id;
    loadEditorForActiveMergePart();
    syncModeControls();
    if (state.sourceMode === "visual") {
      loadVisualEditor();
    } else if (state.sourceMode === "preview") {
      renderTemplatePreview();
    }
    runRender();
  });

  inputAddAppendixFile.addEventListener("change", (e) => {
    handleAddAppendixFiles(e.target.files);
    e.target.value = "";
  });

  inputReplacePartFile.addEventListener("change", (e) => {
    const file = e.target.files && e.target.files[0];
    e.target.value = "";
    handleReplacePartFile(file);
  });

  // Upload handlers
  setupDropzone(dropzoneMain, (files) => handleMainTemplateUpload(files[0]));

  inputTemplateFile.addEventListener("change", (e) => {
    const file = e.target.files && e.target.files[0];
    e.target.value = "";
    handleMainTemplateUpload(file);
  });

  btnClearUploadMain.addEventListener("click", () => {
    if (state.mode === "docx_merge") {
      state.mergeCover.uploadedFile = null;
      renderUploadInfo();
      syncModeControls();
      if (state.sourceMode === "visual") loadVisualEditor();
      if (state.sourceMode === "preview") renderTemplatePreview();
      runRender();
      return;
    }
    state.uploadedMain = null;
    renderUploadInfo();
    syncModeControls();
    if (isOfficeMode() && state.sourceMode === "visual") {
      loadVisualEditor();
      runRender();
    } else if (isOfficeMode() && state.sourceMode === "preview") {
      renderTemplatePreview();
      runRender();
    } else {
      showState("empty");
    }
  });

  // JSON upload, download, add item, format
  btnDownloadJson.addEventListener("click", () => {
    if (!payloadEditor.value.trim()) {
      showState("empty");
      return;
    }
    triggerDownload(
      new Blob([payloadEditor.value], { type: "application/json;charset=utf-8" }),
      "payload.json"
    );
  });

  inputJsonFile.addEventListener("change", async (e) => {
    const file = e.target.files && e.target.files[0];
    e.target.value = "";
    if (!file) return;
    try {
      const text = await file.text();
      JSON.parse(text);
      payloadEditor.value = text;
      saveCurrentDraft();
      runRender();
    } catch (err) {
      showState("error", "File JSON tidak valid: " + (err?.message || String(err)));
    }
  });

  btnAddItem.addEventListener("click", () => {
    try {
      const obj = JSON.parse(payloadEditor.value);
      if (!obj.groups || typeof obj.groups !== "object") obj.groups = {};
      if (!Array.isArray(obj.groups.items)) obj.groups.items = [];
      const nextNo = obj.groups.items.length + 1;
      obj.groups.items.push({
        no: String(nextNo),
        nama: "Layanan Tambahan #" + nextNo,
        qty: "1",
        harga: "500000",
        subtotal: "500000"
      });
      payloadEditor.value = JSON.stringify(obj, null, 2);
      saveCurrentDraft();
      runRender();
    } catch (err) {
      showState("error", "Tidak dapat menambah item karena JSON belum valid: " + err.message);
    }
  });

  btnFormatJson.addEventListener("click", () => {
    try {
      const parsed = JSON.parse(payloadEditor.value);
      payloadEditor.value = JSON.stringify(parsed, null, 2);
      saveCurrentDraft();
      scheduleAutoRender();
    } catch (err) {
      showState("error", "Payload JSON tidak dapat diformat: " + err.message);
    }
  });

  // Logo upload
  inputLogoFile.addEventListener("change", async (e) => {
    const file = e.target.files && e.target.files[0];
    e.target.value = "";
    if (!file) return;
    const ext = extOf(file.name);
    if (!["png", "jpg", "jpeg"].includes(ext)) {
      showState("error", "Logo harus berformat .png atau .jpg/.jpeg.");
      return;
    }
    try {
      const base64 = await readFileAsBase64(file);
      state.customLogo = { filename: file.name, base64, ext: ext === "jpg" ? "jpeg" : ext };
      uploadedLogoName.textContent = file.name;
      uploadedLogoPill.hidden = false;
      runRender();
    } catch (err) {
      showState("error", err?.message || String(err));
    }
  });

  btnClearLogo.addEventListener("click", () => {
    state.customLogo = null;
    uploadedLogoPill.hidden = true;
    uploadedLogoName.textContent = "";
    runRender();
  });

  chkIncludeLogo.addEventListener("change", () => {
    if (isOfficeRender()) runRender();
  });

  // Editor reset / clear / input
  btnReset.addEventListener("click", () => {
    if (!state.presets) return;
    if (state.mode === "docx_merge") {
      state.mergeCover = { xml: state.presets.templates.docx_cover, uploadedFile: null };
      state.mergeAppendices = [
        {
          id: "app-1",
          title: "Lampiran 1",
          xml: state.presets.templates.docx_merge,
          uploadedFile: null
        }
      ];
      state.nextAppendixId = 2;
      state.activeMergeTarget = "cover";
      loadEditorForActiveMergePart();
    } else {
      state.uploadedMain = null;
      state.drafts[state.mode] = state.presets.templates[state.mode];
      templateEditor.value = state.drafts[state.mode];
    }
    state.payloadDraft = state.presets.payload;
    payloadEditor.value = state.payloadDraft;
    renderUploadInfo();
    syncModeControls();
    if (isOfficeMode() && state.sourceMode === "visual") loadVisualEditor();
    if (isOfficeMode() && state.sourceMode === "preview") renderTemplatePreview();
    runRender();
  });

  btnLoadPresetEmpty.addEventListener("click", () => {
    if (state.sourceMode === "upload" && !state.uploadedMain) {
      state.sourceMode = isOfficeMode() ? "visual" : "editor";
    }
    btnReset.click();
  });

  btnClearEditors.addEventListener("click", () => {
    templateEditor.value = "";
    saveCurrentDraft();
    showState("empty");
  });

  templateEditor.addEventListener("input", () => {
    saveCurrentDraft();
    scheduleAutoRender();
  });

  payloadEditor.addEventListener("input", () => {
    saveCurrentDraft();
    scheduleAutoRender();
  });

  // Output toolbar
  btnRender.addEventListener("click", () => {
    saveCurrentDraft();
    if (isOfficeMode() && state.sourceMode === "preview") {
      renderTemplatePreview();
    }
    runRender();
  });

  btnViewPdf.addEventListener("click", () => {
    if (state.viewKind === "pdf") return;
    state.viewKind = "pdf";
    syncModeControls();
    runRender();
  });

  btnViewXml.addEventListener("click", () => {
    if (state.viewKind === "inspect_xml") return;
    state.viewKind = "inspect_xml";
    syncModeControls();
    runRender();
  });

  btnDownloadResult.addEventListener("click", () => {
    runRender("binary");
  });

  btnDownloadPdf.addEventListener("click", () => {
    if (state.lastPdfBlob) {
      triggerDownload(state.lastPdfBlob, "rendered_" + state.mode + ".pdf");
    } else {
      runRender("download_pdf");
    }
  });

  btnCopyOutput.addEventListener("click", async () => {
    if (!state.lastTextOutput) return;
    try {
      await navigator.clipboard.writeText(state.lastTextOutput);
      const prev = btnCopyOutput.textContent;
      btnCopyOutput.textContent = "Tersalin";
      setTimeout(() => {
        btnCopyOutput.textContent = prev;
      }, 1400);
    } catch (_) {
      const range = document.createRange();
      range.selectNodeContents(textOutput);
      const sel = window.getSelection();
      sel.removeAllRanges();
      sel.addRange(range);
    }
  });

  initTheme();
  initPresets();
})();
