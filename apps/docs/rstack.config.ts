import { pluginFullerene } from '@c60/rspress';
import { define } from 'rstack';

export default define.doc({
  root: './src',
  // Generated at the repository root and deployed by .github/workflows/docs.yml.
  outDir: '../../docs',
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
    socialLinks: [
      {
        icon: 'x',
        mode: 'link',
        content: 'https://x.com/logue256'
      },
      {
        icon: 'github',
        mode: 'link',
        content: 'https://github.com/logue/umd-core'
      },
      {
        icon: 'npm',
        mode: 'link',
        content: 'https://www.npmjs.com/package/universal-markdown'
      },
      /*
      {
        icon: 'crates',
        mode: 'link',
        content: 'https://crates.io/crates/umd'
      }
      */
    ],
    footer: {
      message:
        '<p>&copy; 2026-2027 by <a href="https://v.logue.dev">Logue</a>.<br />Licensed under the <a href="https://opensource.org/license/apache-2.0">Apache License, Version 2.0</a>.</p>'
    }
  },
  markdown: {
    shiki: {
      // Shiki has no UMD grammar. UMD source looks like Markdown, so highlight it as Markdown.
      langs: ['markdown'],
      langAlias: { umd: 'markdown' },
    },
  },
  builderConfig: {
    // outDir is outside this package, so Rsbuild won't empty it on its own.
    output: { cleanDistPath: true },
  },
  plugins: [pluginFullerene()],
});
