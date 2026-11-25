# Noxglow

Luz, letras y player para tu escritorio que siguen la musica que suena. Windows, macOS y Linux. Gratis y open source.

Estado: preparando la primera version (0.1.0). Ver `docs/ARCHITECTURE.md` y `plan.md`.

## Instalar

Bajar el instalador de la ultima release (Windows `.exe`/`.msi`, macOS `.dmg`, Linux `.deb`/`.rpm`/`.AppImage`). Para reproductores web, cargar `noxglow-bridge-*.zip` descomprimido en `chrome://extensions` con el modo desarrollador. Detalle en `docs/release-notes.md`.

## Comandos

- Instalar: `pnpm install --frozen-lockfile`
- Desarrollo: `pnpm exec tauri dev`
- Solo frontend con mock: `pnpm exec vite`
- Instaladores: `pnpm exec tauri build` (salen en `src-tauri/target/release/bundle/`)
- CI de los 3 sistemas a mano: `gh workflow run ci.yml`; instaladores: `gh workflow run release.yml`

## Publicar una version

1. Subir la version en `package.json`, `src-tauri/tauri.conf.json` y `src-tauri/Cargo.toml` (las tres iguales) y actualizar `docs/release-notes.md`.
2. `git tag vX.Y.Z` y `git push origin vX.Y.Z`.
3. `release.yml` comprueba que el tag coincide con la version, arma los instaladores de los 3 sistemas y el zip de la extension, y deja una release en borrador. Revisarla y publicarla a mano.
