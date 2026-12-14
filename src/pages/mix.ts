import { call, onLog, LogLine, Project } from "../api";
import { act, button, h, section, table } from "../ui";

const PRESETS: [string, string][] = [
  ["deps.get", "deps.get"], ["compile", "compile"], ["test", "test"], ["format", "format"],
  ["ecto.create", "ecto.create"], ["ecto.migrate", "ecto.migrate"], ["release", "release"],
];
interface Hist { project?: string; command: string; code?: number; at: string }

export default async function (root: HTMLElement) {
  const projects = await call<Project[]>("list_projects");
  const sel = h("select", { class: "field" }, h("option", { value: "" }, "Dossier des projets"), projects.map((p) => h("option", { value: p.name }, p.name)));
  const cmd = h("input", { class: "field", placeholder: "ex. phx.gen.html Blog Post posts title:string" });
  const out = h("div", { class: "log" });
  const histBox = h("div");
  const append = (l: LogLine) => { out.append(h("div", {}, l.line)); out.scrollTop = out.scrollHeight; };

  const run = (b: HTMLButtonElement | null, text: string) => {
    const args = text.trim().split(/\s+/).filter(Boolean);
    out.append(h("div", { class: "c" }, `$ mix ${text}`));
    return act(b, async () => {
      const r = await call<{ code: number }>("run_mix_command", { project: sel.value || null, args });
      out.append(h("div", { class: "c" }, `(code ${r.code})`));
      await loadHistory();
    });
  };
  async function loadHistory() {
    const hist = await call<Hist[]>("get_mix_history", { limit: 15 });
    histBox.replaceChildren(table(["Commande", "Projet", "Code", "Date"], hist.map((x) => [
      h("a", { href: "#mix", onClick: (e: Event) => { e.preventDefault(); cmd.value = x.command; } }, `mix ${x.command}`),
      x.project ?? "—", x.code ?? "", new Date(x.at).toLocaleString()])));
  }

  root.replaceChildren(
    h("h1", {}, "Mix Manager"),
    h("p", { class: "sub" }, "Les commandes s'exécutent dans le dossier du projet choisi, avec le runtime privé de MEPPO. Aucun shell n'est utilisé."),
    section("Exécuter", h("div", { class: "row" }, h("div", { style: "min-width:200px" }, sel), h("div", { style: "flex:1;min-width:260px" }, cmd), button("Lancer", (b) => { void run(b, cmd.value); }, "primary")),
      h("div", { class: "row", style: "margin-top:10px" }, PRESETS.map(([l, c]) => button(l, (b) => { void run(b, c); })))),
    section("Résultat", out),
    section("Historique", histBox),
  );
  await loadHistory();
  return await onLog((l) => { if (l.category === "mix") append(l); });
}
