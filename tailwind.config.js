/** @type {import('tailwindcss').Config} */
// 双主题（规格 §1.1）：所有色值走 CSS 变量，浅色 / 深色由 html[data-theme] 切换。
export default {
  content: ['./index.html', './src/**/*.{ts,tsx}'],
  theme: {
    extend: {
      colors: {
        bg: 'rgb(var(--sc-bg) / <alpha-value>)',
        card: 'rgb(var(--sc-card) / <alpha-value>)',
        line: 'rgb(var(--sc-line) / <alpha-value>)',
        primary: 'rgb(var(--sc-primary) / <alpha-value>)',
        primaryDark: 'rgb(var(--sc-primary-dark) / <alpha-value>)',
        subtle: 'rgb(var(--sc-subtle) / <alpha-value>)',
        chip: 'rgb(var(--sc-chip) / <alpha-value>)',
        track: 'rgb(var(--sc-track) / <alpha-value>)',
        success: 'rgb(var(--sc-success) / <alpha-value>)',
        warn: 'rgb(var(--sc-warn) / <alpha-value>)',
        danger: 'rgb(var(--sc-danger) / <alpha-value>)',
        dangerDark: 'rgb(var(--sc-danger-dark) / <alpha-value>)',
        text: 'rgb(var(--sc-text) / <alpha-value>)',
        muted: 'rgb(var(--sc-muted) / <alpha-value>)',
        log: 'rgb(var(--sc-log) / <alpha-value>)',
      },
      fontFamily: {
        sans: [
          '-apple-system',
          'BlinkMacSystemFont',
          'PingFang SC',
          'Noto Sans CJK SC',
          'Helvetica Neue',
          'Arial',
          'sans-serif',
        ],
        mono: ['SF Mono', 'JetBrains Mono', 'Menlo', 'Consolas', 'monospace'],
      },
      borderRadius: {
        card: '10px',
        panel: '12px',
      },
      boxShadow: {
        card: 'var(--sc-shadow-card)',
        pop: 'var(--sc-shadow-pop)',
      },
    },
  },
  plugins: [],
}
