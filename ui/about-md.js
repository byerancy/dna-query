// 关于页用的极简 Markdown 解析器。
// 单独成文件是为了能在 Node 里直接测（见 ui/tests/parser.test.js）。
// 支持：# / ## / ###、段落、**加粗**、`行内代码`、[文字](链接)、有序/无序列表、
// 以及 :::figure / :::key 两个自定义块。其余内容一律按纯文本转义。

(function (global) {
  var esc = function (s) {
    return String(s).replace(/&/g, "&amp;").replace(/</g, "&lt;").replace(/>/g, "&gt;");
  };

  function aboutInline(text) {
    // 先把 `代码` 抽出来，避免里面的星号被当成加粗
    const codes = [];
    let out = text.replace(/`([^`]+)`/g, (_, code) => {
      codes.push(code);
      return `\u0001${codes.length - 1}\u0001`;
    });
    out = esc(out);
    out = out.replace(/\*\*(.+?)\*\*/g, "<b>$1</b>");
    out = out.replace(/\[([^\]]+)\]\(([^)]+)\)/g, (_, label, url) => {
      return `<button class="inline-link" type="button" data-url="${url.trim()}">${label}</button>`;
    });
    out = out.replace(/\u0001(\d+)\u0001/g, (_, i) => `<code>${esc(codes[+i])}</code>`);
    return out;
  }
  
    function aboutIsList(text, tag) {
    return tag === "ul" ? /^[-*]\s+/.test(text) : /^\d+[.)]\s+/.test(text);
  }
  
    function aboutFigure(body) {
    const cells = [];
    const caption = [];
    let inCaption = false;
    for (const raw of body) {
      const line = raw.trim();
      if (!line) {
        inCaption = true;
        continue;
      }
      if (!inCaption && line.includes("|")) {
        const [num, cap] = line.split("|");
        cells.push({ num: num.trim(), cap: (cap || "").trim() });
      } else {
        inCaption = true;
        caption.push(line);
      }
    }
    if (!cells.length) return "";
    const row = cells
      .map((c, i) =>
        `${i ? '<span class="fig-arrow">→</span>' : ""}` +
        `<div class="fig-cell"><span class="fig-num">${aboutInline(c.num)}</span>` +
        `<span class="fig-cap">${aboutInline(c.cap)}</span></div>`
      )
      .join("");
    const note = caption.length
      ? `<figcaption class="fig-note">${aboutInline(caption.join(""))}</figcaption>`
      : "";
    return `<figure class="about-figure"><div class="fig-row">${row}</div>${note}</figure>`;
  }
  
    function renderAboutMd(md) {
    const lines = md.replace(/<!--[\s\S]*?-->/g, "").split(/\r?\n/);
    const out = [];
    let group = [];   // 已完成的块：[标签, 内部 HTML]
    let para = [];
    let list = null;  // { tag: "ul" | "ol", items: [] }
    let leadDone = false;
  
    const endPara = () => {
      if (para.length) {
        group.push(["p", aboutInline(para.join(""))]);
        para = [];
      }
    };
    const endList = () => {
      if (!list) return;
      group.push([list.tag, list.items.map((t) => `<li>${aboutInline(t)}</li>`).join("")]);
      list = null;
    };
    const endGroup = () => {
      endPara();
      endList();
      if (!group.length) return;
      if (!leadDone) {
        const [tag, html] = group.shift();
        out.push(
          tag === "p"
            ? `<p class="about-lead">${html}</p>`
            : `<div class="about-prose"><${tag}>${html}</${tag}></div>`
        );
        leadDone = true;
      }
      if (group.length) {
        out.push(
          `<div class="about-prose">${group.map(([tag, html]) => `<${tag}>${html}</${tag}>`).join("")}</div>`
        );
      }
      group = [];
    };
  
    for (let i = 0; i < lines.length; i++) {
      const line = lines[i].trim();
  
      if (!line) {
        endPara();
        // 列表项之间的空行不算结束：看下一个非空行是否还是同类列表
        if (list) {
          let j = i + 1;
          while (j < lines.length && !lines[j].trim()) j++;
          const next = j < lines.length ? lines[j].trim() : "";
          if (!aboutIsList(next, list.tag)) endList();
        }
        continue;
      }
  
      if (line.startsWith("## ") || line.startsWith("### ")) {
        endGroup();
        out.push(`<h2 class="about-h2">${aboutInline(line.replace(/^#{2,3}\s+/, ""))}</h2>`);
        continue;
      }
  
      if (line.startsWith("# ")) {
        endGroup();
        out.push(`<h1 class="page-title">${aboutInline(line.slice(2).trim())}</h1>`);
        continue;
      }
  
      if (line === ":::figure" || line === ":::key") {
        endGroup();
        const kind = line.slice(3);
        const body = [];
        let j = i + 1;
        while (j < lines.length && lines[j].trim() !== ":::") {
          body.push(lines[j]);
          j++;
        }
        i = j;
        out.push(
          kind === "figure"
            ? aboutFigure(body)
            : `<p class="about-key">${aboutInline(body.join("").trim())}</p>`
        );
        continue;
      }
  
      const bullet = line.match(/^[-*]\s+(.*)$/);
      if (bullet) {
        endPara();
        if (!list || list.tag !== "ul") {
          endList();
          list = { tag: "ul", items: [] };
        }
        list.items.push(bullet[1]);
        continue;
      }
  
      const numbered = line.match(/^\d+[.)]\s+(.*)$/);
      if (numbered) {
        endPara();
        if (!list || list.tag !== "ol") {
          endList();
          list = { tag: "ol", items: [] };
        }
        list.items.push(numbered[1]);
        continue;
      }
  
      if (list) endList();
      para.push(line);
    }
  
    endGroup();
    return out.filter(Boolean).join("\n");
  }

  global.AboutMd = { render: renderAboutMd };
})(typeof window !== "undefined" ? window : globalThis);
