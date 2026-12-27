import { defineConfig } from "vite-plus";

export default defineConfig({
  plugins: [
    {
      name: "wasm-path",
      enforce: "pre",
      load(id) {
        return id.endsWith(".wasm") ? `export default ${JSON.stringify(id)};` : undefined;
      },
    },
  ],
  resolve: {
    tsconfigPaths: true,
  },
  test: {
    include: ["src/**/*.test.ts"],
    server: {
      deps: {
        inline: ["@wasm-fmt/clang-format"],
      },
    },
  },
  pack: ({ minify = false }) => ({
    entry: "src/extension.ts",
    format: "cjs",
    platform: "node",
    fixedExtension: false,
    dts: false,
    sourcemap: !minify,
    minify,
    loader: {
      ".wasm": "asset",
    },
    deps: {
      neverBundle: ["vscode"],
      alwaysBundle: [/^(?!vscode$)/],
      onlyBundle: false,
    },
    outputOptions: {
      assetFileNames: "[name][extname]",
      exports: "named",
      comments: !minify,
    },
  }),
  fmt: {
    printWidth: 100,
    tabWidth: 2,
    semi: true,
    singleQuote: false,
    ignorePatterns: ["crates/**", "target/**", "dist/**"],
  },
  lint: {
    categories: {
      correctness: "error",
      suspicious: "warn",
    },
    ignorePatterns: ["dist/**", "node_modules/**", "out/**", "**/*.d.ts"],
    options: {
      typeAware: true,
      typeCheck: true,
    },
    jsPlugins: [{ name: "vite-plus", specifier: "vite-plus/oxlint-plugin" }],
    rules: {
      "vite-plus/prefer-vite-plus-imports": "error",
    },
  },
});
