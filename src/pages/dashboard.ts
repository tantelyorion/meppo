import { call, LogLine, SystemStatus, Versions } from "../api";
import { act, bytes, button, dot, h, section } from "../ui";

export default async function (root: HTMLElement) {
  const draw = async () => {
    const [st, v, logs] = await Promise.all([
      call<SystemStatus>("get_system_status"),
      call<Versions>("get_runtime_versions"),
      call<LogLine[]>("get_process_logs", { category: "all", limit: 8 }),
    ]);
    const pg = st.postgres;
    const reload = () => { void draw(); };
    const pgBtns = [
      button("Start PostgreSQL", (b) => act(b, () => call("start_postgresql"), "PostgreSQL démarré").then(reload), "primary"),
      button("Stop", (b) => act(b, () => call("stop_postgresql"), "PostgreSQL arrêté").then(reload)),
      button("Restart", (b) => act(b, () => call("restart_postgresql"), "PostgreSQL redémarré").then(reload)),
    ];
    const ver = (k: keyof Versions) => v[k] ?? "non détecté";
    root.replaceChildren(
      h("h1", {}, "Dashboard"),
      h("p", { class: "sub" }, `MEPPO ${st.version} · environnement Elixir natif, sans Docker ni WSL.`),
      h("div", { class: "hero" },
        h("div", {}, h("h2", {}, pg.running ? "PostgreSQL est en marche" : pg.initialized ? "PostgreSQL est arrêté" : "PostgreSQL n'est pas encore initialisé"),
          h("p", {}, `${pg.host}:${pg.port} · écoute locale uniquement${pg.service ? " · service Windows" : ""}`)),
        h("div", { class: "row" }, ...pgBtns)),
      h("div", { class: "grid" },
        section("Versions", h("dl", { class: "kv" },
          ...(["otp", "elixir", "mix", "hex", "phoenix", "postgresql", "pgweb"] as (keyof Versions)[]).flatMap((k) =>
            [h("dt", {}, k === "otp" ? "Erlang/OTP" : k[0].toUpperCase() + k.slice(1)), h("dd", {}, ver(k))]))),
        section("Actions rapides", h("div", { class: "row" },
          button("Créer un projet Elixir / Phoenix", () => { location.hash = "projects"; }, "primary"),
          button("Ouvrir un terminal", () => { location.hash = "terminal"; }),
          button("Dossier des projets", () => { void call("open_path", { target: st.paths.projects }).catch((e) => act(null, () => Promise.reject(e))); }),
          button("Explorer avec pgweb", () => { location.hash = "database"; }))),
        section("Ressources", h("dl", { class: "kv" },
          h("dt", {}, "Projets"), h("dd", {}, st.projects),
          h("dt", {}, "Processeur"), h("dd", {}, `${st.cpu.toFixed(0)} %`),
          h("dt", {}, "Mémoire"), h("dd", {}, `${bytes(st.mem_used)} / ${bytes(st.mem_total)}`))),
        section("Processus gérés", st.running.length
          ? h("dl", { class: "kv" }, ...st.running.flatMap((p) => [h("dt", {}, p.label), h("dd", {}, dot(true, p.port ? `:${p.port}` : `PID ${p.pid}`))]))
          : h("p", { class: "empty-note" }, "Aucune application Phoenix en cours. Lancez-en une depuis Phoenix Manager."))),
      section("Dernières activités", logs.length
        ? h("div", { class: "log", style: "height:auto;max-height:200px" }, logs.map((l) => h("div", {}, h("span", { class: "t" }, l.ts), h("span", { class: "c" }, l.category), l.line)))
        : h("p", { class: "empty-note" }, "Pas encore d'activité.")),
    );
  };
  await draw();
  const t = setInterval(() => { void draw(); }, 6000);
  return () => clearInterval(t);
}
