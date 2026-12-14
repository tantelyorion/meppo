import { call, Project } from "../api";
import { act, ask, button, dot, field, h, section, table } from "../ui";

const KINDS: Record<string, string> = { elixir: "Projet Elixir (mix new)", phoenix: "Phoenix classique", liveview: "Phoenix LiveView", api: "API Phoenix" };

export default async function (root: HTMLElement) {
  const draw = async () => {
    const list = await call<Project[]>("list_projects");
    const reload = () => { void draw(); };
    const name = h("input", { class: "field", placeholder: "mon_app" });
    const kind = h("select", { class: "field" }, Object.entries(KINDS).map(([k, l]) => h("option", { value: k }, l)));
    const ecto = h("input", { type: "checkbox", checked: true });
    const dir = h("input", { class: "field", placeholder: "C:\\chemin\\vers\\projet_existant" });
    const rows = list.map((p) => [
      h("strong", {}, p.name), h("span", { class: "chip" }, KINDS[p.kind] ?? p.kind),
      `Elixir ${p.elixir ?? "?"} · OTP ${p.otp ?? "?"}${p.phoenix ? ` · Phoenix ${p.phoenix}` : ""}`,
      `${p.db_name ?? "—"}`, `:${p.port}`, dot(p.running, p.running ? "En cours" : "Arrêté"),
      h("div", { class: "row" },
        button("Dossier", () => { void call("open_path", { target: p.dir }); }),
        button("Renommer", async () => {
          const n = await ask({ title: "Renommer le projet", body: "Le dossier est renommé. Le nom de l'application OTP dans mix.exs n'est pas modifié.", placeholder: p.name, confirm: "Renommer" });
          if (n) await act(null, () => call("rename_project", { old: p.name, new: n }), "Projet renommé").then(reload);
        }),
        button("Port", async () => {
          const n = await ask({ title: "Port local", body: "Port HTTP utilisé par mix phx.server (config/dev.exs).", placeholder: String(p.port), confirm: "Enregistrer" });
          if (n) await act(null, () => call("set_project_port", { name: p.name, port: Number(n) }), "Port modifié").then(reload);
        }),
        button("Supprimer", async () => {
          const c = await ask({ title: `Supprimer ${p.name}`, body: "Tapez le nom du projet pour confirmer. Les runtimes et les bases PostgreSQL ne sont jamais supprimés.", placeholder: p.name, confirm: "Retirer de MEPPO", danger: true });
          if (c === null) return;
          const files = await ask({ title: "Supprimer aussi les fichiers ?", body: "Cette action efface le dossier du projet sur le disque.", confirm: "Supprimer les fichiers", danger: true, input: false });
          await act(null, () => call("delete_project", { name: p.name, confirm: c, deleteFiles: files !== null }), "Projet supprimé").then(reload);
        }, "danger")),
    ]);
    root.replaceChildren(
      h("h1", {}, "Project Manager"),
      h("p", { class: "sub" }, "Chaque projet garde sa propre fiche : versions, base de données, port local. Les projets sont indépendants les uns des autres."),
      h("div", { class: "grid" },
        section("Nouveau projet", field("Nom (minuscules, chiffres, _)", name), field("Type", kind),
          h("label", { class: "row" }, ecto, "PostgreSQL + Ecto (projets Phoenix)"),
          h("div", { class: "row end" }, button("Créer le projet", (b) => act(b, () => call<string>("create_project", { name: name.value, kind: kind.value, ecto: ecto.checked }), (d) => `Projet créé : ${d}`).then(reload), "primary"))),
        section("Importer un projet existant", field("Dossier contenant mix.exs", dir),
          h("div", { class: "row end" }, button("Importer", (b) => act(b, () => call("import_project", { dir: dir.value }), "Projet importé").then(reload))))),
      section("Projets", table(["Nom", "Type", "Versions", "Base", "Port", "État", ""], rows)),
    );
  };
  await draw();
}
