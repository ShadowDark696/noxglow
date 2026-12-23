# Contributing to Noxglow

[Español](CONTRIBUTING.es.md)

Thanks for wanting to help. Changes come in through pull requests: the repo owner reviews them, merges them and publishes the releases.

## Set up the environment

- [Node.js](https://nodejs.org) 22 or newer and pnpm (`corepack enable`).
- Stable [Rust](https://rustup.rs) and the [Tauri 2 prerequisites](https://v2.tauri.app/start/prerequisites/) for your system.

```sh
git clone https://github.com/<your-username>/noxglow.git
cd noxglow
pnpm install --frozen-lockfile
pnpm exec tauri dev
```

To work on the interface only, without compiling Rust: `pnpm exec vite` (it uses mock data).

## Before opening the PR

The same checks CI runs:

```sh
pnpm exec prettier --check .
pnpm exec eslint .
pnpm exec svelte-check --fail-on-warnings
pnpm exec vitest run
node --test browser-extension/tests/*.test.js scripts/tests/*.test.mjs
cd src-tauri
cargo fmt --check
cargo clippy --all-targets --locked -- -D warnings
cargo test --all-targets --locked
```

## Rules

- One PR per change, with a short description of what it fixes or adds and how to test it.
- Dependencies through pnpm only, with exact versions and `pnpm-lock.yaml` included.
- If you change the contract between the interface and Rust, update `shared/contract.ts` and `src-tauri/src/contract.rs` in the same PR.
- Commits follow `type(area): sentence`, for example `fix(lyrics): ...` or `feat(player): ...`.

## Reporting bugs

Open an issue with your operating system, the Noxglow version, where the music is playing (Spotify, YouTube Music, local files...) and the steps to reproduce it.
