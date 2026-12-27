(() => {
  const i18n = {
    pt: {
      "nav.features": "Recursos",
      "nav.devices": "Dispositivos",
      "nav.install": "Instalação",

      "hero.eyebrow": "v0.2.0 · Rust + GPUI · Linux Nativo & Windows · Clean Room",
      "hero.title": "Estúdio nativo e open-source para seus periféricos.",
      "hero.lead":
        "Configurador desktop e driver CLI para <strong>Attack Shark</strong> e periféricos compatíveis, escrito em <strong>Rust + GPUI</strong>. Funciona <strong>nativamente no Linux</strong> (Wayland/X11, Vulkan, <code>hidraw</code> e PipeWire) e no Windows — 100% offline, rápido e com engenharia Clean Room.",
      "hero.download": "Baixar v0.2.0",
      "hero.github": "Código-fonte",

      "tab.dpi": "DPI & Sensor",
      "tab.r2": "Magnésio R2",
      "tab.buttons": "Botões",
      "tab.switcher": "Seletor",
      "tab.zoom": "Clique para ampliar",

      "m.ram": "RAM real no Linux (PSS; ~29 MB privada)",
      "m.size": "Pacote release Linux / Windows",
      "m.os": "Binário nativo em Rust + GPUI",
      "m.priv": "Até 8000 Hz · 100% offline",

      "feat.title": "Destaques do estúdio",
      "feat.sub": "Um único binário Rust acelerado por GPU, nativo no Linux e no Windows.",
      "feat.linuxBanner":
        "<strong>Primeira classe no Linux:</strong> executa nativamente sobre <strong>Wayland e X11</strong> com renderização GPU Vulkan via <code>gpui-ce</code>, comunica-se direto com <code>/dev/hidraw*</code> usando regras <code>udev</code> com menor privilégio (<code>uaccess</code>, sem root) e integra-se ao <strong>PipeWire</strong> para áudio — sem depender de Wine ou VM.",
      "feat.f1t": "Sensibilidade & Sensor",
      "feat.f1d":
        "Até 6 estágios de DPI (50–42.000 DPI) com edição inline, presets FPS (400/800/1600/3200), cores LED por estágio, polling de 125 a 8000 Hz, LOD, Debounce, Ripple Control, Angle Snap e Motion Sync.",
      "feat.f2t": "Botões & Macro Studio v2",
      "feat.f2d":
        "Mapeamento interativo com callouts estilo CAD, trava de segurança no clique esquerdo, Easy Aim, captura ao vivo de atalhos HID e gravação real <code>KeyDown</code>/<code>KeyUp</code> com barras de duração, JSON I/O e upload à flash.",
      "feat.f3t": "RGB em GPU, Bateria & Energia",
      "feat.f3d":
        "Prévia de iluminação acelerada por GPU a 30 fps, paleta 6×2 com cópia HEX, medidor dinâmico de bateria na barra superior e temporizadores de LED ocioso e sono profundo.",
      "feat.f4t": "Silhuetas Vetoriais & Catálogo TOML",
      "feat.f4d":
        "43 ícones SVG monocromáticos e silhuetas procedurais fiéis ao chassi real (recortes em magnésio CNC no R2/R3, curvas no R1/X11), com suporte extensível via <code>devices/*.toml</code> sem recompilar.",
      "feat.f5t": "Produtividade & Diagnóstico HID",
      "feat.f5d":
        "Perfis isolados por dispositivo (<code>M1–M5</code>), Undo/Redo (<code>Ctrl+Z</code>/<code>Ctrl+Y</code>), seletor rápido (<code>Ctrl+K</code>), interface bilíngue PT-BR/EN e modal integrado de Diagnóstico HID.",
      "feat.f6t": "CLI Completa & Engenharia Clean Room",
      "feat.f6d":
        "Subcomandos CLI com saída humana ou JSON para scripts e dotfiles, zero telemetria, 100% offline e construído exclusivamente a partir de especificações neutras de protocolo.",

      "dev.title": "Hardware suportado",
      "dev.sub": "Protocolos documentados de forma independente em <code>docs/protocols/</code>.",
      "dev.all": "Todos",
      "dev.mice": "Mouses",
      "dev.kb": "Teclados",
      "dev.audio": "Áudio",
      "dev.th1": "Dispositivo",
      "dev.th2": "Protocolo",
      "dev.th3": "Especificação",
      "dev.th4": "Status",
      "dev.s1": "Verificado (USB + 2.4G)",
      "dev.s2": "Driver implementado",
      "dev.s3": "Prévia UI",
      "dev.s4": "Nativo Linux / Win",
      "dev.audioName": "Headsets & Áudio",
      "dev.note":
        "Você pode adicionar descritores <code>.toml</code> na pasta <code>devices/</code> do usuário sem recompilar.",

      "inst.title": "Instalação & CLI",
      "inst.sub": "Baixe o binário pronto nas GitHub Releases ou compile com Rust 1.85+ (Edition 2024).",
      "inst.udev": "Permissões USB sem root (udev uaccess)",
      "inst.buildLinux": "Build nativo (Debian/Ubuntu)",
      "inst.winRel": "Release portátil (x86_64) ou build via PowerShell",

      "k.s": "Aplicar alterações na flash",
      "k.r": "Reler hardware ao vivo",
      "k.k": "Seletor de periféricos",
      "k.z": "Desfazer / Refazer",

      "foot.disclaimer":
        'OpenShark é um projeto open-source independente, sem afiliação com Attack Shark, Ajazz, VXE, PixArt, Beken, CompX ou QMK/VIA. Comunica-se diretamente via USB HID e é fornecido "COMO ESTÁ" sob a Licença MIT — use por sua conta e risco.',

      "copy.default": "Copiar",
      "copy.copied": "Copiado!"
    },
    en: {
      "nav.features": "Features",
      "nav.devices": "Devices",
      "nav.install": "Install",

      "hero.eyebrow": "v0.2.0 · Rust + GPUI · Native Linux & Windows · Clean Room",
      "hero.title": "Native open-source studio for your peripherals.",
      "hero.lead":
        "Desktop configurator and CLI driver for <strong>Attack Shark</strong> and compatible peripherals, built in <strong>Rust + GPUI</strong>. Runs <strong>natively on Linux</strong> (Wayland/X11, Vulkan, <code>hidraw</code>, PipeWire) and Windows — 100% offline, fast, and Clean Room engineered.",
      "hero.download": "Download v0.2.0",
      "hero.github": "Source code",

      "tab.dpi": "DPI & Sensor",
      "tab.r2": "Magnesium R2",
      "tab.buttons": "Buttons",
      "tab.switcher": "Switcher",
      "tab.zoom": "Click to zoom",

      "m.ram": "Real Linux RAM (PSS; ~29 MB private)",
      "m.size": "Linux / Windows release archive",
      "m.os": "Native Rust + GPUI binary",
      "m.priv": "Up to 8000 Hz · 100% offline",

      "feat.title": "Studio highlights",
      "feat.sub": "A single GPU-accelerated Rust binary, native on Linux and Windows.",
      "feat.linuxBanner":
        "<strong>First-class Linux support:</strong> runs natively on <strong>Wayland &amp; X11</strong> with Vulkan GPU rendering via <code>gpui-ce</code>, talks directly to <code>/dev/hidraw*</code> via least-privilege <code>uaccess</code> udev rules (no root), and integrates with <strong>PipeWire</strong> — no Wine or VM required.",
      "feat.f1t": "Sensitivity & Sensor",
      "feat.f1d":
        "Up to 6 DPI stages (50–42,000 DPI) with inline editing, FPS presets (400/800/1600/3200), per-stage LED colors, 125–8000 Hz polling, LOD, Debounce, Ripple Control, Angle Snap, and Motion Sync.",
      "feat.f2t": "Buttons & Macro Studio v2",
      "feat.f2d":
        "Interactive CAD-style callouts, left-click safety lock, Easy Aim, live HID shortcut capture, and real <code>KeyDown</code>/<code>KeyUp</code> recording with duration bars, JSON I/O, and flash upload.",
      "feat.f3t": "GPU RGB, Battery & Power",
      "feat.f3d":
        "Live 30 fps GPU-accelerated lighting preview, 6×2 palette with HEX copy, dynamic top-bar battery gauge, LED idle sleep, and deep sleep timers.",
      "feat.f4t": "Vector Silhouettes & TOML Catalog",
      "feat.f4d":
        "43 monochrome SVG icons and procedural chassis-accurate silhouettes (CNC magnesium cutouts on R2/R3, ergonomic contours on R1/X11), extensible via <code>devices/*.toml</code> without recompiling.",
      "feat.f5t": "Productivity & HID Diagnostics",
      "feat.f5d":
        "Per-device isolated profiles (<code>M1–M5</code>), Undo/Redo (<code>Ctrl+Z</code>/<code>Ctrl+Y</code>), quick switcher (<code>Ctrl+K</code>), bilingual PT-BR/EN UI, and built-in HID Diagnostics modal.",
      "feat.f6t": "Full CLI & Clean Room Engineering",
      "feat.f6d":
        "CLI subcommands with human or JSON output for scripts and dotfiles, zero telemetry, 100% offline, and built exclusively from neutral wire-protocol specifications.",

      "dev.title": "Supported hardware",
      "dev.sub": "Independently documented wire protocols in <code>docs/protocols/</code>.",
      "dev.all": "All",
      "dev.mice": "Mice",
      "dev.kb": "Keyboards",
      "dev.audio": "Audio",
      "dev.th1": "Device",
      "dev.th2": "Protocol",
      "dev.th3": "Spec",
      "dev.th4": "Status",
      "dev.s1": "Verified (USB + 2.4G)",
      "dev.s2": "Driver implemented",
      "dev.s3": "UI preview",
      "dev.s4": "Native Linux / Win",
      "dev.audioName": "Headsets & Audio",
      "dev.note":
        "Drop custom <code>.toml</code> descriptors into your user <code>devices/</code> directory without recompiling.",

      "inst.title": "Install & CLI",
      "inst.sub": "Download prebuilt binaries from GitHub Releases or build with Rust 1.85+ (Edition 2024).",
      "inst.udev": "Rootless USB permissions (udev uaccess)",
      "inst.buildLinux": "Native build (Debian/Ubuntu)",
      "inst.winRel": "Portable release (x86_64) or PowerShell build",

      "k.s": "Apply changes to flash",
      "k.r": "Re-read live hardware",
      "k.k": "Peripheral switcher",
      "k.z": "Undo / Redo",

      "foot.disclaimer":
        'OpenShark is an independent open-source project not affiliated with Attack Shark, Ajazz, VXE, PixArt, Beken, CompX, or QMK/VIA. It communicates directly over USB HID and is provided "AS IS" under the MIT License — use at your own risk.',

      "copy.default": "Copy",
      "copy.copied": "Copied!"
    }
  };

  let lang = "pt";

  const showcaseImg = document.getElementById("showcaseImg");
  const showcaseCaption = document.getElementById("showcaseCaption");
  const showcaseTag = document.getElementById("showcaseTag");

  function syncShowcase(tab) {
    const cap = lang === "pt" ? tab.dataset.captionPt : tab.dataset.captionEn;
    if (showcaseImg) {
      showcaseImg.src = tab.dataset.src;
      showcaseImg.alt = cap;
    }
    if (showcaseCaption) showcaseCaption.textContent = cap;
    if (showcaseTag) showcaseTag.textContent = tab.dataset.tag || "";
  }

  function setLang(next) {
    lang = i18n[next] ? next : "pt";
    document.documentElement.lang = lang === "pt" ? "pt-BR" : "en";
    localStorage.setItem("openshark-lang", lang);

    document.querySelectorAll(".lang-btn").forEach((b) => {
      b.classList.toggle("active", b.dataset.lang === lang);
    });

    const dict = i18n[lang];
    document.querySelectorAll("[data-i18n]").forEach((el) => {
      const k = el.dataset.i18n;
      if (dict[k] !== undefined) el.innerHTML = dict[k];
    });

    document.querySelectorAll(".copy-btn").forEach((btn) => {
      if (!btn.classList.contains("copied")) btn.textContent = dict["copy.default"];
    });

    const active = document.querySelector(".showcase-tab.active");
    if (active) syncShowcase(active);
  }

  document.querySelectorAll(".lang-btn").forEach((b) => {
    b.addEventListener("click", () => setLang(b.dataset.lang));
  });

  document.querySelectorAll(".showcase-tab").forEach((tab) => {
    tab.addEventListener("click", () => {
      document.querySelectorAll(".showcase-tab").forEach((t) => {
        t.classList.remove("active");
        t.setAttribute("aria-selected", "false");
      });
      tab.classList.add("active");
      tab.setAttribute("aria-selected", "true");
      syncShowcase(tab);
    });
  });

  // Lightbox
  const lightbox = document.getElementById("lightbox");
  const lightboxImg = document.getElementById("lightboxImg");
  const lightboxCaption = document.getElementById("lightboxCaption");
  const lightboxClose = document.getElementById("lightboxClose");
  const frame = document.getElementById("showcaseFrame");

  function openLightbox() {
    const active = document.querySelector(".showcase-tab.active");
    if (!active || !lightbox || !lightboxImg) return;
    const cap = lang === "pt" ? active.dataset.captionPt : active.dataset.captionEn;
    lightboxImg.src = active.dataset.src;
    lightboxImg.alt = cap;
    if (lightboxCaption) lightboxCaption.textContent = cap;
    lightbox.classList.add("open");
    document.body.style.overflow = "hidden";
  }

  function closeLightbox() {
    if (!lightbox) return;
    lightbox.classList.remove("open");
    document.body.style.overflow = "";
  }

  if (frame) {
    frame.addEventListener("click", openLightbox);
    frame.addEventListener("keydown", (e) => {
      if (e.key === "Enter" || e.key === " ") {
        e.preventDefault();
        openLightbox();
      }
    });
  }
  if (lightboxClose) lightboxClose.addEventListener("click", closeLightbox);
  if (lightbox) {
    lightbox.addEventListener("click", (e) => {
      if (e.target === lightbox) closeLightbox();
    });
  }
  document.addEventListener("keydown", (e) => {
    if (e.key === "Escape") closeLightbox();
  });

  // Device filter
  document.querySelectorAll("[data-filter]").forEach((btn) => {
    btn.addEventListener("click", () => {
      const f = btn.dataset.filter;
      document.querySelectorAll("[data-filter]").forEach((b) => b.classList.remove("active"));
      btn.classList.add("active");
      document.querySelectorAll("#deviceRows tr").forEach((row) => {
        row.classList.toggle("hidden-row", f !== "all" && row.dataset.category !== f);
      });
    });
  });

  // Install tabs
  document.querySelectorAll("[data-tab]").forEach((btn) => {
    btn.addEventListener("click", () => {
      const id = btn.dataset.tab;
      document.querySelectorAll("[data-tab]").forEach((b) => b.classList.remove("active"));
      btn.classList.add("active");
      document.querySelectorAll(".tab-panel").forEach((p) => {
        p.classList.toggle("active", p.id === `panel-${id}`);
      });
    });
  });

  // Copy buttons
  document.querySelectorAll(".copy-btn").forEach((btn) => {
    btn.addEventListener("click", async () => {
      const text = btn.dataset.copy || "";
      try {
        await navigator.clipboard.writeText(text);
      } catch {
        const ta = document.createElement("textarea");
        ta.value = text;
        document.body.appendChild(ta);
        ta.select();
        document.execCommand("copy");
        document.body.removeChild(ta);
      }
      btn.classList.add("copied");
      btn.textContent = i18n[lang]["copy.copied"];
      setTimeout(() => {
        btn.classList.remove("copied");
        btn.textContent = i18n[lang]["copy.default"];
      }, 1600);
    });
  });

  const saved = localStorage.getItem("openshark-lang");
  const prefersEn = !saved && navigator.language && !navigator.language.toLowerCase().startsWith("pt");
  setLang(saved || (prefersEn ? "en" : "pt"));
})();
