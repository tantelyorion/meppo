# Commandes utiles (PowerShell requis pour les scripts Windows)
dev:        ; npm run tauri dev
typecheck:  ; npm run typecheck
icons:      ; python scripts/generate-icons.py
components: ; powershell -File scripts/fetch-components.ps1
build:      ; powershell -File scripts/build.ps1
test:       ; cd src-tauri && cargo test
