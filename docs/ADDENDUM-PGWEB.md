# Addendum au cahier des charges : intégration de pgweb

pgweb (https://github.com/sosedoff/pgweb) est ajouté comme sixième composant embarqué : une interface web légère
pour parcourir les tables et exécuter des requêtes SQL sur le PostgreSQL géré par MEPPO.

| Élément | Décision |
|---|---|
| Emplacement | `C:\Program Files\MEPPO\services\pgweb\pgweb.exe` |
| Port | 8081 (modifiable dans Settings) |
| Écoute | `127.0.0.1` uniquement |
| Identifiants | variables d'environnement `PGHOST`, `PGPORT`, `PGUSER`, `PGPASSWORD`, `PGDATABASE` : jamais en argument de ligne de commande, jamais dans les journaux |
| Cycle de vie | processus géré par le Process Manager (catégorie de journal `pgweb`), arrêté à la fermeture de MEPPO |
| Interface | Services (Start / Stop / Ouvrir), Database Manager (« Lancer et ouvrir pgweb », « Explorer » par base), Dashboard (version) |
| Licence | MIT : à joindre dans `resources/documentation` avec les autres licences tierces |
| Distribution | téléchargé par `scripts/fetch-components.ps1`, empreinte SHA-256 vérifiée |

Critère de validation supplémentaire : pgweb s'ouvre sur la base choisie et ne répond pas sur une adresse autre que 127.0.0.1.
