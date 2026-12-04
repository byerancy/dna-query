import { defineConfig } from 'vitepress'

const repo = 'https://github.com/byerancy/dna-query'
const releases = `${repo}/releases/latest`

export default defineConfig({
  lang: 'zh-CN',
  title: '各色DNA位点查询小工具',
  description: '让 570w 条原始基因数据用得起来：只把 AI 索取的少量位点换成真实基因型，再复制回去。纯本地运行，不联网、不上传。',
  head: [
    ['link', { rel: 'icon', href: '/images/logo.png' }],
    ['meta', { name: 'theme-color', content: '#f5fafe' }]
  ],
  themeConfig: {
    logo: '/images/logo.png',
    nav: [
      { text: '首页', link: '/' },
      { text: '下载', link: releases },
      { text: '源码', link: repo }
    ],
    footer: {
      message: '@银河捕手 · 个人作品 · 与各色DNA、暂停实验室均无关联 · 不提供医疗建议',
      copyright: 'MIT · © 2026'
    }
    // 社交外链（含 GitHub）统一由 theme/components/SocialLinks.vue 渲染，
    // 不再用默认的 themeConfig.socialLinks，避免出现两套 hover / 断点行为
  }
})
