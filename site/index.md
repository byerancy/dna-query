---
layout: home

hero:
  name: "DNA 位点查询"
  text: "把 AI 给的 rs 号\n换成你的基因型"
  tagline: 粘贴 AI 的回复，点查询，一次拿到所有位点的真实基因型，再复制回去
  image:
    src: /images/hero.png
    alt: 查询结果页，按四类列出位点基因型
  actions:
    - theme: brand
      text: 下载 macOS 版
      link: https://github.com/byerancy/dna-query/releases/latest
    - theme: alt
      text: 查看源码
      link: https://github.com/byerancy/dna-query

features:
  - title: 两步查完
    details: 拖入原始数据，把 AI 回复里含 rs 号的文本整段粘进去，点查询。所有位点的基因型一次列出来，再一键复制成带声明的文本贴回去。
    icon: 📋
  - title: 不确定就说不知道
    details: 结果分命中、不一致、缺失、未检测四类，而不是简单的「有 / 没有」。复制出去的文本会写明哪些是芯片实测、哪些是统计推算。
    icon: 🧬
  - title: 没有任何网络代码
    details: 依赖树里没有 HTTP 客户端，没有更新检查，没有错误上报。断网跑一遍，功能和联网时完全一样。
    icon: 🔒
  - title: 文件只留在本机
    details: 导入时复制一份到应用自己的数据目录，之后查询都读这个副本，不必反复去碰隐私目录。原文件被移动或删除后记录仍然可用。
    icon: 📁
---

::: tip 不用相信这段说明
跑起来之后按 **⌥⌘I** 打开 WebView 开发者工具，切到 Network 面板，再随便查一次——面板里不会出现任何请求。开发者工具在编译时是开着的，正式版也能用。
:::

## 三步开始

1. 从各色 DNA 导出两份原始数据（`*.asa.txt.gz` 芯片实测 + `*.Imp.txt.gz` 推算填充），拖进窗口。程序按文件内容自动识别类型，放错位置也会自动归位，支持 `.txt` / `.txt.gz` / `.zip`。
2. 把 AI 发你的、含 rs 号的任何文本粘进输入框。不知道该问什么，应用里给了一段可以直接复制给大模型的初始指令。
3. 点查询，然后复制结果。

![提示词页](/images/prompt.png)

## 更新

- **2026-11-30** 界面定稿：查询、结果、提示词三页结构，导航改为顶栏 Tab。
- **2026-11-30** 新增「提示词」页，初始指令抽出成独立 Markdown，改措辞不用碰代码。
- **2026-11-29** 首版：本地解析实测与推算两份数据、四分类结果、一键复制带声明的文本。

完整记录见 [GitHub Releases](https://github.com/byerancy/dna-query/releases)。

## 声明

这是个人作品，为方便自己和进阶用户查位点而做；与各色 DNA、暂停实验室均无关联，不代表官方立场。不做疾病风险预测，不提供医疗建议——基因型只是原始数据，怎么解读是另一回事。全量原始数据需要从各色 DNA 官方渠道导出。

MIT 许可，应用图标使用 Noto Color Emoji 中的 🔍 与 🧬 组合而成。
