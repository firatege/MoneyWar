// Bölge haritası: veri sayfaya gömülü JSON'dan okunur (CSP: script-src 'self').
// DOM yalnız textContent ile doldurulur; innerHTML kullanılmaz. Betik yoksa
// sayfa son ayı ve işsizliği gösterir (paneller :target ile açılır).
"use strict";

(function () {
  const source = document.getElementById("harita-veri");
  if (!source) return;
  let DATA;
  try {
    DATA = JSON.parse(source.textContent);
  } catch {
    return;
  }
  if (!DATA.snapshots || !DATA.snapshots.length) return;
  document.documentElement.classList.add("js");

  const CLASSES = 5;
  const TOP_OWNERS = 5;
  const F = Object.fromEntries(DATA.facility_fields.map((name, i) => [name, i]));
  const nf = new Intl.NumberFormat("tr-TR");
  const nf1 = new Intl.NumberFormat("tr-TR", { minimumFractionDigits: 1, maximumFractionDigits: 1 });
  const nf2 = new Intl.NumberFormat("tr-TR", { minimumFractionDigits: 2, maximumFractionDigits: 2 });
  const lira = (kurus) => nf.format(Math.round(kurus / 100)) + " ₺";
  const liraKurus = (kurus) => nf2.format(kurus / 100) + " ₺";
  const pct = (bps) => nf1.format(bps / 100);
  const cover = (r) => (r.food_cover_tenths === null ? null : r.food_cover_tenths / 10);

  const METRICS = [
    { id: "population", label: "Nüfus", value: (r) => r.population, show: (v) => nf.format(Math.round(v)) },
    { id: "unemployment", label: "İşsizlik %", value: (r) => r.unemployment_bps, show: (v) => "%" + pct(v) },
    { id: "wellbeing", label: "Refah", value: (r) => r.wellbeing_bps, show: (v) => pct(v) },
    { id: "wage", label: "Ortalama maaş", value: (r) => r.average_wage, show: lira },
    { id: "food", label: "Gıda stoğu (ay)", value: cover, show: (v) => (v === null ? "–" : nf1.format(v) + " ay") },
    { id: "levels", label: "Tesis seviyesi", value: (r) => r.levels, show: (v) => nf.format(Math.round(v)) },
  ];
  const DEFAULT_METRIC = 1;

  const $ = (id) => document.getElementById(id);
  const el = (tag, cls, text) => {
    const node = document.createElement(tag);
    if (cls) node.className = cls;
    if (text !== undefined) node.textContent = text;
    return node;
  };
  const index = Object.fromEntries(DATA.regions.map((r, i) => [r.id, i]));
  const kindName = (k, field) => (DATA.kinds[k] ? DATA.kinds[k][field] : "?");

  const state = { at: DATA.snapshots.length - 1, metric: METRICS[DEFAULT_METRIC], region: null };

  // Renk sınıfları bütün aylardaki değerlerden, eşit sayılı (beşte birlik):
  // kaydırırken lejant sabit kalır. Aynı sınır bir kez sayılır; sınıf azsa
  // renkler uçlara yayılır (harita sayfasının Rust tarafıyla aynı kural).
  function breaks(metric) {
    const all = [];
    for (const snap of DATA.snapshots) {
      for (const r of snap) {
        const v = metric.value(r);
        if (v !== null) all.push(v);
      }
    }
    all.sort((x, y) => x - y);
    if (!all.length) return { lo: 0, hi: 0, cuts: [] };
    const lo = all[0];
    const cuts = [];
    for (let k = 1; k < CLASSES; k++) {
      const b = all[Math.floor((k * all.length) / CLASSES)];
      if (b > lo && cuts[cuts.length - 1] !== b) cuts.push(b);
    }
    return { lo, hi: all[all.length - 1], cuts };
  }
  const colour = (at, b) => (b.cuts.length ? Math.floor((at * (CLASSES - 1) + Math.floor(b.cuts.length / 2)) / b.cuts.length) : 0);
  const classOf = (v, b) => (v === null ? 0 : colour(b.cuts.filter((c) => v >= c).length, b));
  const snapshot = () => DATA.snapshots[state.at];
  const month = () => DATA.months[state.at];

  function buildControls() {
    const box = $("metric-options");
    METRICS.forEach((m, i) => {
      const label = el("label");
      const input = el("input");
      input.type = "radio"; input.name = "metric"; input.value = m.id; input.checked = i === DEFAULT_METRIC;
      input.addEventListener("change", () => { state.metric = m; render(); });
      label.append(input, document.createTextNode(m.label));
      box.append(label);
    });
    const slider = $("month");
    slider.max = String(DATA.snapshots.length - 1);
    slider.value = String(state.at);
    slider.setAttribute("aria-valuetext", "Ay " + month());
    slider.addEventListener("input", () => {
      state.at = Number(slider.value);
      slider.setAttribute("aria-valuetext", "Ay " + month());
      render();
    });
    $("controls").hidden = false;
  }

  function renderMap(b) {
    const now = snapshot();
    document.querySelectorAll(".atlas .region").forEach((a) => {
      const id = a.dataset.region;
      const r = now[index[id]];
      if (!r) return;
      const v = state.metric.value(r);
      a.dataset.class = String(classOf(v, b));
      a.setAttribute("aria-label", DATA.regions[index[id]].name + ": " + state.metric.label + " " + state.metric.show(v));
      const selected = id === state.region;
      if (selected) a.setAttribute("aria-current", "true"); else a.removeAttribute("aria-current");
    });
    document.querySelectorAll(".atlas .labels text").forEach((t) => {
      t.classList.toggle("is-selected", t.dataset.region === state.region);
    });
    // Seçim çizgisi ayrı bir kopya: bölgeleri yeniden sıralamak sekme sırasını bozardı.
    let overlay = document.querySelector(".atlas .selection");
    if (!overlay) {
      overlay = document.createElementNS("http://www.w3.org/2000/svg", "path");
      overlay.setAttribute("class", "selection");
      overlay.setAttribute("aria-hidden", "true");
      document.querySelector(".atlas .coast").after(overlay);
    }
    const sel = state.region && document.querySelector('.atlas .region[data-region="' + state.region + '"] path');
    overlay.setAttribute("d", sel ? sel.getAttribute("d") : "");
  }

  function renderLegend(b) {
    $("legend-title").textContent = state.metric.label;
    const list = $("legend");
    list.replaceChildren();
    const lows = [b.lo, ...b.cuts];
    const highs = [...b.cuts, b.hi];
    lows.forEach((low, i) => {
      const li = el("li");
      const sw = el("span", "sw");
      sw.dataset.class = String(colour(i, b));
      li.append(sw, el("span", "sr", state.metric.show(low) + " – " + state.metric.show(highs[i])));
      list.append(li);
    });
    $("legend-min").textContent = state.metric.show(b.lo);
    $("legend-max").textContent = state.metric.show(b.hi);
  }

  function figure(dl, label, value, extra, lead) {
    const wrap = el("div", lead ? "lead" : "");
    const dd = el("dd", "", value);
    if (extra) { dd.append(" "); dd.append(el("small", "", extra)); }
    wrap.append(el("dt", "", label), dd);
    dl.append(wrap);
  }

  function flowList(items, total) {
    const ul = el("ul");
    if (!items.length) { ul.append(el("li", "none", "yok")); return ul; }
    for (const t of items) {
      const li = el("li", "", nf.format(t.units) + " ");
      const partner = t.partner === undefined ? "" : " · " + (DATA.partners[t.partner] || "?");
      li.append(el("span", "", kindName(t.good, "good") + partner));
      ul.append(li);
    }
    ul.append(el("li", "total", "toplam " + nf.format(total)));
    return ul;
  }

  function plantsTable(r, name) {
    const scroll = el("div", "scroll");
    scroll.tabIndex = 0;
    scroll.setAttribute("role", "region");
    scroll.setAttribute("aria-label", name + ": tesisler");
    const table = el("table", "plants");
    const head = el("tr");
    for (const h of ["Tesis", "Seviye", "Çalışan / iş", "Pazar fiyatı", "Baz", "Kâr (ay)"]) {
      const th = el("th", "", h);
      th.scope = "col";
      head.append(th);
    }
    const thead = el("thead");
    thead.append(head);
    const tbody = el("tbody");
    for (const f of r.facilities) {
      const tr = el("tr");
      const levels = f[F.levels];
      const profit = f[F.profit];
      const lv = el("td", "", nf.format(levels));
      tr.append(
        el("td", "", kindName(f[F.kind], "facility")),
        lv,
        el("td", "", nf.format(f[F.staff]) + " / " + nf.format(f[F.jobs])),
        el("td", "", liraKurus(f[F.price])),
        // Eski kayıtta baz alanı yok; pazar fiyatı kuralı yoksa 0.
        el("td", "", f[F.base] ? liraKurus(f[F.base]) : "–"),
        el("td", profit < 0 ? "neg" : "", (profit < 0 ? "−" : "") + lira(Math.abs(profit))),
      );
      tbody.append(tr);
    }
    table.append(thead, tbody);
    scroll.append(table);
    return scroll;
  }

  function ownerList(r) {
    const ol = el("ol", "owners");
    // En büyük beş; devletin seviyesi varsa ilk beşe girmese de sona eklenir
    // (page.rs `shown_owners` ile aynı).
    const owners = r.owners.slice(0, TOP_OWNERS);
    if (!owners.some((o) => o.public)) {
      const publicOwner = r.owners.slice(TOP_OWNERS).find((o) => o.public);
      if (publicOwner) owners.push(publicOwner);
    }
    const top = owners.length ? Math.max(1, owners[0].levels) : 1;
    for (const o of owners) {
      const who = o.public ? "Devlet" : o.firm === null ? "Bağımsız" : DATA.firms[o.firm] || "?";
      const li = el("li");
      const bar = el("span", "bar");
      bar.style.width = Math.max(4, Math.floor((100 * o.levels) / top)) + "%";
      bar.setAttribute("aria-hidden", "true");
      const track = el("span", "track");
      track.append(bar);
      li.append(el("span", "", who), track, el("span", "n", o.levels + " sv."));
      ol.append(li);
    }
    return ol;
  }

  function renderPanel(b) {
    const body = $("panel-body");
    if (!state.region) { body.hidden = true; $("panel-hint").hidden = false; return; }
    const i = index[state.region];
    const info = DATA.regions[i];
    const r = snapshot()[i];
    $("panel-hint").hidden = true;
    body.hidden = false;
    body.replaceChildren();

    const title = el("h2");
    const chip = el("span", "chip");
    chip.dataset.class = String(classOf(state.metric.value(r), b));
    chip.setAttribute("aria-hidden", "true");
    title.append(chip, document.createTextNode(info.name));

    const dl = el("dl", "figures");
    const food = cover(r);
    figure(dl, "Nüfus", nf.format(r.population), "kişi", true);
    figure(dl, "İşsizlik", "%" + pct(r.unemployment_bps));
    figure(dl, "Refah (0–100)", pct(r.wellbeing_bps));
    figure(dl, "Ortalama maaş", lira(r.average_wage));
    figure(dl, "Sepet", lira(r.basket));
    figure(dl, "Gıda stoğu", nf.format(r.food_stock), food === null ? "–" : nf1.format(food) + " ay");
    const bought = r.bought || 0, extra = r.extra_bought || 0;
    if (r.population > 0 && r.bought !== undefined) {
      figure(dl, "Kişi başı tüketim", nf1.format((bought + extra) / r.population), "birim / ay");
    }
    figure(dl, "Ek tüketim", nf.format(extra), "birim, " + lira(r.extra_spent || 0));
    figure(dl, "Tesis seviyesi", nf.format(r.levels));

    const trade = el("dl", "trade");
    for (const [label, items, total] of [
      ["Başka bölgelere", r.exported, r.exported_total],
      ["Yurt dışına", r.abroad, r.abroad_total],
      ["İthalat", r.imported, r.imported_total],
    ]) {
      const row = el("div");
      const dd = el("dd");
      dd.append(flowList(items, total));
      row.append(el("dt", "", label), dd);
      trade.append(row);
    }

    const events = el("p", "events");
    const link = el("a", "", "Bu bölgenin olayları (oyun kaydı)");
    link.href = "/sirketler/kayit.html?region=" + encodeURIComponent(String(info.number));
    events.append(link);

    body.append(
      title,
      el("p", "panel-month", "Ay " + month()),
      dl,
      el("h3", "", "Tesisler"),
      plantsTable(r, info.name),
      el("h3", "", "En büyük sahipler"),
      ownerList(r),
      el("h3", "", "Ticaret (ay, birim)"),
      trade,
      events,
    );
  }

  function renderRanking(b) {
    const now = snapshot();
    const list = $("rank");
    list.replaceChildren();
    const rows = DATA.regions
      .map((info, i) => ({ id: info.id, name: info.name, v: state.metric.value(now[i]) }))
      .sort((x, y) => (y.v === null ? -Infinity : y.v) - (x.v === null ? -Infinity : x.v));
    rows.forEach((row, i) => {
      const li = el("li");
      const btn = el("button");
      btn.type = "button";
      btn.dataset.class = String(classOf(row.v, b));
      btn.setAttribute("aria-pressed", String(row.id === state.region));
      btn.append(el("span", "pos", String(i + 1)), el("span", "", row.name), el("span", "val", state.metric.show(row.v)));
      btn.addEventListener("click", () => select(row.id, true));
      li.append(btn);
      list.append(li);
    });
  }

  function render() {
    const b = breaks(state.metric);
    $("month-label").textContent = "Ay " + month();
    $("month-value").textContent = String(month());
    renderMap(b);
    renderLegend(b);
    renderPanel(b);
    renderRanking(b);
  }

  function select(id, focusPanel) {
    if (index[id] === undefined) return;
    state.region = id;
    if (location.hash !== "#bolge-" + id) history.replaceState(null, "", "#bolge-" + id);
    render();
    if (focusPanel && window.matchMedia("(max-width: 999px)").matches) {
      const reduce = window.matchMedia("(prefers-reduced-motion: reduce)").matches;
      $("panel").scrollIntoView({ behavior: reduce ? "auto" : "smooth", block: "start" });
    }
  }

  function fromHash() {
    const m = /^#bolge-([a-z_]+)$/.exec(location.hash);
    if (m) select(m[1], false);
  }

  buildControls();

  // Odak halkası da üstte ayrı bir kopya; yoksa komşu bölgeler yarısını örter.
  const ring = document.createElementNS("http://www.w3.org/2000/svg", "path");
  ring.setAttribute("class", "focus-ring");
  ring.setAttribute("aria-hidden", "true");
  document.querySelector(".atlas .labels").before(ring);
  document.querySelectorAll(".atlas .region").forEach((a) => {
    a.addEventListener("focus", () => {
      ring.setAttribute("d", a.matches(":focus-visible") ? a.querySelector("path").getAttribute("d") : "");
    });
    a.addEventListener("blur", () => ring.setAttribute("d", ""));
    a.addEventListener("click", (e) => { e.preventDefault(); select(a.dataset.region, true); });
    a.addEventListener("keydown", (e) => {
      if (e.key === " ") { e.preventDefault(); select(a.dataset.region, true); }
    });
  });
  window.addEventListener("hashchange", fromHash);
  render();
  fromHash();
})();
