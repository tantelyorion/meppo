# MEPPO

**MIX + Elixir + PostgreSQL + Phoenix + OTP** : *The Native Elixir Development Environment* (Windows 10/11, sans Docker ni WSL).

Implémentation du cahier des charges 1.0.0, avec pgweb en plus (voir `docs/ADDENDUM-PGWEB.md`).

## État du projet

Ce dépôt contient le code complet de la structure du cahier des charges : backend Rust (Tauri 2), interface TypeScript,
scripts de packaging et installateur NSIS. **Le frontend est compilé et vérifié** (`tsc` + `vite build`).
**Le backend Rust et l'installateur n'ont pas encore été compilés ni testés sur Windows** : c'est la première
chose à faire (voir « Premiers pas »). Attendez-vous à quelques corrections de compilation et d'ajustements
propres à vos versions d'outils.

## Premiers pas (sur Windows 10/11)

Prérequis de développement : Rust (MSVC), Node.js 20+, PowerShell 7 (`pwsh`), Python 3 (icônes, optionnel).

```powershell
npm install
powershell -File scripts\fetch-components.ps1   # télécharge Erlang, Elixir, PostgreSQL, pgweb, Hex, Phoenix
npm run tauri dev                               # lance l'application en développement
powershell -File scripts\build.ps1              # produit build\MEPPO-Setup-1.0.0.exe
```

En développement, définissez `MEPPO_HOME` (dossier contenant `runtime\`, `services\`, `frameworks\`) et, si besoin,
`MEPPO_DATA` pour ne pas écrire dans `C:\ProgramData`.
`npm run dev` seul ouvre l'interface dans un navigateur avec des données de démonstration.

## Architecture

| Couche | Emplacement |
|---|---|
| Presentation | `src/` (TypeScript, pages = menu du Control Center) |
| Application Core | `src-tauri/src/commands/` (commandes Tauri) |
| Process Manager | `src-tauri/src/procs.rs`, `logs.rs` |
| Runtime Manager | `commands/runtime.rs`, `env.rs` (PATH privé) |
| Windows Integration | `security.rs`, `scripts/postinstall.ps1`, `scripts/installer-hooks.nsh` |
| Native Environment | `runtime/`, `services/`, `frameworks/` (générés par `fetch-components.ps1`) |

## Icône

`resources/icons/meppo.svg` est la source (goutte violette + « M » sur fond noir). `python scripts/generate-icons.py`
régénère `src-tauri/icons/*` (PNG, ICO) et les bannières de l'installateur.

## Points à valider en priorité

- **Compilation Rust** et lancement sur une machine Windows propre.
- **Installation hors ligne** : `fetch-components.ps1` pré-remplit un cache Hex (`resources/hex-cache`) copié au premier lancement ; à tester sans Internet.
- **Service Windows PostgreSQL** : `postinstall.ps1` crée le compte `meppo_pg`, lui accorde « ouvrir une session en tant que service », lance `initdb` sous ce compte puis enregistre le service. À tester sur Windows 10 et 11.
- **URLs et versions des composants** dans `fetch-components.ps1` (Erlang 27.2, Elixir 1.18.1, PostgreSQL 17.2, pgweb 0.16.2, Phoenix 1.7.18) : à confirmer avant release. Les empreintes SHA-256 sont enregistrées au premier téléchargement dans `scripts/components.lock.json` : comparez-les à celles des éditeurs.
- **Matrice de compatibilité** `resources/compat.json` : indicative, à vérifier.
- **Terminal intégré** : basé sur des tubes (pas de pseudo-terminal). PowerShell, CMD et les commandes simples fonctionnent ; les programmes plein écran non.
- **Licences** des composants redistribués à rassembler dans `resources/documentation`.
- **Update Manager** : seule la détection des versions installées est implémentée ; il n'y a pas encore de serveur de mises à jour.

## Choix de sécurité

PostgreSQL et pgweb n'écoutent que sur `127.0.0.1` ; les mots de passe sont générés à l'installation, stockés dans `config\secrets.json` (ACL restreintes) et masqués dans les journaux ; les noms de bases et de rôles sont validés strictement ; une base supprimée est sauvegardée avant ; MEPPO ne termine que les processus qu'il a lancés ; les chemins ouverts depuis l'interface sont limités aux dossiers et aux URL locales.
Les projets Phoenix créés avec Ecto reçoivent l'utilisateur `meppo` dans `config/dev.exs` et `config/test.exs` (usage de développement uniquement).
