import { h } from 'vue'
import DefaultTheme from 'vitepress/theme'
import { inject } from '@vercel/analytics'
import SocialLinks from './components/SocialLinks.vue'
import './custom.css'
import type { Theme } from 'vitepress'

export default {
  extends: DefaultTheme,
  Layout: () =>
    h(DefaultTheme.Layout, null, {
      'nav-bar-content-after': () => h(SocialLinks)
    }),
  enhanceApp() {
    inject()
  }
} satisfies Theme
