const { invoke } = window.__TAURI__.core;
const { listen } = window.__TAURI__.event;

async function call(cmd, args) {
  try {
    return await invoke(cmd, args);
  } catch (err) {
    throw String(err);
  }
}

const $ = (id) => document.getElementById(id);
const el = {
  empty: $("empty"),
  main: $("main"),
  sources: $("sources"),
  status: $("fileStatus"),
  ta: $("queryText"),
  queryBtn: $("queryBtn"),
  clearBtn: $("clearBtn"),
  summary: $("summary"),
  rows: $("rows"),
  elapsed: $("elapsed"),
  copyBtn: $("copyBtn"),
  copySeg: $("copySeg"),
  copyPreview: $("copyPreview"),
  copyMeta: $("copyMeta"),
  copyToggle: $("copyToggle"),
  historyBtn: $("historyBtn"),
  drawer: $("drawer"),
  scrim: $("scrim"),
  historyList: $("historyList"),
  clearHistory: $("clearHistory"),
  closeDrawer: $("closeDrawer"),
  toast: $("toast"),
  dropOverlay: $("dropOverlay"),
  emptyTitle: $("emptyTitle"),
  emptyLead: $("emptyLead"),
  fileList: $("fileList"),
  tabs: $("tabs"),
  queryTab: $("queryTab"),
  prompt: $("prompt"),
  about: $("about"),
  promptText: $("promptText"),
  promptTodoHint: $("promptTodoHint"),
  aboutBody: $("aboutBody"),
  aboutProducts: $("aboutProducts"),
  copyPrompt: $("copyPrompt"),
  copyHint: $("copyHint"),
  startBtn: $("startBtn"),
  histBanner: $("histBanner"),
  histText: $("histText"),
  histRequery: $("histRequery"),
  histExit: $("histExit"),
};

// ⌥⌘I 打开 WebView 开发者工具，方便核对 DOM / 样式，也方便验证没有网络请求
document.addEventListener("keydown", (e) => {
  if (e.altKey && e.metaKey && e.key.toLowerCase() === "i") {
    e.preventDefault();
    call("open_devtools").catch(() => {});
  }
});

// 启动页的官方说明链接（只允许打开白名单域名）
document.addEventListener("click", (e) => {
  const link = e.target.closest("[data-url]");
  if (!link) return;
  e.preventDefault();
  call("open_url", { url: link.dataset.url }).catch(() => toast("链接打开失败"));
});

/* 引导高亮：左侧没内容、右侧也还没结果时，把注意力引到粘贴框 */
function updateInputHint() {
  const empty = el.ta.value.trim().length === 0;
  const noResult = !state.report;
  document.querySelector(".input-card").classList.toggle("needs-input", empty && noResult);
}


setTimeout(() => {
  const probe = document.getElementById("perf");
  if (!probe) return;
  const reads = [];
  for (const label of ["2000汉字", "2000汉字+emoji"]) {
    const s = label.includes("emoji")
      ? "基因位点检测结果与解读✅🟡🔴🥇".repeat(140)
      : "测".repeat(2000);
    const t0 = performance.now();
    el.ta.value = s;
    void el.ta.offsetHeight;          // 强制同步布局
    const t1 = performance.now();
    el.ta.value = "";
    void el.ta.offsetHeight;
    reads.push(`${label}:${(t1 - t0).toFixed(0)}ms`);
  }
  probe.textContent = "LAYOUT " + reads.join(" | ") + ` | 当前值长度=${el.ta.value.length}`;
}, 2500);
// ---- 探针结束 ----
el.ta.addEventListener("input", updateInputHint);

const state = { asa: null, imp: null, report: null, history: [], copyFmt: "ai", viewing: null, view: "home" };

const esc = (s) =>
  String(s).replace(/[&<>"']/g, (c) => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;", "'": "&#39;" }[c]));
const fmt = (n) => Number(n).toLocaleString("zh-CN");

let toastTimer;
function toast(msg) {
  el.toast.textContent = msg;
  el.toast.classList.add("show");
  clearTimeout(toastTimer);
  toastTimer = setTimeout(() => el.toast.classList.remove("show"), 2200);
}

