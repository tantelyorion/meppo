import { call } from "../api";
import { act, ask, bytes, button, field, h, section, table } from "../ui";

interface Db { name: string; owner: string; size: number }
interface Role { name: string; superuser: boolean; createdb: boolean; login: boolean }
interface Conn { pid: string; database: string; user: string; app: string; state: string }
interface Backup { file: string; name: string; size: number }

export default async function (root: HTMLElement) {
  const draw = async () => {
    let dbs: Db[], roles: Role[], conns: Conn[], backups: Backup[];
    try {
      [dbs, roles, conns, backups] = await Promise.all([
        call<Db[]>("pg_list_databases"), call<Role[]>("pg_list_roles"), call<Conn[]>("pg_connections"), call<Backup[]>("pg_list_backups"),
      ]);
    } catch (e) {
      root.replaceChildren(h("h1", {}, "Database Manager"),
        section("PostgreSQL indisponible", h("p", {}, (e as Error).message), h("p", { class: "empty-note" }, "Démarrez PostgreSQL depuis le Dashboard ou la page Services."),
          button("Réessayer", () => { void draw(); }, "primary")));
      return;
    }
    const reload = () => { void draw(); };
    const newDb = h("input", { class: "field", placeholder: "ma_base" });
    const owner = h("select", { class: "field" }, h("option", { value: "" }, "Propriétaire par défaut"), roles.filter((r) => r.login).map((r) => h("option", { value: r.name }, r.name)));
    const rName = h("input", { class: "field", placeholder: "mon_role" });
    const rPass = h("input", { class: "field", type: "password", placeholder: "8 caractères minimum" });
    const rDb = h("input", { type: "checkbox" });

    root.replaceChildren(
      h("h1", {}, "Database Manager"),
      h("p", { class: "sub" }, "PostgreSQL est administré uniquement par MEPPO. Une base supprimée est d'abord sauvegardée automatiquement."),
      section("pgweb", h("div", { class: "row spread" },
        h("span", {}, "Explorez les tables et lancez des requêtes SQL dans une interface web locale."),
        h("div", { class: "row" },
          button("Lancer et ouvrir pgweb", (b) => act(b, async () => {
            const url = await call<string>("start_pgweb", { database: dbs[0]?.name ?? null }).catch(async (e: Error) => {
              if (/déjà en cours/.test(e.message)) return (await call<{ url: string }>("pgweb_status")).url;
              throw e;
            });
            await call("open_path", { target: url });
          }), "primary"),
          button("Arrêter pgweb", (b) => act(b, () => call("stop_pgweb"), "pgweb arrêté"))))),
      section("Bases de données", table(["Base", "Propriétaire", "Taille", ""], dbs.map((d) => [
        h("strong", {}, d.name), d.owner, bytes(d.size),
        h("div", { class: "row" },
          button("Sauvegarder", (b) => act(b, () => call<string>("pg_backup", { database: d.name }), (f) => `Sauvegarde : ${f}`).then(reload)),
          button("Explorer", (b) => act(b, async () => {
            await call("stop_pgweb");
            await call("open_path", { target: await call<string>("start_pgweb", { database: d.name }) });
          })),
          button("Supprimer", async () => {
            const c = await ask({ title: `Supprimer ${d.name}`, body: "Tapez le nom de la base pour confirmer. Une sauvegarde sera créée avant la suppression.", placeholder: d.name, confirm: "Supprimer", danger: true });
            if (c !== null) await act(null, () => call<string>("pg_drop_database", { name: d.name, confirm: c }), (m) => m).then(reload);
          }, "danger")),
      ]))),
      h("div", { class: "grid" },
        section("Nouvelle base", field("Nom", newDb), field("Propriétaire", owner),
          h("div", { class: "row end" }, button("Créer", (b) => act(b, () => call("pg_create_database", { name: newDb.value, owner: owner.value || null }), "Base créée").then(reload), "primary"))),
        section("Nouvel utilisateur", field("Nom", rName), field("Mot de passe", rPass),
          h("label", { class: "row" }, rDb, "Peut créer des bases"),
          h("div", { class: "row end" }, button("Créer", (b) => act(b, () => call("pg_create_role", { name: rName.value, password: rPass.value, createdb: rDb.checked }), "Utilisateur créé").then(reload), "primary")))),
      section("Utilisateurs", table(["Rôle", "Super-utilisateur", "Crée des bases", "Connexion", ""], roles.map((r) => [
        r.name, r.superuser ? "oui" : "non", r.createdb ? "oui" : "non", r.login ? "oui" : "non",
        r.superuser ? "" : button("Accorder / retirer l'accès…", async () => {
          const db = await ask({ title: `Permissions de ${r.name}`, body: "Nom de la base concernée :", confirm: "Accorder tout", placeholder: dbs[0]?.name });
          if (db) await act(null, () => call("pg_set_permissions", { database: db, role: r.name, grant: true }), "Accès accordé");
        }),
      ]))),
      section("Connexions actives", table(["PID", "Base", "Utilisateur", "Application", "État"], conns.map((c) => [c.pid, c.database, c.user, c.app, c.state]))),
      section("Sauvegardes", table(["Fichier", "Taille", ""], backups.map((b) => [b.name, bytes(b.size),
        button("Restaurer…", async () => {
          const db = await ask({ title: "Restaurer la sauvegarde", body: `Base cible pour ${b.name} (le contenu existant est remplacé) :`, confirm: "Restaurer", danger: true, placeholder: dbs[0]?.name });
          if (db) await act(null, () => call<string>("pg_restore_backup", { database: db, file: b.file }), (m) => m).then(reload);
        }, "danger")]))),
    );
  };
  await draw();
}
