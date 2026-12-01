// 关于页 Markdown 解析器的基准测试。
// 跑法：node ui/tests/parser.test.js（或 ./check.sh）
//
// 这些用例是「行为快照」：把当前正确输出钉死。以后谁改解析器
// （包括 AI 重写一遍），只要输出变了就会红，逼人确认是改对了还是改坏了。

const assert = require("assert");
const fs = require("fs");
const path = require("path");

require(path.join(__dirname, "..", "about-md.js"));
const render = globalThis.AboutMd.render;

let count = 0;
function check(name, actual, expected) {
  assert.strictEqual(actual, expected, `\n【${name}】\n实际: ${actual}\n期望: ${expected}`);
  count++;
  console.log(`  ✓ ${name}`);
}

// 1. 大标题、导语（第一段）、后续段落
check(
  "标题与分段",
  render("# 标题\n\n第一段\n\n第二段"),
  '<h1 class="page-title">标题</h1>\n' +
    '<p class="about-lead">第一段</p>\n' +
    '<div class="about-prose"><p>第二段</p></div>'
);

// 2. 有序列表：项之间有空行，仍然是一个列表（不是两个从 1 开始的列表）
check(
  "空行不打断有序列表",
  render("1. 甲\n\n2. 乙"),
  '<div class="about-prose"><ol><li>甲</li><li>乙</li></ol></div>'
);

// 3. 无序列表，两种符号都认
check(
  "无序列表",
  render("- 甲\n* 乙"),
  '<div class="about-prose"><ul><li>甲</li><li>乙</li></ul></div>'
);

// 4. 行内格式：代码优先于加粗，避免代码里的星号被误判
check(
  "行内代码与加粗",
  render("前 `rs1` 后 **重点**"),
  '<p class="about-lead">前 <code>rs1</code> 后 <b>重点</b></p>'
);

// 5. 尖括号原样显示（不能当成 HTML 标签）
check(
  "尖括号转义",
  render("< 400 个位点"),
  '<p class="about-lead">&lt; 400 个位点</p>'
);

// 6. 二级标题
check(
  "二级标题",
  render("## 小节"),
  '<h2 class="about-h2">小节</h2>'
);

// 7. 数字对比块：竖线分列，空行后是注释
check(
  "数字对比块",
  render(":::figure\n5 | 甲\n< 400 | 乙\n\n说明**重点**\n:::"),
  '<figure class="about-figure"><div class="fig-row">' +
    '<div class="fig-cell"><span class="fig-num">5</span><span class="fig-cap">甲</span></div>' +
    '<span class="fig-arrow">→</span>' +
    '<div class="fig-cell"><span class="fig-num">&lt; 400</span><span class="fig-cap">乙</span></div>' +
    '</div><figcaption class="fig-note">说明<b>重点</b></figcaption></figure>'
);

// 8. 注释块不显示
check(
  "HTML 注释被剥掉",
  render("正文\n\n<!-- 这段不显示 -->\n\n结尾"),
  '<p class="about-lead">正文</p>\n<div class="about-prose"><p>结尾</p></div>'
);

// 9. 真实文件的冒烟测试：结构齐全、自定义块都被消费掉
const md = fs.readFileSync(path.join(__dirname, "..", "pages", "about.md"), "utf8");
const html = render(md);
assert.ok(html.includes('class="page-title"'), "真实文件没有渲染出大标题");
assert.ok(!html.includes(":::"), "真实文件里还有没解析的自定义块");
assert.ok(!html.includes("<!--"), "真实文件里的注释没被剥掉");
console.log("  ✓ 真实 about.md 结构完整");
count++;

console.log(`\n解析器：${count} 项全部通过`);
