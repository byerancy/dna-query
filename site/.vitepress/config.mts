import { defineConfig } from 'vitepress'

const repo = 'https://github.com/byerancy/dna-query'
const releases = `${repo}/releases/latest`

export default defineConfig({
  lang: 'zh-CN',
  title: 'DNA 位点查询',
  description: '把 AI 问你要的 rs 号，一次性换成你真实的基因型。纯本地运行，不联网、不上传。',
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
      message: '个人作品 · 与各色 DNA、暂停实验室均无关联 · 不提供医疗建议',
      copyright: 'MIT · © 2026'
    },
    socialLinks: [
      { icon: 'github', link: repo }
    ]
  }
})
