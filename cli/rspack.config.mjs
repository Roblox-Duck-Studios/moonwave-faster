// @ts-check
import { defineConfig } from "@rspack/cli"
import { rspack } from "@rspack/core"

// Bundles the CLI and all of its npm dependencies into one file,
// dist/cli.cjs, which the Rokit `moonwave` binary embeds and runs with Node.
export default defineConfig({
  target: "node20.19",
  mode: "production",
  entry: { cli: "./src/index.ts" },
  output: {
    filename: "[name].cjs",
    clean: true,
    library: { type: "commonjs2" },
  },
  // Keep __dirname as the bundle's real folder at runtime: the template is
  // found relative to it.
  node: { __dirname: false, __filename: false },
  resolve: {
    extensions: [".ts", ".js", ".json"],
    // Sources import "./foo.js" for files that are really foo.ts
    extensionAlias: { ".js": [".ts", ".js"] },
  },
  module: {
    rules: [
      {
        test: /\.ts$/,
        exclude: /node_modules/,
        loader: "builtin:swc-loader",
        options: { jsc: { parser: { syntax: "typescript" } } },
        type: "javascript/auto",
      },
    ],
  },
  optimization: { minimize: false },
  devtool: false,
  plugins: [
    new rspack.BannerPlugin({
      banner: "#!/usr/bin/env node",
      raw: true,
      entryOnly: true,
    }),
  ],
})
