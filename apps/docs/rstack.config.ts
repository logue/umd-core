import { pluginFullerene } from '@c60/rspress';
import { define } from 'rstack';

export default define.doc({
  root: './src',
  base: '/umd-core/',
  lang: 'ja',
  title: 'Universal Markdown',
  description: 'Universal Markdown (UMD) ドキュメント',
  themeConfig: {
    locales: [
      {
        lang: 'ja',
        label: '日本語',
        title: 'Universal Markdown',
        description: 'Universal Markdown (UMD) ドキュメント',
      },
    ],
  },
  markdown: {
    shiki: {
      // Shiki has no UMD grammar; UMD is a superset of Markdown.
      langs: ['markdown'],
      langAlias: { umd: 'markdown' },
    },
  },
  builderConfig: {
    output: {
      distPath: {
        root: '../../docs',
      },
    },
  },
  plugins: [pluginFullerene()],
});
