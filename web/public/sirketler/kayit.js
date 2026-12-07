// Oyun kaydı görüntüleyicisi: /api/companies/* uç noktalarını okur.
// Sayfaya yazılan her değer textContent ya da option.text/value ile girer;
// innerHTML kullanılmaz. Süzgeçler adres çubuğunda tutulur (paylaşılabilir).
"use strict";

(() => {
  const API = "/api/companies";
  const PAGE = 100;

  const KIND_LABELS = {
    "firm.purchase": "firma alımı",
    "firm.build": "firma kuruluşu",
    "firm.grant_return": "hibe iadesi",
    "firm.dividend": "firma kâr payı",
    "firm.to_owner": "sahibe ödeme",
    "firm.loss_share": "zarar payı",
    "firm.bankrupt": "iflas",
    "firm.auction": "iflas açık artırması",
    "firm.founded": "yeni firma",
    "firm.loan": "devlet kredisi",
    "firm.missed_payment": "geciken taksit",
    "firm.default": "kredi temerrüdü",
    "firm.venture": "girişim",
    "firm.venture_done": "girişim bitti",
    "firm.venture_cancelled": "girişim iptal",
    "firm.arrear": "zarar payı gecikmesi",
    "facility.level_removed": "seviye kaldırıldı",
    "facility.refound": "yeniden kuruluş",
    "facility.founded": "tesis kuruldu",
    "facility.grow": "büyüme",
    "facility.decision": "kadro kararı",
    "facility.input_limited": "girdi yetmedi",
    "facility.idle": "boşta",
    "facility.close": "kapandı",
    "facility.hire": "işe alım",
    "facility.fire": "işten çıkarma",
    "facility.stop": "durdu",
    "facility.pay_raise": "maaş artışı",
    "facility.pay_cut": "maaş indirimi",
    "facility.pay_restore": "maaş geri",
    "facility.price": "fiyat değişti",
    "market.price": "pazar fiyatı değişti",
    "facility.shortage": "mal yetmedi",
    "facility.shrink": "küçülme",
    "facility.scrap": "söküldü",
    "facility.dividend": "tesis kâr payı",
    "facility.dividend_withheld": "kâr payı tutuldu",
    "trade.shipment": "bölgeler arası gönderi",
    "foreign.import": "dış alım",
    "foreign.export": "dış satım",
    "state.treasury": "hazine",
    "state.tax": "kâr payı vergisi",
    "state.tariff": "gümrük değişti",
    "state.spend": "eğitim harcaması",
    "state.school": "okul açıldı",
    "state.premium": "ihracat primi",
    "state.buy": "devlet alımı",
    "state.tender": "devlet ihalesi",
    "state.build": "kamu tesisi kuruldu",
    "state.sell": "özelleştirme",
    "state.plant_income": "kamu tesisi kâr payı",
    "world.drought": "kuraklık",
    "world.bumper": "bereketli yıl",
    "world.foreign_shock": "dış fiyat şoku",
  };
  const ACTOR_LABELS = {
    firm: "firma",
    independent: "bağımsız",
    state: "devlet",
    facility: "tesis",
    world: "dünya",
  };
  const RECORDER = {
    disabled: "Bu sunucuda oyun kaydı kapalı.",
    waiting: "Kayıt sırası bekleniyor.",
    recording: "Oyunlar kaydediliyor",
    ready: "Kayıt hazır.",
    failed: "Kayıt yapılamadı; sunucu log'una bakın.",
  };

  const $ = (id) => document.getElementById(id);
  const number = new Intl.NumberFormat("tr-TR");
  const state = { offset: 0, total: 0 };
  let statusLine = "";

  function cell(row, value, text) {
    const td = document.createElement("td");
    if (text) td.className = "t";
    if (value === null || value === undefined || value === "") {
      td.textContent = "–";
    } else if (typeof value === "number") {
      td.textContent = number.format(value);
    } else {
      td.textContent = String(value);
    }
    row.appendChild(td);
  }

  function option(select, value, text) {
    const o = document.createElement("option");
    o.value = String(value);
    o.text = text;
    select.appendChild(o);
  }

  function resetSelect(select, allText) {
    select.replaceChildren();
    if (allText) option(select, "", allText);
  }

  function setStatus(text, isError) {
    const s = $("status");
    s.textContent = text;
    s.classList.toggle("error", Boolean(isError));
  }

  async function getJson(path, params) {
    const query = new URLSearchParams();
    for (const [k, v] of Object.entries(params || {})) {
      if (v !== "" && v !== null && v !== undefined) query.set(k, String(v));
    }
    const url = query.toString() ? `${API}/${path}?${query}` : `${API}/${path}`;
    const response = await fetch(url, { headers: { Accept: "application/json" } });
    let body = null;
    try {
      body = await response.json();
    } catch {
      body = null;
    }
    if (!response.ok) {
      const message = body && typeof body.error === "string" ? body.error : `HTTP ${response.status}`;
      throw new Error(message);
    }
    return body;
  }

  function filters() {
    return {
      game: $("game").value,
      kind: $("kind").value,
      region: $("region").value,
      actor: $("actor").value,
      type: $("type").value,
      from: $("from").value.trim(),
      to: $("to").value.trim(),
    };
  }

  function saveToUrl(f) {
    const query = new URLSearchParams();
    for (const [k, v] of Object.entries(f)) if (v) query.set(k, v);
    if (state.offset) query.set("offset", String(state.offset));
    const search = query.toString();
    history.replaceState(null, "", search ? `?${search}` : location.pathname);
  }

  function restoreFromUrl() {
    const query = new URLSearchParams(location.search);
    for (const id of ["kind", "region", "actor", "type", "from", "to"]) {
      const v = query.get(id);
      if (v === null) continue;
      const el = $(id);
      if (el.tagName === "SELECT" && ![...el.options].some((o) => o.value === v)) continue;
      el.value = v;
    }
    const offset = Number.parseInt(query.get("offset") || "0", 10);
    state.offset = Number.isFinite(offset) && offset > 0 ? offset - (offset % PAGE) : 0;
  }

  function fillSummary(summary) {
    resetSelect($("kind"), "Hepsi");
    for (const k of summary.event_kinds) {
      const label = KIND_LABELS[k.kind] || k.kind;
      option($("kind"), k.kind, `${label} (${number.format(k.count)})`);
    }
    resetSelect($("region"), "Hepsi");
    summary.regions.forEach((name, i) => option($("region"), i, name));
    resetSelect($("actor"), "Hepsi");
    for (const a of ["firm", "independent", "state", "facility", "world"]) option($("actor"), a, ACTOR_LABELS[a]);
    for (const id of summary.firms) option($("actor"), `firm:${id}`, `firma ${id}`);
    resetSelect($("type"), "Hepsi");
    for (const k of summary.kinds) option($("type"), k.number, `${k.facility} (${k.good})`);
  }

  function actorText(e) {
    const label = ACTOR_LABELS[e.actor] || e.actor;
    return e.actor_id === null || e.actor_id === undefined ? label : `${label} ${e.actor_id}`;
  }

  function otherEnd(e) {
    if (e.partner && e.other_region) return `${e.partner} / ${e.other_region}`;
    return e.partner || e.other_region;
  }

  function reasonText(e) {
    if (e.previous && e.reason) return `${e.previous} → ${e.reason}`;
    if (e.previous) return `${e.previous} →`;
    return e.reason;
  }

  function renderEvents(body) {
    const tbody = $("events");
    tbody.replaceChildren();
    for (const e of body.events) {
      const tr = document.createElement("tr");
      cell(tr, e.month);
      cell(tr, e.seq);
      cell(tr, KIND_LABELS[e.kind] || e.kind, true);
      cell(tr, actorText(e), true);
      cell(tr, e.region, true);
      cell(tr, otherEnd(e), true);
      cell(tr, e.facility, true);
      cell(tr, e.good, true);
      cell(tr, reasonText(e), true);
      for (const v of [e.amount, e.units, e.price, e.extra, e.before, e.after]) cell(tr, v);
      tbody.appendChild(tr);
    }
    state.total = body.total;
    const first = body.events.length ? state.offset + 1 : 0;
    const last = state.offset + body.events.length;
    $("range").textContent = `${number.format(body.total)} olaydan ${number.format(first)}–${number.format(last)}`;
    $("prev").disabled = state.offset === 0;
    $("next").disabled = last >= body.total;
  }

  function renderFacility(body) {
    const tbody = $("facility");
    tbody.replaceChildren();
    for (const r of body.rows) {
      const tr = document.createElement("tr");
      for (const key of ["month", "levels", "independent", "places", "jobs", "staff", "wage", "premium_bps", "price", "stock", "produced", "sold", "sales", "profit", "payout", "cash"]) {
        cell(tr, r[key]);
      }
      cell(tr, r.decision, true);
      cell(tr, r.pay_decision, true);
      tbody.appendChild(tr);
    }
    $("facility-note").textContent = body.rows.length
      ? `${body.region}, ${$("type").selectedOptions[0].text}: ${number.format(body.rows.length)} ay.`
      : "Bu bölgede bu tesis yok.";
  }

  async function loadEvents() {
    const f = filters();
    saveToUrl(f);
    try {
      renderEvents(await getJson("events", { ...f, limit: PAGE, offset: state.offset }));
      setStatus(statusLine);
    } catch (error) {
      $("events").replaceChildren();
      $("range").textContent = "";
      setStatus(`Olaylar okunamadı: ${error.message}`, true);
    }
    const tbody = $("facility");
    if (!f.region || !f.type) {
      tbody.replaceChildren();
      $("facility-note").textContent = "Tesis geçmişi için bir bölge ve bir tesis türü seç.";
      return;
    }
    try {
      renderFacility(await getJson("facility", { game: f.game, region: f.region, type: f.type, from: f.from, to: f.to }));
    } catch (error) {
      tbody.replaceChildren();
      $("facility-note").textContent = `Tesis geçmişi okunamadı: ${error.message}`;
    }
  }

  async function loadGame() {
    const summary = await getJson("summary", { game: $("game").value });
    fillSummary(summary);
  }

  function describeGame(g) {
    const mark = g.status === "done" ? "" : ` [${g.status}]`;
    return `${g.game}: ${g.world} · ${g.months} ay · v${g.app_version} · ${number.format(g.events)} olay${mark}`;
  }

  async function start() {
    let list;
    try {
      list = await getJson("games");
    } catch (error) {
      setStatus(`Oyun listesi okunamadı: ${error.message}`, true);
      return;
    }
    const r = list.recorder || {};
    statusLine = RECORDER[r.state] || "";
    if (r.state === "recording") statusLine += ` (${number.format(r.months || 0)} ay yazıldı).`;
    const done = list.games.filter((g) => g.status === "done");
    resetSelect($("game"));
    for (const g of done.slice().reverse()) option($("game"), g.game, describeGame(g));
    if (!done.length) {
      setStatus(`${statusLine} Henüz bitmiş oyun yok; birkaç dakika sonra sayfayı yenile.`.trim());
      for (const id of ["prev", "next"]) $(id).disabled = true;
      return;
    }
    const wanted = new URLSearchParams(location.search).get("game");
    if (wanted && done.some((g) => String(g.game) === wanted)) $("game").value = wanted;
    setStatus(statusLine);
    try {
      await loadGame();
      restoreFromUrl();
      await loadEvents();
    } catch (error) {
      setStatus(`Oyun okunamadı: ${error.message}`, true);
    }
  }

  $("filters").addEventListener("submit", (event) => {
    event.preventDefault();
    state.offset = 0;
    loadEvents();
  });
  $("clear").addEventListener("click", () => {
    const game = $("game").value;
    setTimeout(() => {
      $("game").value = game;
      state.offset = 0;
      loadEvents();
    }, 0);
  });
  $("game").addEventListener("change", async () => {
    state.offset = 0;
    try {
      await loadGame();
      await loadEvents();
    } catch (error) {
      setStatus(`Oyun okunamadı: ${error.message}`, true);
    }
  });
  $("prev").addEventListener("click", () => {
    state.offset = Math.max(0, state.offset - PAGE);
    loadEvents();
  });
  $("next").addEventListener("click", () => {
    if (state.offset + PAGE < state.total) state.offset += PAGE;
    loadEvents();
  });

  start();
})();
