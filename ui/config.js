// 固定的对外信息集中在这里，改这一处就够，不用翻 HTML。
// 载入顺序在 app.js 之前，其他文件通过 window.APP_CONFIG 读取。

window.APP_CONFIG = {
  // 官网：更新说明、下载页都在这。首页底部和关于页的图标都指向它。
  siteUrl: "https://gese-dna-query-tool.vercel.app/",

  // 首页底部那行小字里，链接显示的名字
  siteLabel: "官网与更新说明",

  // 其他作品：显示在「关于」页「关于我」下方，点整行在新窗口打开
  products: [
    {
      name: "豆抓鱼搜书",
      desc: "在豆瓣、亚马逊、Goodreads的图书页一键跳到多抓鱼等搜书站点",
      url: "https://douzhuayu.vercel.app",
    },
  ],
};
