// 固定的对外信息集中在这里，改这一处就够，不用翻 HTML。
// 载入顺序在 app.js 之前，其他文件通过 window.APP_CONFIG 读取。

window.APP_CONFIG = {
  // 官网：更新说明、下载页都在这。首页底部和关于页的图标都指向它。
  siteUrl: "https://dna-query.vercel.app",

  // 首页底部那行小字里，链接显示的名字
  siteLabel: "官网与更新说明",
};
