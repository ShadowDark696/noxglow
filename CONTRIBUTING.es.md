# Colaborar con Noxglow

[English](CONTRIBUTING.md)

Gracias por querer ayudar. Los cambios entran por pull request: el dueño del repo los revisa, los acepta y publica las versiones.

## Preparar el entorno

- [Node.js](https://nodejs.org) 22 o superior y pnpm (`corepack enable`).
- [Rust](https://rustup.rs) estable y los [requisitos de Tauri 2](https://v2.tauri.app/start/prerequisites/) de tu sistema.

```sh
git clone https://github.com/<tu-usuario>/noxglow.git
cd noxglow
pnpm install --frozen-lockfile
pnpm exec tauri dev
```

Para tocar solo la interfaz sin compilar Rust: `pnpm exec vite` (usa datos de prueba).

## Antes de abrir el PR

Lo mismo que corre el CI:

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

## Reglas

- Un PR por cambio, con una descripción corta de qué arregla o agrega y cómo probarlo.
- Dependencias solo con pnpm, versiones exactas y el `pnpm-lock.yaml` incluido.
- Si cambias el contrato entre la interfaz y Rust, actualiza `shared/contract.ts` y `src-tauri/src/contract.rs` en el mismo PR.
- Commits con el formato `tipo(área): frase`, por ejemplo `fix(lyrics): ...` o `feat(player): ...`.

## Reportar errores

Abre un issue con el sistema operativo, la versión de Noxglow, de dónde suena la música (Spotify, YouTube Music, archivos...) y los pasos para que pase.
