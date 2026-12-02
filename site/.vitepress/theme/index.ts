import { h } from 'vue'
import DefaultTheme from 'vitepress/theme'
import SocialLinks from './components/SocialLinks.vue'
import './custom.css'

export default {
  extends: DefaultTheme,
  Layout: () =>
    h(DefaultTheme.Layout, null, {
      'nav-bar-content-after': () => h(SocialLinks)
    })
}
