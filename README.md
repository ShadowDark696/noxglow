# Noxglow

Luz, letras y player para tu escritorio que siguen la musica que suena. Windows, macOS y Linux. Gratis y open source.

Estado: en diseno. Ver `docs/ARCHITECTURE.md` y `plan.md`.

## Comandos

- Instalar: `pnpm install --frozen-lockfile`
- Desarrollo: `pnpm exec tauri dev`
- Solo frontend con mock: `pnpm exec vite`
- Instaladores: `pnpm exec tauri build` (salen en `src-tauri/target/release/bundle/`)
- CI de los 3 sistemas a mano: `gh workflow run ci.yml`; instaladores: `gh workflow run release.yml`
