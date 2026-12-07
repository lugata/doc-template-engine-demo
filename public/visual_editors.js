(function (root) {
  function escapeXml(str) {
    return String(str ?? "")
      .replace(/&/g, "&amp;")
      .replace(/</g, "&lt;")
      .replace(/>/g, "&gt;")
      .replace(/"/g, "&quot;")
      .replace(/'/g, "&apos;");
  }

  function colToLetters(colIdx) {
    let n = colIdx + 1;
    let out = "";
    while (n > 0) {
      const rem = (n - 1) % 26;
      out = String.fromCharCode(65 + rem) + out;
      n = Math.floor((n - 1) / 26);
    }
    return out;
  }

  function parseCellRef(ref) {
    const m = /^([A-Za-z]+)(\d+)$/.exec(String(ref || "").trim());
    if (!m) return null;
    const letters = m[1].toUpperCase();
    let col = 0;
    for (let i = 0; i < letters.length; i++) {
      col = col * 26 + (letters.charCodeAt(i) - 64);
    }
    return { row: parseInt(m[2], 10) - 1, col: col - 1 };
  }

  function parseXmlDoc(xmlStr) {
    if (typeof DOMParser === "undefined") {
      throw new Error("DOMParser tidak tersedia di lingkungan ini.");
    }
    const parser = new DOMParser();
    const doc = parser.parseFromString(xmlStr, "application/xml");
    const err = doc.querySelector("parsererror");
    if (err) {
      throw new Error("XML tidak valid: " + (err.textContent || "parse error"));
    }
    return doc;
  }

  function directChildrenByLocalName(el, localName) {
    const out = [];
    for (let i = 0; i < el.childNodes.length; i++) {
      const child = el.childNodes[i];
      if (child.nodeType === 1 && (child.localName === localName || child.nodeName.endsWith(":" + localName))) {
        out.push(child);
      }
    }
    return out;
  }

  function firstDescendantByLocalName(el, localName) {
    const all = el.getElementsByTagName("*");
    for (let i = 0; i < all.length; i++) {
      if (all[i].localName === localName || all[i].nodeName.endsWith(":" + localName)) {
        return all[i];
      }
    }
    return null;
  }

  function descendantsByLocalName(el, localName) {
    const out = [];
    const all = el.getElementsByTagName("*");
    for (let i = 0; i < all.length; i++) {
      if (all[i].localName === localName || all[i].nodeName.endsWith(":" + localName)) {
        out.push(all[i]);
      }
    }
    return out;
  }

  function extractWordText(container) {
    const ts = descendantsByLocalName(container, "t");
    let text = "";
    for (const t of ts) {
      text += t.textContent || "";
    }
    return text;
  }

  function getAttrVal(el, localAttr) {
    if (!el || !el.attributes) return "";
    for (let i = 0; i < el.attributes.length; i++) {
      const attr = el.attributes[i];
      if (attr.localName === localAttr || attr.name === "w:" + localAttr || attr.name === localAttr) {
        return attr.value || "";
      }
    }
    return "";
  }

  function defaultParagraphBlock(overrides) {
    return Object.assign(
      {
        type: "paragraph",
        text: "",
        style: "Normal",
        heading: false,
        sizePt: null,
        bold: false,
        italic: false,
        underline: false,
        color: "",
        align: "left",
        isLogo: false
      },
      overrides || {}
    );
  }

  function parseDocxXml(xmlStr) {
    const doc = parseXmlDoc(xmlStr);
    const body = firstDescendantByLocalName(doc.documentElement, "body");
    const page = { orientation: "portrait", margin: "normal" };

    if (!body) {
      return { page, blocks: [defaultParagraphBlock()] };
    }

    const sectPr = firstDescendantByLocalName(body, "sectPr");
    if (sectPr) {
      const pgSz = firstDescendantByLocalName(sectPr, "pgSz");
      if (pgSz) {
        const orient = getAttrVal(pgSz, "orient");
        const w = parseInt(getAttrVal(pgSz, "w"), 10);
        const h = parseInt(getAttrVal(pgSz, "h"), 10);
        if (orient === "landscape" || (Number.isFinite(w) && Number.isFinite(h) && w > h)) {
          page.orientation = "landscape";
        }
      }
      const pgMar = firstDescendantByLocalName(sectPr, "pgMar");
      if (pgMar) {
        const left = parseInt(getAttrVal(pgMar, "left"), 10);
        if (Number.isFinite(left)) {
          if (left <= 900) page.margin = "narrow";
          else if (left >= 1900) page.margin = "wide";
          else page.margin = "normal";
        }
      }
    }

    const blocks = [];
    for (let i = 0; i < body.childNodes.length; i++) {
      const node = body.childNodes[i];
      if (node.nodeType !== 1) continue;
      const lname = node.localName || node.nodeName.split(":").pop();

      if (lname === "p") {
        const pPr = firstDescendantByLocalName(node, "pPr");
        const pStyle = pPr ? firstDescendantByLocalName(pPr, "pStyle") : null;
        const jc = pPr ? firstDescendantByLocalName(pPr, "jc") : null;
        const styleRaw = getAttrVal(pStyle, "val");
        const jcVal = getAttrVal(jc, "val");
        const style = styleRaw === "Heading2" ? "Heading2" : /^Heading/i.test(styleRaw) ? "Heading1" : "Normal";

        const rPr = firstDescendantByLocalName(node, "rPr");
        const hasBold = !!(rPr && firstDescendantByLocalName(rPr, "b"));
        const hasItalic = !!(rPr && firstDescendantByLocalName(rPr, "i"));
        const hasUnderline = !!(rPr && firstDescendantByLocalName(rPr, "u"));
        const szNode = rPr ? firstDescendantByLocalName(rPr, "sz") : null;
        const szHalf = szNode ? parseInt(getAttrVal(szNode, "val"), 10) : NaN;
        const sizePt = Number.isFinite(szHalf) && szHalf > 0 ? Math.round(szHalf / 2) : null;
        const colorNode = rPr ? firstDescendantByLocalName(rPr, "color") : null;
        const colorRaw = getAttrVal(colorNode, "val").toUpperCase();
        const color = /^[0-9A-F]{6}$/.test(colorRaw) && colorRaw !== "000000" ? colorRaw : "";

        const text = extractWordText(node);
        const isLogo = /\$\{Gambar\[[^\]]+\]\}/.test(text);
        const align =
          jcVal === "center" || jcVal === "right" || jcVal === "both" ? jcVal : "left";

        blocks.push(
          defaultParagraphBlock({
            text,
            style,
            heading: style !== "Normal",
            sizePt,
            bold: hasBold,
            italic: hasItalic,
            underline: hasUnderline,
            color,
            align,
            isLogo
          })
        );
      } else if (lname === "tbl") {
        const trNodes = directChildrenByLocalName(node, "tr");
        const rows = [];
        for (const tr of trNodes) {
          const tcNodes = directChildrenByLocalName(tr, "tc");
          const rowCells = [];
          for (const tc of tcNodes) {
            const text = extractWordText(tc);
            const rPr = firstDescendantByLocalName(tc, "rPr");
            const bold = !!(rPr && firstDescendantByLocalName(rPr, "b"));
            const italic = !!(rPr && firstDescendantByLocalName(rPr, "i"));
            const tcPr = firstDescendantByLocalName(tc, "tcPr");
            const shd = tcPr ? firstDescendantByLocalName(tcPr, "shd") : null;
            const fill = getAttrVal(shd, "fill").toUpperCase();
            const shade = !!(fill && fill !== "AUTO" && fill !== "FFFFFF");
            rowCells.push({ text, bold, italic, shade });
          }
          if (rowCells.length > 0) rows.push(rowCells);
        }
        if (rows.length > 0) {
          blocks.push({ type: "table", rows });
        }
      }
    }

    if (blocks.length === 0) {
      blocks.push(defaultParagraphBlock());
    }
    return { page, blocks };
  }

  function normalizeDocModel(input) {
    if (Array.isArray(input)) {
      return { page: { orientation: "portrait", margin: "normal" }, blocks: input };
    }
    if (!input || !Array.isArray(input.blocks)) {
      return { page: { orientation: "portrait", margin: "normal" }, blocks: [defaultParagraphBlock()] };
    }
    return {
      page: {
        orientation: input.page?.orientation === "landscape" ? "landscape" : "portrait",
        margin:
          input.page?.margin === "narrow" || input.page?.margin === "wide"
            ? input.page.margin
            : "normal"
      },
      blocks: input.blocks.length > 0 ? input.blocks : [defaultParagraphBlock()]
    };
  }

  function serializeDocxModel(docInput) {
    const docModel = normalizeDocModel(docInput);
    const lines = [
      '<?xml version="1.0" encoding="UTF-8" standalone="yes"?>',
      '<w:document xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main" xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships">',
      "  <w:body>"
    ];

    for (const blk of docModel.blocks) {
      if (blk.type === "table") {
        const tableWidth = docModel.page.orientation === "landscape" ? 13200 : 9000;
        const colCount = Math.max(1, ...blk.rows.map((r) => r.length));
        const colWidth = Math.max(700, Math.floor(tableWidth / colCount));
        lines.push("    <w:tbl>");
        lines.push("      <w:tblPr>");
        lines.push(`        <w:tblW w:w="${tableWidth}" w:type="dxa"/>`);
        lines.push("        <w:tblBorders>");
        for (const side of ["top", "left", "bottom", "right", "insideH", "insideV"]) {
          lines.push(`          <w:${side} w:val="single" w:sz="4" w:space="0" w:color="CCCCCC"/>`);
        }
        lines.push("        </w:tblBorders>");
        lines.push("      </w:tblPr>");
        lines.push("      <w:tblGrid>");
        for (let c = 0; c < colCount; c++) {
          lines.push(`        <w:gridCol w:w="${colWidth}"/>`);
        }
        lines.push("      </w:tblGrid>");
        for (const row of blk.rows) {
          lines.push("      <w:tr>");
          for (let c = 0; c < colCount; c++) {
            const cell = row[c] || { text: "", bold: false, italic: false, shade: false };
            const tcPr = cell.shade
              ? '<w:tcPr><w:shd w:val="clear" w:fill="EFECE6"/></w:tcPr>'
              : "";
            const rPrParts = [];
            if (cell.bold) rPrParts.push("<w:b/>");
            if (cell.italic) rPrParts.push("<w:i/>");
            const rPr = rPrParts.length > 0 ? `<w:rPr>${rPrParts.join("")}</w:rPr>` : "";
            lines.push(
              `        <w:tc>${tcPr}<w:p><w:r>${rPr}<w:t xml:space="preserve">${escapeXml(cell.text)}</w:t></w:r></w:p></w:tc>`
            );
          }
          lines.push("      </w:tr>");
        }
        lines.push("    </w:tbl>");
      } else {
        const pPrParts = [];
        const styleVal =
          blk.style === "Heading2"
            ? "Heading2"
            : blk.style === "Heading1" || blk.heading
              ? "Heading1"
              : "";
        if (styleVal) pPrParts.push(`<w:pStyle w:val="${styleVal}"/>`);
        if (blk.align === "center" || blk.align === "right" || blk.align === "both") {
          pPrParts.push(`<w:jc w:val="${blk.align}"/>`);
        }
        const pPr = pPrParts.length > 0 ? `<w:pPr>${pPrParts.join("")}</w:pPr>` : "";

        const rPrParts = [];
        if (blk.bold) rPrParts.push("<w:b/>");
        if (blk.italic) rPrParts.push("<w:i/>");
        if (blk.underline) rPrParts.push('<w:u w:val="single"/>');
        if (blk.color) rPrParts.push(`<w:color w:val="${escapeXml(blk.color)}"/>`);
        if (Number.isFinite(blk.sizePt) && blk.sizePt > 0) {
          rPrParts.push(`<w:sz w:val="${Math.round(blk.sizePt * 2)}"/>`);
        }
        const rPr = rPrParts.length > 0 ? `<w:rPr>${rPrParts.join("")}</w:rPr>` : "";
        lines.push(
          `    <w:p>${pPr}<w:r>${rPr}<w:t xml:space="preserve">${escapeXml(blk.text)}</w:t></w:r></w:p>`
        );
      }
    }

    const marTwips = docModel.page.margin === "narrow" ? 720 : docModel.page.margin === "wide" ? 2160 : 1440;
    const pgSzAttr =
      docModel.page.orientation === "landscape"
        ? 'w:w="16838" w:h="11906" w:orient="landscape"'
        : 'w:w="11906" w:h="16838"';

    lines.push("    <w:sectPr>");
    lines.push(`      <w:pgSz ${pgSzAttr}/>`);
    lines.push(
      `      <w:pgMar w:top="${marTwips}" w:right="${marTwips}" w:bottom="${marTwips}" w:left="${marTwips}" w:header="708" w:footer="708" w:gutter="0"/>`
    );
    lines.push("    </w:sectPr>");
    lines.push("  </w:body>");
    lines.push("</w:document>");
    return lines.join("\n");
  }

  function parseXlsxXml(xmlStr) {
    const doc = parseXmlDoc(xmlStr);
    const colWidths = {};
    const colsNode = firstDescendantByLocalName(doc.documentElement, "cols");
    if (colsNode) {
      const colNodes = directChildrenByLocalName(colsNode, "col");
      for (const cn of colNodes) {
        const min = parseInt(cn.getAttribute("min") || "0", 10);
        const max = parseInt(cn.getAttribute("max") || String(min), 10);
        const w = parseFloat(cn.getAttribute("width") || "0");
        if (min > 0 && Number.isFinite(w) && w > 0) {
          const cappedMax = Math.min(max, 50);
          for (let idx = min - 1; idx < cappedMax; idx++) {
            colWidths[idx] = Math.round(w);
          }
        }
      }
    }

    const sheetData = firstDescendantByLocalName(doc.documentElement, "sheetData");
    const cells = {};
    let maxRow = 5;
    let maxCol = 5;

    if (sheetData) {
      const rowNodes = directChildrenByLocalName(sheetData, "row");
      for (let rIdx = 0; rIdx < rowNodes.length; rIdx++) {
        const rowNode = rowNodes[rIdx];
        const rAttr = parseInt(rowNode.getAttribute("r") || String(rIdx + 1), 10);
        const row0 = Number.isFinite(rAttr) && rAttr > 0 ? rAttr - 1 : rIdx;
        if (row0 + 1 > maxRow) maxRow = row0 + 1;

        const cellNodes = directChildrenByLocalName(rowNode, "c");
        for (let cIdx = 0; cIdx < cellNodes.length; cIdx++) {
          const cNode = cellNodes[cIdx];
          const ref = parseCellRef(cNode.getAttribute("r"));
          const r = ref ? ref.row : row0;
          const c = ref ? ref.col : cIdx;
          if (r + 1 > maxRow) maxRow = r + 1;
          if (c + 1 > maxCol) maxCol = c + 1;

          const fNode = firstDescendantByLocalName(cNode, "f");
          let raw = "";
          if (fNode) {
            raw = "=" + (fNode.textContent || "");
          } else {
            const isNode = firstDescendantByLocalName(cNode, "is");
            const tNode = isNode ? firstDescendantByLocalName(isNode, "t") : firstDescendantByLocalName(cNode, "t");
            if (tNode) {
              raw = tNode.textContent || "";
            } else {
              const vNode = firstDescendantByLocalName(cNode, "v");
              if (vNode) raw = vNode.textContent || "";
            }
          }
          if (raw !== "") {
            cells[`${r},${c}`] = raw;
          }
        }
      }
    }

    return {
      numRows: Math.max(maxRow + 4, 24),
      numCols: Math.max(maxCol + 2, 10),
      cells,
      colWidths,
      styles: {}
    };
  }

  function serializeXlsxModel(model) {
    const lines = [
      '<?xml version="1.0" encoding="UTF-8" standalone="yes"?>',
      '<worksheet xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main">',
      "  <cols>"
    ];

    const colWidths = model.colWidths || {};
    for (let c = 0; c < model.numCols; c++) {
      const w = Number.isFinite(colWidths[c]) && colWidths[c] > 0 ? colWidths[c] : c === 1 ? 34 : 16;
      lines.push(`    <col min="${c + 1}" max="${c + 1}" width="${w}" customWidth="1"/>`);
    }
    lines.push("  </cols>");
    lines.push("  <sheetData>");

    for (let r = 0; r < model.numRows; r++) {
      const rowCells = [];
      for (let c = 0; c < model.numCols; c++) {
        const raw = model.cells[`${r},${c}`];
        if (raw === undefined || raw === null || raw === "") continue;
        const coord = `${colToLetters(c)}${r + 1}`;
        const str = String(raw);
        if (str.startsWith("=") && str.length > 1) {
          rowCells.push(`      <c r="${coord}"><f>${escapeXml(str.slice(1))}</f><v>0</v></c>`);
        } else {
          rowCells.push(`      <c r="${coord}" t="inlineStr"><is><t xml:space="preserve">${escapeXml(str)}</t></is></c>`);
        }
      }
      if (rowCells.length > 0) {
        lines.push(`    <row r="${r + 1}">`);
        lines.push(...rowCells);
        lines.push("    </row>");
      }
    }

    lines.push("  </sheetData>");
    lines.push("</worksheet>");
    return lines.join("\n");
  }

  function cloneData(obj) {
    return JSON.parse(JSON.stringify(obj));
  }

  function autoGrowTextarea(ta) {
    if (!ta) return;
    ta.style.height = "auto";
    ta.style.height = Math.max(30, ta.scrollHeight) + "px";
  }

  function renderWordRuler(rulerEl, page, zoom) {
    if (!rulerEl) return;
    const totalCm = page.orientation === "landscape" ? 29 : 21;
    const marginCm = page.margin === "narrow" ? 1.3 : page.margin === "wide" ? 3.8 : 2.5;
    const basePx = page.orientation === "landscape" ? 980 : 720;
    const widthPx = Math.round((basePx * zoom) / 100);
    rulerEl.style.width = widthPx + "px";
    rulerEl.innerHTML = "";

    for (let cm = 0; cm <= totalCm; cm++) {
      const tick = document.createElement("span");
      const inMargin = cm < marginCm || cm > totalCm - marginCm;
      tick.className = "ruler-tick" + (inMargin ? " is-margin-zone" : "");
      tick.style.width = (100 / totalCm) + "%";
      if (cm > 0 && cm < totalCm) {
        tick.textContent = String(cm);
      }
      rulerEl.appendChild(tick);
    }
  }

  function renderWordEditor(container, docInput, ui, callbacks) {
    if (!callbacks && ui && typeof ui.onChange === "function") {
      callbacks = ui;
      ui = {};
    }
    ui = ui || {};
    callbacks = callbacks || { onChange: () => {} };

    let docModel = normalizeDocModel(docInput);
    let active = { bIdx: 0, rowIdx: null, colIdx: null };
    let zoom = 100;
    let lastFocused = null;
    let typingTimer = null;

    const history = [cloneData(docModel)];
    let histIdx = 0;
    const MAX_HIST = 40;

    function pushSnapshot() {
      clearTimeout(typingTimer);
      typingTimer = null;
      const snap = cloneData(docModel);
      const curStr = JSON.stringify(history[histIdx]);
      const nextStr = JSON.stringify(snap);
      if (curStr === nextStr) return;
      history.splice(histIdx + 1);
      history.push(snap);
      if (history.length > MAX_HIST) {
        history.shift();
      }
      histIdx = history.length - 1;
      notifyState();
    }

    function scheduleTypingSnapshot() {
      clearTimeout(typingTimer);
      typingTimer = setTimeout(() => {
        pushSnapshot();
      }, 380);
    }

    function emitChange(pushSnap) {
      if (pushSnap) pushSnapshot();
      callbacks.onChange(serializeDocxModel(docModel));
      notifyState();
    }

    function countWords() {
      let total = 0;
      for (const blk of docModel.blocks) {
        if (blk.type === "table") {
          for (const row of blk.rows) {
            for (const c of row) {
              const parts = String(c.text || "").trim().split(/\s+/).filter(Boolean);
              total += parts.length;
            }
          }
        } else {
          const parts = String(blk.text || "").trim().split(/\s+/).filter(Boolean);
          total += parts.length;
        }
      }
      return total;
    }

    function notifyState() {
      const blk = docModel.blocks[active.bIdx] || docModel.blocks[0];
      if (ui.onStateChange) {
        ui.onStateChange({
          activeBlock: blk,
          blockIndex: active.bIdx,
          blockCount: docModel.blocks.length,
          rowIdx: active.rowIdx,
          colIdx: active.colIdx,
          isTable: !!(blk && blk.type === "table"),
          canUndo: histIdx > 0,
          canRedo: histIdx < history.length - 1,
          wordCount: countWords(),
          page: docModel.page,
          zoom
        });
      }
    }

    function clampActive() {
      if (docModel.blocks.length === 0) {
        docModel.blocks.push(defaultParagraphBlock());
      }
      if (active.bIdx >= docModel.blocks.length) {
        active.bIdx = docModel.blocks.length - 1;
      }
      if (active.bIdx < 0) active.bIdx = 0;
      const blk = docModel.blocks[active.bIdx];
      if (blk.type !== "table") {
        active.rowIdx = null;
        active.colIdx = null;
      } else {
        if (active.rowIdx === null || active.rowIdx >= blk.rows.length) active.rowIdx = 0;
        if (active.colIdx === null || active.colIdx >= (blk.rows[0]?.length || 1)) active.colIdx = 0;
      }
    }

    function focusActiveBlock(caretPos) {
      const target = container.querySelector(
        active.rowIdx !== null
          ? `[data-bidx="${active.bIdx}"][data-ridx="${active.rowIdx}"][data-cidx="${active.colIdx}"]`
          : `[data-bidx="${active.bIdx}"]`
      );
      if (target) {
        target.focus();
        if (typeof caretPos === "number" && typeof target.setSelectionRange === "function") {
          target.setSelectionRange(caretPos, caretPos);
        }
      }
    }

    function renderCanvas() {
      clampActive();
      container.innerHTML = "";
      container.className =
        "word-page margin-" +
        docModel.page.margin +
        (docModel.page.orientation === "landscape" ? " is-landscape" : "");
      const basePx = docModel.page.orientation === "landscape" ? 980 : 720;
      container.style.width = Math.round((basePx * zoom) / 100) + "px";
      renderWordRuler(ui.rulerEl, docModel.page, zoom);

      docModel.blocks.forEach((blk, bIdx) => {
        const flow = document.createElement("div");
        flow.className = "word-flow-block" + (active.bIdx === bIdx ? " is-active-block" : "");

        flow.addEventListener("mousedown", () => {
          if (active.bIdx !== bIdx) {
            active.bIdx = bIdx;
            if (blk.type === "table") {
              if (active.rowIdx === null) active.rowIdx = 0;
              if (active.colIdx === null) active.colIdx = 0;
            } else {
              active.rowIdx = null;
              active.colIdx = null;
            }
            Array.from(container.children).forEach((el, idx) => {
              el.classList.toggle("is-active-block", idx === bIdx);
            });
            notifyState();
          }
        });

        if (blk.type === "paragraph") {
          if (blk.isLogo || /\$\{Gambar\[[^\]]+\]\}/.test(blk.text)) {
            const logoBox = document.createElement("div");
            logoBox.className = "word-logo-box";
            const lbl = document.createElement("span");
            lbl.textContent = "Gambar / Logo:";
            const inp = document.createElement("input");
            inp.type = "text";
            inp.className = "word-logo-input";
            inp.value = blk.text;
            inp.setAttribute("data-bidx", String(bIdx));
            inp.setAttribute("aria-label", "Tag placeholder gambar Word");
            inp.addEventListener("focus", () => {
              active = { bIdx, rowIdx: null, colIdx: null };
              lastFocused = { el: inp, update: (v) => { blk.text = v; } };
              notifyState();
            });
            inp.addEventListener("input", () => {
              blk.text = inp.value;
              scheduleTypingSnapshot();
              emitChange(false);
            });
            logoBox.appendChild(lbl);
            logoBox.appendChild(inp);
            flow.appendChild(logoBox);
          } else {
            const ta = document.createElement("textarea");
            ta.className =
              "word-para-input" +
              (blk.style === "Heading1" ? " is-h1" : blk.style === "Heading2" ? " is-h2" : "") +
              (blk.bold ? " is-bold" : "") +
              (blk.italic ? " is-italic" : "") +
              (blk.underline ? " is-underline" : "") +
              (blk.align === "center"
                ? " align-center"
                : blk.align === "right"
                  ? " align-right"
                  : blk.align === "both"
                    ? " align-both"
                    : "");
            if (blk.sizePt) {
              ta.style.fontSize = blk.sizePt + "pt";
            }
            if (blk.color) {
              ta.style.color = "#" + blk.color;
            }
            ta.rows = 1;
            ta.value = blk.text;
            ta.placeholder = "Ketik teks atau sisipkan placeholder ${...}";
            ta.setAttribute("data-bidx", String(bIdx));
            ta.setAttribute("aria-label", "Paragraf dokumen Word");
            ta.addEventListener("focus", () => {
              active = { bIdx, rowIdx: null, colIdx: null };
              lastFocused = { el: ta, update: (v) => { blk.text = v; } };
              Array.from(container.children).forEach((el, idx) => {
                el.classList.toggle("is-active-block", idx === bIdx);
              });
              notifyState();
            });
            ta.addEventListener("input", () => {
              blk.text = ta.value;
              autoGrowTextarea(ta);
              scheduleTypingSnapshot();
              emitChange(false);
            });
            ta.addEventListener("keydown", (e) => {
              if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === "z") {
                e.preventDefault();
                if (e.shiftKey) controller.redo();
                else controller.undo();
                return;
              }
              if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === "y") {
                e.preventDefault();
                controller.redo();
                return;
              }
              if (e.key === "Enter" && !e.shiftKey) {
                e.preventDefault();
                const pos = ta.selectionStart ?? ta.value.length;
                const before = ta.value.slice(0, pos);
                const after = ta.value.slice(pos);
                blk.text = before;
                docModel.blocks.splice(bIdx + 1, 0, defaultParagraphBlock({ text: after, align: blk.align }));
                active = { bIdx: bIdx + 1, rowIdx: null, colIdx: null };
                renderCanvas();
                emitChange(true);
                focusActiveBlock(0);
              } else if (
                e.key === "Backspace" &&
                ta.selectionStart === 0 &&
                ta.selectionEnd === 0 &&
                docModel.blocks.length > 1 &&
                ta.value === ""
              ) {
                e.preventDefault();
                docModel.blocks.splice(bIdx, 1);
                active = { bIdx: Math.max(0, bIdx - 1), rowIdx: null, colIdx: null };
                renderCanvas();
                emitChange(true);
                focusActiveBlock();
              }
            });
            flow.appendChild(ta);
            requestAnimationFrame(() => autoGrowTextarea(ta));
          }
        } else {
          const wrap = document.createElement("div");
          wrap.className = "word-table-wrap";
          const tbl = document.createElement("table");
          tbl.className = "word-table";
          const tbody = document.createElement("tbody");

          blk.rows.forEach((row, rIdx) => {
            const tr = document.createElement("tr");
            const isRepeat = row.some((c) => /\$Ulang_(Grup|Bawah)\{/.test(c.text));
            if (isRepeat) tr.className = "is-repeat-row";

            row.forEach((cell, cIdx) => {
              const td = document.createElement("td");
              if (cell.shade) td.className = "is-shaded-cell";
              const inp = document.createElement("input");
              inp.type = "text";
              inp.className =
                "word-cell-input" +
                (cell.bold ? " is-bold" : "") +
                (cell.italic ? " is-italic" : "");
              inp.value = cell.text;
              inp.setAttribute("data-bidx", String(bIdx));
              inp.setAttribute("data-ridx", String(rIdx));
              inp.setAttribute("data-cidx", String(cIdx));
              inp.setAttribute("aria-label", "Sel tabel Word baris " + (rIdx + 1) + " kolom " + (cIdx + 1));
              inp.addEventListener("focus", () => {
                active = { bIdx, rowIdx: rIdx, colIdx: cIdx };
                Array.from(container.children).forEach((el, idx) => {
                  el.classList.toggle("is-active-block", idx === bIdx);
                });
                lastFocused = {
                  el: inp,
                  update: (v) => {
                    cell.text = v;
                    const repeatNow = row.some((c) => /\$Ulang_(Grup|Bawah)\{/.test(c.text));
                    tr.className = repeatNow ? "is-repeat-row" : "";
                  }
                };
                notifyState();
              });
              inp.addEventListener("input", () => {
                cell.text = inp.value;
                const repeatNow = row.some((c) => /\$Ulang_(Grup|Bawah)\{/.test(c.text));
                tr.className = repeatNow ? "is-repeat-row" : "";
                scheduleTypingSnapshot();
                emitChange(false);
              });
              td.appendChild(inp);
              tr.appendChild(td);
            });
            tbody.appendChild(tr);
          });

          tbl.appendChild(tbody);
          wrap.appendChild(tbl);
          flow.appendChild(wrap);
        }

        container.appendChild(flow);
      });

      notifyState();
    }

    function applyFormat(mutator) {
      clampActive();
      const blk = docModel.blocks[active.bIdx];
      if (!blk) return;
      mutator(blk);
      renderCanvas();
      emitChange(true);
      focusActiveBlock();
    }

    const controller = {
      getModel() {
        return docModel;
      },
      undo() {
        clearTimeout(typingTimer);
        if (histIdx <= 0) return;
        histIdx -= 1;
        docModel = cloneData(history[histIdx]);
        renderCanvas();
        callbacks.onChange(serializeDocxModel(docModel));
        notifyState();
      },
      redo() {
        clearTimeout(typingTimer);
        if (histIdx >= history.length - 1) return;
        histIdx += 1;
        docModel = cloneData(history[histIdx]);
        renderCanvas();
        callbacks.onChange(serializeDocxModel(docModel));
        notifyState();
      },
      setStyle(style) {
        applyFormat((blk) => {
          if (blk.type !== "paragraph") return;
          blk.style = style;
          blk.heading = style !== "Normal";
        });
      },
      setSize(sizePt) {
        applyFormat((blk) => {
          if (blk.type !== "paragraph") return;
          blk.sizePt = sizePt ? parseInt(sizePt, 10) : null;
        });
      },
      toggleBold() {
        applyFormat((blk) => {
          if (blk.type === "table" && active.rowIdx !== null) {
            const cell = blk.rows[active.rowIdx]?.[active.colIdx];
            if (cell) cell.bold = !cell.bold;
          } else if (blk.type === "paragraph") {
            blk.bold = !blk.bold;
          }
        });
      },
      toggleItalic() {
        applyFormat((blk) => {
          if (blk.type === "table" && active.rowIdx !== null) {
            const cell = blk.rows[active.rowIdx]?.[active.colIdx];
            if (cell) cell.italic = !cell.italic;
          } else if (blk.type === "paragraph") {
            blk.italic = !blk.italic;
          }
        });
      },
      toggleUnderline() {
        applyFormat((blk) => {
          if (blk.type === "paragraph") blk.underline = !blk.underline;
        });
      },
      setColor(hex) {
        applyFormat((blk) => {
          if (blk.type === "paragraph") blk.color = hex || "";
        });
      },
      setAlign(align) {
        applyFormat((blk) => {
          if (blk.type === "paragraph") blk.align = align;
        });
      },
      moveBlock(delta) {
        clampActive();
        const nextIdx = active.bIdx + delta;
        if (nextIdx < 0 || nextIdx >= docModel.blocks.length) return;
        const arr = docModel.blocks;
        [arr[active.bIdx], arr[nextIdx]] = [arr[nextIdx], arr[active.bIdx]];
        active.bIdx = nextIdx;
        renderCanvas();
        emitChange(true);
        focusActiveBlock();
      },
      duplicateBlock() {
        clampActive();
        const copy = cloneData(docModel.blocks[active.bIdx]);
        docModel.blocks.splice(active.bIdx + 1, 0, copy);
        active.bIdx += 1;
        renderCanvas();
        emitChange(true);
        focusActiveBlock();
      },
      deleteBlock() {
        clampActive();
        if (docModel.blocks.length <= 1) return;
        docModel.blocks.splice(active.bIdx, 1);
        active = { bIdx: Math.max(0, active.bIdx - 1), rowIdx: null, colIdx: null };
        renderCanvas();
        emitChange(true);
        focusActiveBlock();
      },
      addHeading() {
        clampActive();
        docModel.blocks.splice(
          active.bIdx + 1,
          0,
          defaultParagraphBlock({ text: "Judul Bagian Baru", style: "Heading1", heading: true })
        );
        active = { bIdx: active.bIdx + 1, rowIdx: null, colIdx: null };
        renderCanvas();
        emitChange(true);
        focusActiveBlock();
      },
      addParagraph() {
        clampActive();
        docModel.blocks.splice(
          active.bIdx + 1,
          0,
          defaultParagraphBlock({ text: "Paragraf baru untuk ${perusahaan}" })
        );
        active = { bIdx: active.bIdx + 1, rowIdx: null, colIdx: null };
        renderCanvas();
        emitChange(true);
        focusActiveBlock();
      },
      addTable() {
        clampActive();
        docModel.blocks.splice(active.bIdx + 1, 0, {
          type: "table",
          rows: [
            [
              { text: "No", bold: true, italic: false, shade: true },
              { text: "Item", bold: true, italic: false, shade: true },
              { text: "Subtotal", bold: true, italic: false, shade: true }
            ],
            [
              { text: "$Ulang_Grup{items.no}", bold: false, italic: false, shade: false },
              { text: "$Ulang_Grup{items.nama}", bold: false, italic: false, shade: false },
              { text: "$Ulang_Grup{items.subtotal}", bold: false, italic: false, shade: false }
            ]
          ]
        });
        active = { bIdx: active.bIdx + 1, rowIdx: 0, colIdx: 0 };
        renderCanvas();
        emitChange(true);
        focusActiveBlock();
      },
      addLogo() {
        docModel.blocks.unshift(
          defaultParagraphBlock({
            text: "${Gambar[logo, 18x18]}",
            align: "center",
            isLogo: true
          })
        );
        active = { bIdx: 0, rowIdx: null, colIdx: null };
        renderCanvas();
        emitChange(true);
      },
      tableAddRow() {
        clampActive();
        const blk = docModel.blocks[active.bIdx];
        if (!blk || blk.type !== "table") return;
        const cols = Math.max(1, blk.rows[0]?.length || 3);
        const newRow = Array.from({ length: cols }, () => ({
          text: "",
          bold: false,
          italic: false,
          shade: false
        }));
        const insertAt = active.rowIdx !== null ? active.rowIdx + 1 : blk.rows.length;
        blk.rows.splice(insertAt, 0, newRow);
        active.rowIdx = insertAt;
        renderCanvas();
        emitChange(true);
        focusActiveBlock();
      },
      tableDelRow() {
        clampActive();
        const blk = docModel.blocks[active.bIdx];
        if (!blk || blk.type !== "table" || blk.rows.length <= 1) return;
        const rm = active.rowIdx !== null ? active.rowIdx : blk.rows.length - 1;
        blk.rows.splice(rm, 1);
        active.rowIdx = Math.min(rm, blk.rows.length - 1);
        renderCanvas();
        emitChange(true);
        focusActiveBlock();
      },
      tableAddCol() {
        clampActive();
        const blk = docModel.blocks[active.bIdx];
        if (!blk || blk.type !== "table") return;
        const insertAt = active.colIdx !== null ? active.colIdx + 1 : (blk.rows[0]?.length || 0);
        for (let r = 0; r < blk.rows.length; r++) {
          blk.rows[r].splice(insertAt, 0, {
            text: "",
            bold: r === 0,
            italic: false,
            shade: !!blk.rows[r][0]?.shade
          });
        }
        active.colIdx = insertAt;
        renderCanvas();
        emitChange(true);
        focusActiveBlock();
      },
      tableDelCol() {
        clampActive();
        const blk = docModel.blocks[active.bIdx];
        if (!blk || blk.type !== "table" || (blk.rows[0]?.length || 1) <= 1) return;
        const rm = active.colIdx !== null ? active.colIdx : blk.rows[0].length - 1;
        for (const row of blk.rows) {
          row.splice(rm, 1);
        }
        active.colIdx = Math.min(rm, blk.rows[0].length - 1);
        renderCanvas();
        emitChange(true);
        focusActiveBlock();
      },
      tableToggleShade() {
        clampActive();
        const blk = docModel.blocks[active.bIdx];
        if (!blk || blk.type !== "table") return;
        const rIdx = active.rowIdx !== null ? active.rowIdx : 0;
        const row = blk.rows[rIdx];
        if (!row) return;
        const nextShade = !row.some((c) => c.shade);
        for (const c of row) c.shade = nextShade;
        renderCanvas();
        emitChange(true);
        focusActiveBlock();
      },
      setOrientation(orient) {
        docModel.page.orientation = orient === "landscape" ? "landscape" : "portrait";
        renderCanvas();
        emitChange(true);
      },
      setMargin(margin) {
        docModel.page.margin =
          margin === "narrow" || margin === "wide" ? margin : "normal";
        renderCanvas();
        emitChange(true);
      },
      setZoom(delta) {
        const next = Math.max(75, Math.min(125, zoom + delta));
        if (next === zoom) return;
        zoom = next;
        renderCanvas();
        notifyState();
      },
      insertToken(token) {
        if (lastFocused && document.body.contains(lastFocused.el)) {
          const el = lastFocused.el;
          const start = el.selectionStart ?? el.value.length;
          const end = el.selectionEnd ?? el.value.length;
          el.value = el.value.slice(0, start) + token + el.value.slice(end);
          lastFocused.update(el.value);
          el.focus();
          const pos = start + token.length;
          if (typeof el.setSelectionRange === "function") el.setSelectionRange(pos, pos);
          if (el.tagName === "TEXTAREA") autoGrowTextarea(el);
          emitChange(true);
          return true;
        }
        docModel.blocks.push(defaultParagraphBlock({ text: token }));
        active = { bIdx: docModel.blocks.length - 1, rowIdx: null, colIdx: null };
        renderCanvas();
        emitChange(true);
        return true;
      }
    };

    renderCanvas();
    return controller;
  }

  function renderExcelEditor(tableEl, formulaInput, cellRefEl, model, ui, callbacks) {
    if (!callbacks && ui && typeof ui.onChange === "function") {
      callbacks = ui;
      ui = {};
    }
    ui = ui || {};
    callbacks = callbacks || { onChange: () => {} };

    if (!model.colWidths) model.colWidths = {};
    if (!model.styles) model.styles = {};

    let active = { r: 0, c: 0 };
    const cellInputs = new Map();
    const colHeadThs = [];
    const rowHeadThs = [];
    const colEls = [];
    let typingTimer = null;

    const history = [cloneData(model)];
    let histIdx = 0;
    const MAX_HIST = 40;

    function coordOf(r, c) {
      return `${colToLetters(c)}${r + 1}`;
    }

    function keyOf(r, c) {
      return `${r},${c}`;
    }

    function defaultColChars(c) {
      return Number.isFinite(model.colWidths[c]) && model.colWidths[c] > 0
        ? model.colWidths[c]
        : c === 1
          ? 28
          : 15;
    }

    function charsToPx(chars) {
      return Math.max(72, Math.min(420, Math.round(chars * 7.6)));
    }

    function pushSnapshot() {
      clearTimeout(typingTimer);
      typingTimer = null;
      const snap = cloneData(model);
      if (JSON.stringify(history[histIdx]) === JSON.stringify(snap)) return;
      history.splice(histIdx + 1);
      history.push(snap);
      if (history.length > MAX_HIST) history.shift();
      histIdx = history.length - 1;
      notifyState();
    }

    function scheduleTypingSnapshot() {
      clearTimeout(typingTimer);
      typingTimer = setTimeout(() => pushSnapshot(), 380);
    }

    function emitChange(pushSnap) {
      if (pushSnap) pushSnapshot();
      callbacks.onChange(serializeXlsxModel(model));
      notifyState();
    }

    function setRefDisplay(val) {
      if ("value" in cellRefEl) cellRefEl.value = val;
      else cellRefEl.textContent = val;
    }

    function notifyState() {
      const k = keyOf(active.r, active.c);
      if (ui.onStateChange) {
        ui.onStateChange({
          coord: coordOf(active.r, active.c),
          row: active.r,
          col: active.c,
          numRows: model.numRows,
          numCols: model.numCols,
          value: model.cells[k] || "",
          style: model.styles[k] || {},
          canUndo: histIdx > 0,
          canRedo: histIdx < history.length - 1
        });
      }
    }

    function rowHasRepeat(r) {
      for (let c = 0; c < model.numCols; c++) {
        const val = model.cells[keyOf(r, c)] || "";
        if (/\$Ulang_(Grup|Bawah)\{/.test(val)) return true;
      }
      return false;
    }

    function applyCellVisual(inp, r, c) {
      const k = keyOf(r, c);
      const val = model.cells[k] || "";
      const st = model.styles[k] || {};
      inp.classList.toggle("is-formula-cell", val.startsWith("="));
      inp.classList.toggle("is-bold", !!st.bold);
      inp.classList.toggle("is-italic", !!st.italic);
      inp.classList.toggle("align-center", st.align === "center");
      inp.classList.toggle("align-right", st.align === "right");
    }

    function selectCell(r, c, focusInput) {
      const prev = cellInputs.get(keyOf(active.r, active.c));
      if (prev) prev.classList.remove("is-selected-cell");
      if (colHeadThs[active.c]) colHeadThs[active.c].classList.remove("is-active-header");
      if (rowHeadThs[active.r]) rowHeadThs[active.r].classList.remove("is-active-header");

      active = {
        r: Math.max(0, Math.min(model.numRows - 1, r)),
        c: Math.max(0, Math.min(model.numCols - 1, c))
      };
      setRefDisplay(coordOf(active.r, active.c));
      formulaInput.value = model.cells[keyOf(active.r, active.c)] || "";

      if (colHeadThs[active.c]) colHeadThs[active.c].classList.add("is-active-header");
      if (rowHeadThs[active.r]) rowHeadThs[active.r].classList.add("is-active-header");

      const cur = cellInputs.get(keyOf(active.r, active.c));
      if (cur) {
        cur.classList.add("is-selected-cell");
        if (focusInput) {
          cur.focus();
          cur.scrollIntoView({ block: "nearest", inline: "nearest" });
        }
      }
      notifyState();
    }

    function updateCellValue(r, c, val, fromFormulaBar, pushSnap) {
      const k = keyOf(r, c);
      if (val === "") {
        delete model.cells[k];
      } else {
        model.cells[k] = val;
      }
      const inp = cellInputs.get(k);
      if (inp) {
        if (fromFormulaBar) inp.value = val;
        applyCellVisual(inp, r, c);
        const tr = inp.closest("tr");
        if (tr) tr.classList.toggle("is-repeat-row", rowHasRepeat(r));
      }
      if (!fromFormulaBar && active.r === r && active.c === c) {
        formulaInput.value = val;
      }
      if (pushSnap) emitChange(true);
      else {
        scheduleTypingSnapshot();
        emitChange(false);
      }
    }

    function handleTsvPaste(text, startR, startC) {
      const rawLines = text.replace(/\r\n/g, "\n").replace(/\r/g, "\n").split("\n");
      if (rawLines.length > 1 && rawLines[rawLines.length - 1] === "") {
        rawLines.pop();
      }
      const grid = rawLines.map((ln) => ln.split("\t"));
      const maxColsNeeded = Math.max(...grid.map((row) => row.length));
      if (startR + grid.length > model.numRows) {
        model.numRows = Math.min(120, startR + grid.length + 2);
      }
      if (startC + maxColsNeeded > model.numCols) {
        model.numCols = Math.min(26, startC + maxColsNeeded + 1);
      }
      for (let dr = 0; dr < grid.length; dr++) {
        for (let dc = 0; dc < grid[dr].length; dc++) {
          const rr = startR + dr;
          const cc = startC + dc;
          if (rr < model.numRows && cc < model.numCols) {
            const v = grid[dr][dc];
            if (v === "") delete model.cells[keyOf(rr, cc)];
            else model.cells[keyOf(rr, cc)] = v;
          }
        }
      }
      buildTable();
      emitChange(true);
      selectCell(startR, startC, true);
    }

    function attachColResize(th, cIdx) {
      const handle = document.createElement("span");
      handle.className = "excel-col-resizer";
      handle.title = "Tarik untuk mengubah lebar kolom";
      handle.addEventListener("mousedown", (e) => {
        e.preventDefault();
        e.stopPropagation();
        const startX = e.clientX;
        const colEl = colEls[cIdx];
        const startPx = colEl ? parseInt(colEl.style.width, 10) || charsToPx(defaultColChars(cIdx)) : 114;

        function onMove(mv) {
          const nextPx = Math.max(64, Math.min(440, startPx + (mv.clientX - startX)));
          if (colEl) colEl.style.width = nextPx + "px";
        }
        function onUp(up) {
          document.removeEventListener("mousemove", onMove);
          document.removeEventListener("mouseup", onUp);
          const finalPx = Math.max(64, Math.min(440, startPx + (up.clientX - startX)));
          model.colWidths[cIdx] = Math.max(8, Math.min(58, Math.round(finalPx / 7.6)));
          emitChange(true);
        }
        document.addEventListener("mousemove", onMove);
        document.addEventListener("mouseup", onUp);
      });
      th.appendChild(handle);
    }

    function buildTable() {
      tableEl.innerHTML = "";
      cellInputs.clear();
      colHeadThs.length = 0;
      rowHeadThs.length = 0;
      colEls.length = 0;

      const colgroup = document.createElement("colgroup");
      const cornerCol = document.createElement("col");
      cornerCol.style.width = "44px";
      colgroup.appendChild(cornerCol);
      for (let c = 0; c < model.numCols; c++) {
        const colEl = document.createElement("col");
        colEl.style.width = charsToPx(defaultColChars(c)) + "px";
        colEls.push(colEl);
        colgroup.appendChild(colEl);
      }
      tableEl.appendChild(colgroup);

      const thead = document.createElement("thead");
      const headTr = document.createElement("tr");
      const cornerTh = document.createElement("th");
      cornerTh.className = "excel-corner-head";
      cornerTh.textContent = "#";
      headTr.appendChild(cornerTh);
      for (let c = 0; c < model.numCols; c++) {
        const th = document.createElement("th");
        th.className = "excel-col-head";
        th.textContent = colToLetters(c);
        attachColResize(th, c);
        colHeadThs.push(th);
        headTr.appendChild(th);
      }
      thead.appendChild(headTr);
      tableEl.appendChild(thead);

      const tbody = document.createElement("tbody");
      for (let r = 0; r < model.numRows; r++) {
        const tr = document.createElement("tr");
        if (rowHasRepeat(r)) tr.className = "is-repeat-row";

        const rTh = document.createElement("th");
        rTh.className = "excel-row-head";
        rTh.scope = "row";
        rTh.textContent = String(r + 1);
        rTh.addEventListener("click", () => selectCell(r, 0, true));
        rowHeadThs.push(rTh);
        tr.appendChild(rTh);

        for (let c = 0; c < model.numCols; c++) {
          const td = document.createElement("td");
          const inp = document.createElement("input");
          inp.type = "text";
          const val = model.cells[keyOf(r, c)] || "";
          inp.value = val;
          inp.className = "excel-cell-input";
          applyCellVisual(inp, r, c);
          inp.setAttribute("aria-label", "Sel " + coordOf(r, c));

          let beforeEditVal = val;
          inp.addEventListener("focus", () => {
            beforeEditVal = inp.value;
            selectCell(r, c, false);
          });
          inp.addEventListener("input", () => updateCellValue(r, c, inp.value, false, false));
          inp.addEventListener("paste", (e) => {
            const txt = e.clipboardData?.getData("text/plain") || "";
            if (txt.includes("\t") || txt.includes("\n")) {
              e.preventDefault();
              handleTsvPaste(txt, r, c);
            }
          });
          inp.addEventListener("keydown", (e) => {
            if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === "z") {
              e.preventDefault();
              if (e.shiftKey) controller.redo();
              else controller.undo();
              return;
            }
            if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === "y") {
              e.preventDefault();
              controller.redo();
              return;
            }
            if (e.key === "Escape") {
              if (inp.value !== beforeEditVal) {
                e.preventDefault();
                e.stopPropagation();
                updateCellValue(r, c, beforeEditVal, true, false);
              }
              return;
            }
            if (e.key === "Enter" || e.key === "ArrowDown") {
              e.preventDefault();
              selectCell(r + 1, c, true);
            } else if (e.key === "ArrowUp") {
              e.preventDefault();
              selectCell(r - 1, c, true);
            } else if (e.key === "Tab") {
              e.preventDefault();
              if (e.shiftKey) {
                if (c > 0) selectCell(r, c - 1, true);
                else if (r > 0) selectCell(r - 1, model.numCols - 1, true);
              } else {
                if (c + 1 < model.numCols) selectCell(r, c + 1, true);
                else if (r + 1 < model.numRows) selectCell(r + 1, 0, true);
              }
            } else if (e.key === "ArrowLeft" && inp.selectionStart === 0 && inp.selectionEnd === 0) {
              e.preventDefault();
              selectCell(r, c - 1, true);
            } else if (
              e.key === "ArrowRight" &&
              inp.selectionStart === inp.value.length &&
              inp.selectionEnd === inp.value.length
            ) {
              e.preventDefault();
              selectCell(r, c + 1, true);
            }
          });

          cellInputs.set(keyOf(r, c), inp);
          td.appendChild(inp);
          tr.appendChild(td);
        }
        tbody.appendChild(tr);
      }
      tableEl.appendChild(tbody);
      selectCell(active.r, active.c, false);
    }

    function shiftGridCells(axis, startIndex, delta) {
      const nextCells = {};
      const nextStyles = {};
      for (const [k, v] of Object.entries(model.cells)) {
        const [rs, cs] = k.split(",").map(Number);
        let nr = rs;
        let nc = cs;
        if (axis === "row") {
          if (delta < 0 && rs === startIndex) continue;
          if (rs >= startIndex) nr = rs + delta;
        } else {
          if (delta < 0 && cs === startIndex) continue;
          if (cs >= startIndex) nc = cs + delta;
        }
        if (nr >= 0 && nc >= 0) nextCells[`${nr},${nc}`] = v;
      }
      for (const [k, v] of Object.entries(model.styles)) {
        const [rs, cs] = k.split(",").map(Number);
        let nr = rs;
        let nc = cs;
        if (axis === "row") {
          if (delta < 0 && rs === startIndex) continue;
          if (rs >= startIndex) nr = rs + delta;
        } else {
          if (delta < 0 && cs === startIndex) continue;
          if (cs >= startIndex) nc = cs + delta;
        }
        if (nr >= 0 && nc >= 0) nextStyles[`${nr},${nc}`] = v;
      }
      model.cells = nextCells;
      model.styles = nextStyles;

      if (axis === "col") {
        const nextW = {};
        for (const [cs, w] of Object.entries(model.colWidths)) {
          const c = Number(cs);
          if (delta < 0 && c === startIndex) continue;
          const nc = c >= startIndex ? c + delta : c;
          if (nc >= 0) nextW[nc] = w;
        }
        model.colWidths = nextW;
      }
    }

    formulaInput.oninput = () => {
      updateCellValue(active.r, active.c, formulaInput.value, true, false);
    };
    formulaInput.onkeydown = (e) => {
      if (e.key === "Enter") {
        e.preventDefault();
        pushSnapshot();
        selectCell(active.r + 1, active.c, true);
      }
    };

    if (cellRefEl && cellRefEl.tagName === "INPUT") {
      cellRefEl.onkeydown = (e) => {
        if (e.key === "Enter") {
          e.preventDefault();
          const ref = parseCellRef(cellRefEl.value);
          if (!ref || ref.row < 0 || ref.col < 0 || ref.row >= 120 || ref.col >= 26) {
            setRefDisplay(coordOf(active.r, active.c));
            return;
          }
          let rebuilt = false;
          if (ref.row >= model.numRows) {
            model.numRows = ref.row + 1;
            rebuilt = true;
          }
          if (ref.col >= model.numCols) {
            model.numCols = ref.col + 1;
            rebuilt = true;
          }
          if (rebuilt) buildTable();
          selectCell(ref.row, ref.col, true);
        }
      };
      cellRefEl.onblur = () => {
        setRefDisplay(coordOf(active.r, active.c));
      };
    }

    buildTable();

    const controller = {
      undo() {
        clearTimeout(typingTimer);
        if (histIdx <= 0) return;
        histIdx -= 1;
        const snap = cloneData(history[histIdx]);
        model.numRows = snap.numRows;
        model.numCols = snap.numCols;
        model.cells = snap.cells;
        model.colWidths = snap.colWidths || {};
        model.styles = snap.styles || {};
        buildTable();
        callbacks.onChange(serializeXlsxModel(model));
        notifyState();
      },
      redo() {
        clearTimeout(typingTimer);
        if (histIdx >= history.length - 1) return;
        histIdx += 1;
        const snap = cloneData(history[histIdx]);
        model.numRows = snap.numRows;
        model.numCols = snap.numCols;
        model.cells = snap.cells;
        model.colWidths = snap.colWidths || {};
        model.styles = snap.styles || {};
        buildTable();
        callbacks.onChange(serializeXlsxModel(model));
        notifyState();
      },
      toggleCellBold() {
        const k = keyOf(active.r, active.c);
        model.styles[k] = Object.assign({}, model.styles[k], { bold: !model.styles[k]?.bold });
        const inp = cellInputs.get(k);
        if (inp) applyCellVisual(inp, active.r, active.c);
        pushSnapshot();
      },
      toggleCellItalic() {
        const k = keyOf(active.r, active.c);
        model.styles[k] = Object.assign({}, model.styles[k], { italic: !model.styles[k]?.italic });
        const inp = cellInputs.get(k);
        if (inp) applyCellVisual(inp, active.r, active.c);
        pushSnapshot();
      },
      setCellAlign(align) {
        const k = keyOf(active.r, active.c);
        model.styles[k] = Object.assign({}, model.styles[k], { align });
        const inp = cellInputs.get(k);
        if (inp) applyCellVisual(inp, active.r, active.c);
        pushSnapshot();
      },
      clearActiveCell() {
        updateCellValue(active.r, active.c, "", true, true);
        selectCell(active.r, active.c, true);
      },
      insertAutoSum() {
        let startR = null;
        let endR = null;
        for (let r = active.r - 1; r >= 0; r--) {
          const val = (model.cells[keyOf(r, active.c)] || "").trim();
          const isNumericOrFormula = val !== "" && (/^[=-]?\d/.test(val) || val.startsWith("=") || /\$Ulang_/.test(val));
          if (isNumericOrFormula) {
            if (endR === null) endR = r;
            startR = r;
          } else if (endR !== null) {
            break;
          }
        }
        const colL = colToLetters(active.c);
        const expr =
          startR !== null && endR !== null
            ? `=SUM(${colL}${startR + 1}:${colL}${endR + 1})`
            : "=SUM(E4:E4)";
        updateCellValue(active.r, active.c, expr, true, true);
        selectCell(active.r, active.c, true);
      },
      insertFormula(expr) {
        updateCellValue(active.r, active.c, expr, true, true);
        selectCell(active.r, active.c, true);
      },
      setActiveColWidth(widthChars) {
        const w = Math.max(8, Math.min(58, parseInt(widthChars, 10) || 16));
        model.colWidths[active.c] = w;
        if (colEls[active.c]) colEls[active.c].style.width = charsToPx(w) + "px";
        emitChange(true);
      },
      insertRow(offset) {
        const idx = Math.max(0, Math.min(model.numRows, active.r + (offset || 0)));
        shiftGridCells("row", idx, 1);
        model.numRows += 1;
        buildTable();
        emitChange(true);
        selectCell(idx, active.c, true);
      },
      deleteActiveRow() {
        if (model.numRows <= 1) return;
        shiftGridCells("row", active.r, -1);
        model.numRows -= 1;
        buildTable();
        emitChange(true);
        selectCell(Math.min(active.r, model.numRows - 1), active.c, true);
      },
      insertCol(offset) {
        if (model.numCols >= 26) return;
        const idx = Math.max(0, Math.min(model.numCols, active.c + (offset || 0)));
        shiftGridCells("col", idx, 1);
        model.numCols += 1;
        buildTable();
        emitChange(true);
        selectCell(active.r, idx, true);
      },
      deleteActiveCol() {
        if (model.numCols <= 1) return;
        shiftGridCells("col", active.c, -1);
        model.numCols -= 1;
        buildTable();
        emitChange(true);
        selectCell(active.r, Math.min(active.c, model.numCols - 1), true);
      },
      addRow() {
        model.numRows += 1;
        buildTable();
        emitChange(true);
        selectCell(model.numRows - 1, 0, true);
      },
      delRow() {
        if (model.numRows <= 1) return;
        const last = model.numRows - 1;
        for (let c = 0; c < model.numCols; c++) {
          delete model.cells[keyOf(last, c)];
          delete model.styles[keyOf(last, c)];
        }
        model.numRows -= 1;
        buildTable();
        emitChange(true);
      },
      addCol() {
        if (model.numCols >= 26) return;
        model.numCols += 1;
        buildTable();
        emitChange(true);
      },
      delCol() {
        if (model.numCols <= 1) return;
        const last = model.numCols - 1;
        for (let r = 0; r < model.numRows; r++) {
          delete model.cells[keyOf(r, last)];
          delete model.styles[keyOf(r, last)];
        }
        delete model.colWidths[last];
        model.numCols -= 1;
        buildTable();
        emitChange(true);
      },
      insertToken(token) {
        const curVal = model.cells[keyOf(active.r, active.c)] || "";
        const nextVal = curVal ? curVal + token : token;
        updateCellValue(active.r, active.c, nextVal, true, true);
        formulaInput.value = nextVal;
      }
    };

    return controller;
  }

  const api = {
    parseDocxXml,
    serializeDocxModel,
    parseXlsxXml,
    serializeXlsxModel,
    renderWordEditor,
    renderExcelEditor
  };

  if (typeof module !== "undefined" && module.exports) {
    module.exports = api;
  } else {
    root.DteVisualEditors = api;
  }
})(typeof window !== "undefined" ? window : globalThis);