/* ------------------------------------------------------------ 文件区 */

function renderSources() {
  const hasAny = state.asa || state.imp;
  el.queryTab.hidden = !hasAny;
  renderEmpty();
  // 文件状态变了以后只做「该进工作区 / 该退回首页」的判断，
  // 其余页面（提示词、关于）不打断
  if (hasAny && state.view === "home") setView("main");
  else if (!hasAny && state.view === "main") setView("home");

  const loaded = [state.asa, state.imp].filter(Boolean).length;
  el.status.textContent = loaded === 0 ? "未导入文件" : loaded === 2 ? "两份文件已就绪" : "仅导入 1 份文件";
  el.status.classList.toggle("ok", loaded === 2);

  const kinds = [
    { kind: "asa", meta: state.asa, code: "ASA", label: "芯片实测", cls: "asa" },
    { kind: "imp", meta: state.imp, code: "IMP", label: "推算填充", cls: "imp" },
  ];

  el.sources.innerHTML = kinds
    .map(({ kind, meta, code, label, cls }) => {
      if (!meta) {
        return `<button class="source placeholder" data-slot="${kind}">＋ 选择 ${code} · ${label} 文件</button>`;
      }
      return `<div class="source ${cls}">
        <span class="dot"></span>
        <div class="meta">
          <span class="title"><span class="code">${code}</span>${label}<span class="count">${fmt(meta.entries)} 位点</span></span>
          <span class="file" title="${esc(meta.path)}">${esc(meta.name)}</span>
        </div>
        <button class="remove" data-remove="${kind}" title="移除">
          <svg viewBox="0 0 24 24"><path d="M6 6l12 12M18 6L6 18"/></svg>
        </button>
      </div>`;
    })
    .join("");

  renderEmpty();
}

/* 首页按当前状态渲染：文件区是一张三行列表，不再并排两张卡片 */
function renderEmpty() {
  const has = { asa: !!state.asa, imp: !!state.imp };
  const count = (has.asa ? 1 : 0) + (has.imp ? 1 : 0);

  if (count === 2) {
    el.emptyTitle.textContent = "两份文件都已就绪";
    el.emptyLead.innerHTML = "直接去粘贴、查询即可；要换文件就点下面任意一行重新选择。";
  } else if (count === 1) {
    el.emptyTitle.textContent = "还差一份文件";
    el.emptyLead.innerHTML = `已经有${has.asa ? "芯片实测" : "推算填充"}，再补上${has.asa ? "推算填充" : "芯片实测"}就能覆盖全部位点。`;
  } else {
    el.emptyTitle.textContent = "把两份检测文件放进来";
    el.emptyLead.innerHTML =
      "不用自己解压，<code>.txt</code> / <code>.txt.gz</code> / <code>.zip</code> 都能直接读。拖到窗口里，或者点击下面的行选择。";
  }

  const rows = [
    { kind: "asa", meta: state.asa, code: "ASA", label: "芯片实测", cls: "asa" },
    { kind: "imp", meta: state.imp, code: "IMP", label: "推算填充", cls: "imp" },
  ];

  el.fileList.innerHTML = rows
    .map(({ kind, meta, code, label, cls }) => {
      if (!meta) {
        return `<button class="file-row is-empty" data-slot="${kind}">
          <span class="fcode">＋</span>
          <span class="row-kind">${code} · ${label}</span>
          <span class="row-hint">点击选择文件</span>
        </button>`;
      }
      return `<button class="file-row" data-slot="${kind}">
        <span class="fcode ${cls}">${code}</span>
        <span class="row-kind">${label}</span>
        <span class="row-file" title="${esc(meta.path)}">${esc(meta.name)}</span>
        <span class="row-count">${fmt(meta.entries)} 位点</span>
      </button>`;
    })
    .join("");

  el.startBtn.hidden = count === 0;
}

/* 四个视图：首页 / 提示词 / 关于 / 查询工作区 */
const VIEWS = ["home", "prompt", "about", "main"];

