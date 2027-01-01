import { pluginSass } from '@rsbuild/plugin-sass';
import { define } from 'rstack';

/**
 * Rsbuild config for the reference stylesheet.
 * `scripts/build-css.mjs` flattens the output afterwards.
 * @see {@link https://rsbuild.rs/config | Rsbuild Config}
 */
define.app({
  plugins: [pluginSass()],
  source: {
    entry: {
      'umd-reference': './src/umd-reference.scss'
    }
  },
  output: {
    target: 'web',
    distPath: {
      root: './dist'
    },
    cleanDistPath: false,
    sourceMap: false,
    filename: {
      css: '[name].css',
      font: '[name][ext]'
    }
  }
});
