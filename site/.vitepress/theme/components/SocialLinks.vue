<script setup lang="ts">
// GitHub 与三个平台图标统一在这里渲染，保证 hover / 间距 / 断点完全一致。
// 改链接、二维码、说明文字只需动这个数组。
const items = [
  {
    key: 'github',
    label: 'GitHub',
    href: 'https://github.com/byerancy/dna-query',
    // 官方 mark，内联 SVG 避免依赖 VitePress 图标字体或在线 iconify 接口
    svg: 'M12 .297c-6.63 0-12 5.373-12 12 0 5.303 3.438 9.8 8.205 11.385.6.113.82-.258.82-.577 0-.285-.01-1.04-.015-2.04-3.338.724-4.042-1.61-4.042-1.61C4.422 18.07 3.633 17.7 3.633 17.7c-1.087-.744.084-.729.084-.729 1.205.084 1.838 1.236 1.838 1.236 1.07 1.835 2.809 1.305 3.495.998.108-.776.417-1.305.76-1.605-2.665-.3-5.466-1.332-5.466-5.93 0-1.31.465-2.38 1.235-3.22-.135-.303-.54-1.523.105-3.176 0 0 1.005-.322 3.3 1.23.96-.267 1.98-.399 3-.405 1.02.006 2.04.138 3 .405 2.28-1.552 3.285-1.23 3.285-1.23.645 1.653.24 2.873.12 3.176.765.84 1.23 1.91 1.23 3.22 0 4.61-2.805 5.625-5.475 5.92.42.36.81 1.096.81 2.22 0 1.606-.015 2.896-.015 3.286 0 .315.21.69.825.57C20.565 22.092 24 17.592 24 12.297c0-6.627-5.373-12-12-12',
    qr: '',
    qrLabel: ''
  },
  {
    key: 'wechat',
    label: '公众号',
    href: '',
    qr: '/images/wechat-qr.png',
    qrLabel: '银河捕手 · 公众号'
  },
  {
    key: 'xiaohongshu',
    label: '小红书',
    href: 'https://www.xiaohongshu.com/user/profile/5a16f688db2e600e7e82f79f',
    qr: '/images/xiaohongshu-qr.png',
    qrLabel: '银河捕手 · 小红书'
  },
  {
    key: 'sspai',
    label: '少数派',
    href: 'https://sspai.com/u/o8qnnzol/posts',
    qr: '',
    qrLabel: ''
  }
]
</script>

<template>
  <div class="dzy-social-links">
    <template v-for="item in items" :key="item.key">
      <a
        v-if="item.href"
        class="dzy-social-link is-clickable"
        :href="item.href"
        target="_blank"
        rel="noopener noreferrer"
        :aria-label="item.label"
      >
        <svg
          v-if="item.svg"
          class="dzy-svg"
          viewBox="0 0 24 24"
          fill="currentColor"
          aria-hidden="true"
        ><path :d="item.svg" /></svg>
        <img v-else :src="`/images/${item.key}-logo.png`" :alt="item.label" />
        <span v-if="item.qr" class="dzy-qr-popup">
          <img :src="item.qr" :alt="`${item.label}二维码`" />
          <span class="dzy-qr-label">{{ item.qrLabel }}</span>
        </span>
      </a>
      <span
        v-else
        class="dzy-social-link is-static"
        tabindex="0"
        role="img"
        :aria-label="`${item.label}，聚焦可查看二维码`"
      >
        <img :src="`/images/${item.key}-logo.png`" :alt="item.label" />
        <span v-if="item.qr" class="dzy-qr-popup">
          <img :src="item.qr" :alt="`${item.label}二维码`" />
          <span class="dzy-qr-label">{{ item.qrLabel }}</span>
        </span>
      </span>
    </template>
  </div>
</template>

<style scoped>
.dzy-social-links {
  display: flex;
  align-items: center;
  gap: 2px;
}

/* 默认主题在「外观切换 → 社交链接」之间有一条竖线；
   社交链接移出 themeConfig 后，这条线要由本组件自己补上 */
.dzy-social-links::before {
  content: '';
  flex: none;
  width: 1px;
  height: 24px;
  margin: 0 8px 0 16px;
  background-color: var(--vp-c-divider);
}

.dzy-social-link {
  position: relative;
  display: flex;
  align-items: center;
  justify-content: center;
  width: 36px;
  height: 36px;
  border-radius: 6px;
  transition: background-color 0.2s;
}

.dzy-social-link:hover {
  background-color: var(--vp-c-bg-soft);
}

.dzy-social-link:focus-visible {
  outline: 2px solid var(--vp-c-brand-1);
  outline-offset: -2px;
}

.dzy-social-link.is-clickable {
  cursor: pointer;
}

.dzy-social-link.is-static {
  cursor: default;
}

.dzy-social-link > img,
.dzy-social-link > .dzy-svg {
  width: 20px;
  height: 20px;
  object-fit: contain;
}

.dzy-svg {
  color: var(--vp-c-text-2);
  transition: color 0.25s;
}

/* GitHub 保持默认主题的行为：hover 时图标由次要色变主色 */
.dzy-social-link:hover .dzy-svg {
  color: var(--vp-c-text-1);
}

/* 填补图标与浮层之间的 8px 空隙，鼠标移向二维码时 hover 不中断 */
.dzy-social-link:hover::after,
.dzy-social-link:focus-within::after {
  content: '';
  position: absolute;
  top: 100%;
  left: 0;
  right: 0;
  height: 10px;
}

.dzy-qr-popup {
  position: absolute;
  top: calc(100% + 8px);
  right: 0;
  width: 240px;
  padding: 12px;
  background: var(--vp-c-bg);
  border: 1px solid var(--vp-c-divider);
  border-radius: 12px;
  box-shadow: 0 8px 28px rgba(0, 0, 0, 0.16);
  opacity: 0;
  visibility: hidden;
  transform: translateY(-4px);
  transition: opacity 0.18s, transform 0.18s, visibility 0.18s;
  z-index: 100;
  text-align: center;
}

.dzy-social-link:hover .dzy-qr-popup,
.dzy-social-link:focus-within .dzy-qr-popup {
  opacity: 1;
  visibility: visible;
  transform: translateY(0);
}

.dzy-qr-popup img {
  display: block;
  width: 100%;
  height: auto;
  border-radius: 4px;
}

.dzy-qr-label {
  display: block;
  margin-top: 8px;
  font-size: 12px;
  line-height: 1.4;
  color: var(--vp-c-text-1);
}

/* 四个图标统一断点：PC 常驻，手机端一并隐藏 */
@media (max-width: 767px) {
  .dzy-social-links {
    display: none;
  }
}
</style>