function setView(view, opts = {}) {
  if (!VIEWS.includes(view)) view = "home";
  state.view = view;

  const nodes = { home: el.empty, prompt: el.prompt, about: el.about, main: el.main };
  for (const name of VIEWS) {
    const node = nodes[name];
    if (node) node.hidden = name !== view;
  }
  if (view === "home") renderEmpty();
  if (view === "main") updateInputHint();

  // 首页本身是 Tab，其余三页共用同一个 Tab 组
  el.tabs.querySelectorAll(".tab").forEach((b) => {
    b.classList.toggle("is-on", b.dataset.view === view);
  });
  const page = nodes[view];
  if (page && page.scrollTop) page.scrollTop = 0;
}

el.tabs.addEventListener("click", (e) => {
  const btn = e.target.closest("[data-view]");
  if (btn) setView(btn.dataset.view);
});

document.addEventListener("click", (e) => {
  const go = e.target.closest("[data-goto]");
  if (!go) return;
  e.preventDefault();
  const target = go.dataset.goto;
  if (target === "main" && !(state.asa || state.imp)) {
    toast("先把两份位点文件导进来");
    setView("home");
    return;
  }
  setView(target);
});

/* 关于页正文来自 ui/pages/about.md。
   只认四种结构：# 标题 / 普通段落 / :::figure 块 / :::key 块，行内支持 **加粗**。
   不做完整的 Markdown 解析——目的只是让改文案不必碰 HTML 标签。 */






function renderProducts() {
  const list = (APP_CONFIG.products || []).filter((p) => p && p.name);
  const box = el.aboutProducts;
  if (!box) return;
  if (!list.length) {
    box.hidden = true;
    return;
  }
  box.hidden = false;
  box.innerHTML =
    `<div class="products-head">其他作品</div>` +
    list
      .map(
        (p) =>
          `<button class="product" type="button" data-url="${esc(p.url || "")}"` +
          ` aria-label="${esc(p.name)}，在新窗口打开">` +
          `<span class="product-name">${esc(p.name)}</span>` +
          `<span class="product-desc">${esc(p.desc || "")}</span>` +
          `<span class="product-arrow">→</span></button>`
      )
      .join("");
}



(async function loadAbout() {
  try {
    const res = await fetch("pages/about.md", { cache: "no-store" });
    if (!res.ok) throw new Error(`HTTP ${res.status}`);
    const md = await res.text();
    if (!md.trim()) throw new Error("文档是空的");
    el.aboutBody.innerHTML = AboutMd.render(md);
  } catch (err) {
    el.aboutBody.innerHTML =
      `<p class="about-lead">读取 pages/about.md 失败（${esc(err.message)}）。` +
      `请确认文件存在，重新构建后再试。</p>`;
  }
})();

/* 把待用户改写的段落包一层高亮。
   注意：只插 <span>、不加任何字符，textContent 拼出来和原文一致，
   复制出去的仍是干净文本。 */
