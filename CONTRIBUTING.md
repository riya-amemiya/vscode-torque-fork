# Contributing

This repository is an independent fork of
[v8/vscode-torque](https://github.com/v8/vscode-torque).
It is not affiliated with Google or the V8 project.

Please do **not** sign or submit a [Google Contributor License
Agreement](https://cla.developers.google.com/) for this repository. That CLA
applies to Google-hosted projects, not to this fork.

This project follows the [Contributor Covenant Code of Conduct](CODE_OF_CONDUCT.md).
To report a vulnerability, see [SECURITY.md](SECURITY.md). Do not open a
public issue for security reports.

## How to contribute

1. Open an issue before starting a large change. Use the bug, feature, or
   question templates when they apply.
2. Fork the repository and open a pull request against `main`.
3. Keep the pull request focused on one change.

## Development

Install [Bun](https://bun.sh/), Node.js 22.18 or later, and
[wasm-pack](https://github.com/wasm-bindgen/wasm-pack). `bun run build:wasm`
writes the compiler package to `crates/torque-compiler/pkg`, which the sources
import as `torque-compiler` through the `paths` entry in `tsconfig.json`.
[Vite+](https://viteplus.dev/) checks, tests, and bundles the TypeScript
sources, and `vite.config.ts` holds its configuration. Run the same checks CI
runs on every pull request:

```
bun install
bun run build:wasm
bun run check
bun run compile
bun run test
bun run test:compiler
cargo +nightly fmt --all -- --check
cargo clippy --workspace -- -D warnings
```

`bun run format` rewrites files to the repository style.

## License of contributions

This project is licensed under the Apache License, Version 2.0. By opening a
pull request, you agree that your contribution is licensed under the same
Apache License, Version 2.0, and that you have the right to submit it.

Keep existing copyright and license headers. If you change a file that already
has a header, leave the original notice in place and add a short note that the
file was modified.
