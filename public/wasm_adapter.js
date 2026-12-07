(function () {
  const scriptEl =
    document.currentScript || document.querySelector('script[src*="wasm_adapter.js"]');
  const scriptSrc = scriptEl ? scriptEl.src : window.location.href;
  const pkgUrl = new URL("../pkg/dte_wasm_playground.js", scriptSrc).href;

  let modPromise = null;
  function loadWasm() {
    if (!modPromise) {
      modPromise = import(pkgUrl).then(async (mod) => {
        await mod.default();
        return mod;
      });
    }
    return modPromise;
  }

  // Mulai inisialisasi WASM segera saat halaman dimuat
  loadWasm().catch((err) => {
    console.error("Gagal memuat modul WebAssembly playground:", err);
  });

  function base64ToUint8Array(b64) {
    if (!b64) return new Uint8Array(0);
    const bin = atob(b64);
    const bytes = new Uint8Array(bin.length);
    for (let i = 0; i < bin.length; i++) {
      bytes[i] = bin.charCodeAt(i);
    }
    return bytes;
  }

  function envelopeToResponse(rawEnvelope, elapsedMs) {
    const env = JSON.parse(rawEnvelope);
    const headers = new Headers();
    headers.set("Content-Type", env.content_type || "application/octet-stream");
    headers.set("Cache-Control", "no-store");
    if (env.disposition) {
      headers.set("Content-Disposition", env.disposition);
    }

    if (!env.ok) {
      const errBody = JSON.stringify({ error: env.error || "Terjadi kesalahan WASM." });
      headers.set("Content-Type", "application/json; charset=utf-8");
      return new Response(errBody, { status: env.status || 400, headers });
    }

    const bytes = base64ToUint8Array(env.body_base64);
    headers.set("X-Render-Ms", elapsedMs.toFixed(2));
    headers.set("X-Output-Bytes", String(bytes.byteLength));
    return new Response(bytes, { status: env.status || 200, headers });
  }

  async function readBodyText(input, init) {
    if (init && typeof init.body === "string") return init.body;
    if (init && init.body != null) return String(init.body);
    if (input instanceof Request) return await input.clone().text();
    return "{}";
  }

  const origFetch = window.fetch.bind(window);
  window.fetch = async function (input, init) {
    const rawUrl =
      typeof input === "string" ? input : input instanceof Request ? input.url : String(input);
    let pathname = "";
    try {
      pathname = new URL(rawUrl, window.location.href).pathname;
    } catch (_) {
      return origFetch(input, init);
    }

    if (!pathname.startsWith("/api/")) {
      return origFetch(input, init);
    }

    const method = (
      (init && init.method) ||
      (input instanceof Request ? input.method : "GET")
    ).toUpperCase();

    try {
      const mod = await loadWasm();
      const t0 = performance.now();
      let rawEnv = null;

      if (pathname === "/api/presets" && method === "GET") {
        rawEnv = mod.wasm_presets();
      } else if (pathname === "/api/render" && method === "POST") {
        const body = await readBodyText(input, init);
        rawEnv = mod.wasm_render(body);
      } else if (pathname === "/api/render-upload" && method === "POST") {
        const body = await readBodyText(input, init);
        rawEnv = mod.wasm_render_upload(body);
      } else if (pathname === "/api/preview-template" && method === "POST") {
        const body = await readBodyText(input, init);
        rawEnv = mod.wasm_preview_template(body);
      } else if (pathname === "/api/extract-xml" && method === "POST") {
        const body = await readBodyText(input, init);
        rawEnv = mod.wasm_extract_xml(body);
      } else if (pathname === "/api/template-download" && method === "POST") {
        const body = await readBodyText(input, init);
        rawEnv = mod.wasm_download_template(body);
      } else if (pathname.startsWith("/api/templates/") && method === "GET") {
        const fname = decodeURIComponent(pathname.slice("/api/templates/".length));
        rawEnv = mod.wasm_get_template_file(fname);
      } else {
        return new Response(
          JSON.stringify({ error: "Endpoint tidak tersedia pada mode GitHub Pages WASM." }),
          { status: 404, headers: { "Content-Type": "application/json; charset=utf-8" } }
        );
      }

      const elapsed = performance.now() - t0;
      return envelopeToResponse(rawEnv, elapsed);
    } catch (err) {
      return new Response(
        JSON.stringify({ error: "Eksekusi WASM gagal: " + (err?.message || String(err)) }),
        { status: 500, headers: { "Content-Type": "application/json; charset=utf-8" } }
      );
    }
  };

  // Tangkap tautan unduhan statis seperti /api/templates/semua_template.zip agar berjalan via Blob WASM
  document.addEventListener("click", async (e) => {
    const anchor = e.target && e.target.closest ? e.target.closest('a[href^="/api/templates/"]') : null;
    if (!anchor) return;
    e.preventDefault();
    const href = anchor.getAttribute("href");
    const fallbackName = anchor.getAttribute("download") || href.split("/").pop() || "template.bin";
    try {
      const res = await window.fetch(href);
      if (!res.ok) return;
      const blob = await res.blob();
      const url = URL.createObjectURL(blob);
      const tmp = document.createElement("a");
      tmp.href = url;
      tmp.download = fallbackName;
      document.body.appendChild(tmp);
      tmp.click();
      tmp.remove();
      setTimeout(() => URL.revokeObjectURL(url), 1000);
    } catch (err) {
      console.error("Gagal mengunduh template via WASM:", err);
    }
  });
})();