const PROMPT_TODO_HEAD = "【我想从哪个问题开始】";
function renderPromptBody(text) {
  const start = text.indexOf(PROMPT_TODO_HEAD);
  if (start < 0) {
    el.promptText.textContent = text;
    el.promptTodoHint.hidden = true;
    return;
  }
  const rest = text.slice(start + PROMPT_TODO_HEAD.length);
  const next = rest.search(/\n【/);          // 下一个段落标题
  const end = next < 0 ? text.length : start + PROMPT_TODO_HEAD.length + next;
  const esc = (v) => v.replace(/[&<>]/g, (c) => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;" }[c]));
  el.promptText.innerHTML =
    esc(text.slice(0, start)) +
    `<span class="prompt-todo">${esc(text.slice(start, end))}</span>` +
    esc(text.slice(end));
  el.promptTodoHint.hidden = false;
}

/* 提示词正文来自 ui/prompts/initial-prompt.md，改文案不用碰代码 */
(async function loadPrompt() {
  try {
    const res = await fetch("prompts/initial-prompt.md", { cache: "no-store" });
    if (!res.ok) throw new Error(`HTTP ${res.status}`);
    const text = await res.text();
    if (!text.trim()) throw new Error("文档是空的");
    renderPromptBody(text.trimEnd());
    el.copyPrompt.disabled = false;
  } catch (err) {
    el.promptText.textContent =
      `读取 prompts/initial-prompt.md 失败（${err.message}）。\n请确认文件存在，重新构建后再试。`;
    el.copyPrompt.disabled = true;
  }
})();

function promptHasTodo() {
  return el.promptText.textContent.includes(PROMPT_TODO_HEAD);
}

/* 复制提示词：走本地命令，避免 WKWebView 的剪贴板权限差异 */
el.copyPrompt.addEventListener("click", async () => {
  try {
    await call("copy_text", { text: el.promptText.textContent });
    toast(
      promptHasTodo()
        ? "已复制。记得把【我想从哪个问题开始】那段换成你的问题"
        : "提示词已复制，去发给大模型吧"
    );
  } catch (err) {
    toast(String(err));
  }
});

/* 查询页的 ⓘ：点开给一句「不知道问什么」的指引，也可以直接跳过去 */
const askHintBtn = document.getElementById("askHintBtn");
const askHintPop = document.getElementById("askHintPop");
askHintBtn?.addEventListener("click", (e) => {
  e.stopPropagation();
  const open = !askHintPop.hidden;
  askHintPop.hidden = open;
  askHintBtn.setAttribute("aria-expanded", String(!open));
});
document.addEventListener("click", (e) => {
  if (!askHintPop || askHintPop.hidden) return;
  if (e.target.closest("#askHintPop")) {
    askHintPop.hidden = true;          // 点了里面的跳转，收起浮层
    return;
  }
  if (!e.target.closest("#askHintBtn")) {
    askHintPop.hidden = true;
    askHintBtn.setAttribute("aria-expanded", "false");
  }
});

/* 提示词页：从顶部跳到页尾的追问短句 */
document.getElementById("toFollowups")?.addEventListener("click", () => {
  document.querySelector(".followups")?.scrollIntoView({ behavior: "smooth", block: "start" });
});

/* 后续短提示：点一下复制，省得用户回头再翻那一大段 */
document.addEventListener("click", async (e) => {
  const btn = e.target.closest("[data-snippet]");
  if (!btn) return;
  try {
    await call("copy_text", { text: btn.dataset.snippet });
    toast("已复制，粘到同一个会话里就行");
  } catch (err) {
    toast(String(err));
  }
});

el.sources.addEventListener("click", async (e) => {
  const pick = e.target.closest("[data-slot]");
  if (pick) {
    await pickFile(pick.dataset.slot);
    return;
  }
  const rm = e.target.closest("[data-remove]");
  if (rm) {
    const res = await call("remove_file", { slot: rm.dataset.remove });
    applyFiles(res);
  }
});

el.fileList.addEventListener("click", (e) => {
  const node = e.target.closest("[data-slot]");
  if (node) pickFile(node.dataset.slot);
});

el.startBtn.addEventListener("click", () => setView("main"));

async function pickFile(slot) {
  try {
    const res = await call("pick_file", { slot });
    if (res) applyFiles(res);
  } catch (err) {
    toast(String(err));
  }
}

function applyFiles(res) {
  if (!res) return;
  state.asa = res.asa;
  state.imp = res.imp;
  state.report = null;
  renderSources();
  renderReport(null);
  setView(state.asa || state.imp ? "main" : "home");
  if (res.notes && res.notes.length) toast(res.notes.join("；"));
  if (state.asa || state.imp) el.ta.focus();
}

async function importPaths(paths) {
  if (!paths || !paths.length) return;
  el.status.textContent = "正在解析文件…";
  try {
    const res = await call("import_files", { paths });
    applyFiles(res);
  } catch (err) {
    toast(String(err));
    renderSources();
  }
}

/* ------------------------------------------------------------ 查询 */

async function runQuery() {
  state.viewing = null;
  const text = el.ta.value;
  if (!text.trim()) {
    toast("先把 AI 的回复粘进来");
    el.ta.focus();
    return;
  }
  el.queryBtn.disabled = true;
  el.queryBtn.classList.add("loading");
  try {
    const report = await call("query", { text });
    state.report = report;
    renderReport(report);
    state.history = await call("get_history");
  } catch (err) {
    toast(String(err));
  } finally {
    el.queryBtn.disabled = false;
    el.queryBtn.classList.remove("loading");
  }
}

el.queryBtn.addEventListener("click", runQuery);
el.clearBtn.addEventListener("click", () => {
  el.ta.value = "";
  state.report = null;
  renderReport(null);
  el.ta.focus();
});

document.addEventListener("keydown", (e) => {
  if ((e.metaKey || e.ctrlKey) && e.key === "Enter") {
    e.preventDefault();
    runQuery();
  }
  if (e.key === "Escape") closeDrawer();
});

/* ------------------------------------------------------------ 结果渲染 */

const GROUP_META = {
  hit: "已命中",
  conflict: "两份数据不一致",
  missing: "有记录但基因型缺失",
  notfound: "机构未检测",
};

function badgesFor(row) {
  const out = [];
  const seen = new Set();
  for (const h of row.hits) {
    const label = h.source === "asa" ? "实测" : "推算";
    const cls = h.source === "asa" ? "measured" : "imputed";
    const usable = h.genotype && h.genotype !== "--" && h.genotype !== ".";
    const key = cls + usable;
    if (seen.has(key)) continue;
    seen.add(key);
    if (!usable) {
      out.push(`<span class="badge miss">${label} ${esc(h.genotype || "缺失")}</span>`);
    } else if (row.status === "conflict") {
      out.push(`<span class="badge ${cls}">${label} ${esc(h.genotype)}</span>`);
    } else {
      out.push(`<span class="badge ${cls}">${label}</span>`);
    }
  }
  return out.join("");
}

function rowHTML(row) {
  const first = row.hits.find((h) => h.source === "asa") || row.hits[0];
  const locus = first ? `chr${esc(first.chrom)}:${esc(first.pos)}` : "";
  const copyable = row.effective ? `${row.rsid}=${row.effective}` : "";

  if (row.status === "notfound") {
    return `<div class="row notfound">
      <span class="rsid">${esc(row.rsid)}</span>
      <span class="gt">—</span>
      <span class="side"><span class="locus">机构没有做这个位点</span></span>
      <span></span>
    </div>`;
  }

  if (row.status === "missing") {
    return `<div class="row missing">
      <span class="rsid">${esc(row.rsid)}</span>
      <span class="gt">未检出</span>
      <span class="side">${badgesFor(row)}<span class="locus">${locus}</span></span>
      <span></span>
    </div>`;
  }

  return `<div class="row">
    <span class="rsid">${esc(row.rsid)}</span>
    <span class="gt">${esc(row.effective)}</span>
    <span class="side">${badgesFor(row)}<span class="locus">${locus}</span></span>
    <button class="copy-one" data-copy="${esc(copyable)}">复制</button>
  </div>`;
}

const HIST_FMT = new Intl.DateTimeFormat("zh-CN", {
  month: "long", day: "numeric", hour: "2-digit", minute: "2-digit",
});

function renderBanner() {
  const v = state.viewing;
  el.histBanner.hidden = !v;
  if (v) el.histText.textContent = `历史记录 · ${HIST_FMT.format(new Date(v.ts))} 的查询结果`;
}

function renderReport(report) {
  renderBanner();
  if (!report) {
    el.summary.innerHTML = "";
    el.elapsed.textContent = "";
    el.rows.innerHTML = `<div class="placeholder-rows">在左侧粘贴 AI 的回复，点「查询」<br>结果会按 命中 / 不一致 / 缺失 / 未检测 分类列在这里</div>`;
    el.copyBtn.disabled = true;
    el.copyPreview.textContent = "查询后，这里会显示将被复制的完整文本";
    el.copyPreview.classList.add("empty");
    el.copyMeta.textContent = "";
    el.copyToggle.hidden = true;
    document.querySelector(".copy-panel").classList.remove("expanded");
    updateInputHint();
    return;
  }

  const items = [
    `<span class="item">位点<b>${fmt(report.total)}</b></span>`,
    `<span class="item hit">已检测<b>${fmt(report.hit)}</b></span>`,
  ];
  if (report.conflict) items.push(`<span class="item conflict">不一致<b>${fmt(report.conflict)}</b></span>`);
  if (report.missing) items.push(`<span class="item gone">缺失<b>${fmt(report.missing)}</b></span>`);
  items.push(`<span class="item miss">未检测<b>${fmt(report.notfound)}</b></span>`);

  let summaryHTML = `<div class="sum-bar">${items.join('<span class="sep"></span>')}</div>`;
  if (report.loaded.length < 2) {
    summaryHTML += `<span class="warn-strip">只载入了 ${report.loaded.length} 份文件，未检测的位点可能存在于另一份里</span>`;
  }
  el.summary.innerHTML = summaryHTML;
  el.elapsed.textContent = `耗时 ${report.elapsed_ms} ms`;

  const groups = ["conflict", "hit", "missing", "notfound"];
  const parts = [];
  for (const g of groups) {
    const rows = report.rows.filter((r) => r.status === g);
    if (!rows.length) continue;
    parts.push(
      `<div class="group-head">${GROUP_META[g]}<span class="n">${fmt(rows.length)}</span></div>` +
        rows.map(rowHTML).join("")
    );
  }
  el.rows.innerHTML = parts.join("") || `<div class="placeholder-rows">没有结果</div>`;

  // 先展开再渲染：renderPreview 里会根据 class 决定按钮写「展开」还是「收起」，
  // 顺序反了就会出现「已经展开了、按钮还写着展开」——只在首次查询时暴露
  if (currentCopyText().length >= 90) {
    document.querySelector(".copy-panel").classList.add("expanded");
  }
  renderPreview();
  updateInputHint();
}

/* 复制预览：始终展示「当前会被复制的那段文本」 */
function currentCopyText() {
  if (!state.report) return "";
  return state.copyFmt === "ai" ? state.report.ai_text : state.report.plain_text;
}

function renderPreview() {
  const text = currentCopyText();
  if (!text) {
    el.copyPreview.textContent = "未检索到任何结果";
    el.copyPreview.classList.add("empty");
    el.copyMeta.textContent = "";
    el.copyToggle.hidden = true;
    el.copyBtn.disabled = true;
    return;
  }
  el.copyBtn.disabled = false;
  el.copyPreview.textContent = text;
  el.copyPreview.classList.remove("empty");
  const count = state.report ? state.report.rows.filter((r) => r.effective).length : 0;
  el.copyMeta.textContent = text ? `${count} 条 · ${text.length} 字符` : "";
  el.copyToggle.hidden = text.length < 90;
  el.copyToggle.textContent = document.querySelector(".copy-panel").classList.contains("expanded")
    ? "收起"
    : "展开";
}

el.copySeg.addEventListener("click", (e) => {
  const btn = e.target.closest("[data-fmt]");
  if (!btn) return;
  state.copyFmt = btn.dataset.fmt;
  el.copySeg.querySelectorAll(".seg-btn").forEach((b) => b.classList.toggle("is-on", b === btn));
  renderPreview();
});

el.copyToggle.addEventListener("click", () => {
  const panel = document.querySelector(".copy-panel");
  panel.classList.toggle("expanded");
  renderPreview();
});

el.rows.addEventListener("click", async (e) => {
  const btn = e.target.closest("[data-copy]");
  if (!btn) return;
  await call("copy_text", { text: btn.dataset.copy });
  toast(`已复制 ${btn.dataset.copy}`);
});

el.copyBtn.addEventListener("click", async () => {
  const text = currentCopyText();
  if (!text) return;
  await call("copy_text", { text });
  toast(state.copyFmt === "ai" ? "已复制 AI 格式，可直接粘给 AI" : "已复制纯列表");
});

/* ------------------------------------------------------------ 历史抽屉 */

async function openDrawer() {
  // 每次打开都取一次最新列表，避免拿到过期状态
  try {
    state.history = await call("get_history");
  } catch {}
  renderHistory();
  el.drawer.classList.add("open");
  el.scrim.classList.add("show");
}
function closeDrawer() {
  el.drawer.classList.remove("open");
  el.scrim.classList.remove("show");
}

el.historyBtn.addEventListener("click", openDrawer);
el.closeDrawer.addEventListener("click", closeDrawer);
el.scrim.addEventListener("click", closeDrawer);

function renderHistory() {
  if (!state.history.length) {
    el.historyList.innerHTML = `<div class="history-empty">还没有查询记录<br>查过的文本会存在这里，方便回看</div>`;
    return;
  }
  el.historyList.innerHTML = state.history
    .map((h) => {
      const d = new Date(h.ts);
      const t = `${d.getMonth() + 1}/${d.getDate()} ${String(d.getHours()).padStart(2, "0")}:${String(d.getMinutes()).padStart(2, "0")}`;
      return `<button class="history-item" data-id="${esc(h.id)}">
        <div class="hi-top"><span>${t}</span><span>${fmt(h.hit)}/${fmt(h.total)} 命中</span></div>
        <p class="hi-text">${esc(h.text.replace(/\s+/g, " ").slice(0, 160))}</p>
      </button>`;
    })
    .join("");
}

el.historyList.addEventListener("click", (e) => {
  const item = e.target.closest("[data-id]");
  if (!item) return;
  const rec = state.history.find((h) => String(h.id) === item.dataset.id);
  if (!rec) return;
  closeDrawer();

  if (!rec.report) {
    // 早期记录没存结果，只能重跑一次（会作为新记录进历史）
    el.ta.value = rec.text;
    toast("这条是旧记录，没有存结果，已重新查询");
    runQuery();
    return;
  }

  // 回看：原样展示当时的结论，不重跑、不动历史时间
  el.ta.value = rec.text;
  state.viewing = rec;
  state.report = rec.report;
  renderReport(rec.report);
});

el.histRequery?.addEventListener("click", () => {
  if (!state.viewing) return;
  const text = state.viewing.text;
  state.viewing = null;
  state.report = null;
  el.ta.value = text;
  runQuery();
});

el.histExit?.addEventListener("click", () => {
  state.viewing = null;
  state.report = null;
  renderReport(null);
});

el.clearHistory.addEventListener("click", async () => {
  await call("clear_history");
  state.history = [];
  renderHistory();
  toast("历史已清空");
});

/* ------------------------------------------------------------ 拖拽导入 */

listen("tauri://drag-enter", () => el.dropOverlay.classList.add("show"));
listen("tauri://drag-over", () => el.dropOverlay.classList.add("show"));
listen("tauri://drag-leave", () => el.dropOverlay.classList.remove("show"));
listen("tauri://drag-drop", async (e) => {
  el.dropOverlay.classList.remove("show");
  const paths = (e.payload && e.payload.paths) || [];
  await importPaths(paths);
});

/* ------------------------------------------------------------ 启动 */

/* 对外链接与版本号：链接来自 config.js，版本号来自安装包本身 */
const APP_CONFIG = window.APP_CONFIG || {};

document.querySelectorAll("[data-site]").forEach((node) => {
  if (APP_CONFIG.siteUrl) node.dataset.url = APP_CONFIG.siteUrl;
  if (APP_CONFIG.siteLabel && node.id === "siteLink") node.textContent = APP_CONFIG.siteLabel;
});

renderProducts();

call("app_info")
  .then((info) => {
    const node = document.getElementById("appVersion");
    if (node && info && info.version) node.textContent = `v${info.version}`;
  })
  .catch(() => {});

(async function boot() {
  let boot;
  try {
    boot = await call("bootstrap");
    state.asa = boot.asa;
    state.imp = boot.imp;
    state.history = boot.history || [];
  } catch (err) {
    toast(String(err));
  }
  // 文件被替换或改动过：重新扫描，避免显示过期的位点数
  if (boot && boot.stale && boot.stale.length) {
    for (const kind of boot.stale) {
      try {
        const meta = await call("refresh_meta", { kind });
        if (meta) state[kind] = meta;
      } catch {}
    }
  }
  renderSources();
  renderReport(null);
  if (boot && boot.notes && boot.notes.length) toast(boot.notes.join("；"));
})();
