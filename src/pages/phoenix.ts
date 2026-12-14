import { call, LogLine, onLog, Project } from "../api";
import { act, button, dot, h, section, table } from "../ui";

export default async function (root: HTMLElement) {
  const log = h("div", { class: "log" });
  const append = (l: LogLine) => { log.append(h("div", {}, h("span", { class: "t" }, l.ts), l.line)); log.scrollTop = log.scrollHeight; };
  const draw = async () => {
    const list = (await call<Project[]>("list_projects")).filter((p) => p.kind !== "elixir");
    const reload = () => { void draw(); };
    const tbl = table(["Projet", "Adresse", "État", ""], list.map((p) => [
      h("strong", {}, p.name), `http://localhost:${p.port}`, dot(p.running, p.running ? "En cours" : "Arrêté"),
      h("div", { class: "row" },
        p.running
          ? [button("Ouvrir", () => { void call("open_path", { target: `http://localhost:${p.port}` }); }, "primary"), button("Stop", (b) => act(b, () => call("stop_phoenix", { name: p.name }), "Application arrêtée").then(reload))]
          : button("Start", (b) => act(b, () => call<string>("start_phoenix", { name: p.name }), (u) => `Disponible sur ${u}`).then(reload), "primary"),
        p.db_name ? button("ecto.create + migrate", (b) => act(b, async () => {
          await call("run_mix_command", { project: p.name, args: ["ecto.create"] });
          return call("run_mix_command", { project: p.name, args: ["ecto.migrate"] });
        }, "Base prête")) : null),
    ]));
    root.querySelector(".tablehost")?.replaceChildren(tbl);
  };
  root.replaceChildren(
    h("h1", {}, "Phoenix Manager"),
    h("p", { class: "sub" }, "Chaque application tourne comme un processus indépendant (mix phx.server) avec son propre port."),
    section("Applications", h("div", { class: "tablehost" })),
    section("Sortie Phoenix", log),
  );
  (await call<LogLine[]>("get_process_logs", { category: "phoenix", limit: 200 })).forEach(append);
  const off = await onLog((l) => { if (l.category === "phoenix") append(l); });
  await draw();
  const t = setInterval(() => { void draw(); }, 5000);
  return () => { clearInterval(t); off(); };
}
