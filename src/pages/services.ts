import { call, PgStatus, PortRow } from "../api";
import { act, button, dot, h, section, table } from "../ui";

interface Pgweb { installed: boolean; running: boolean; port: number; url: string }

export default async function (root: HTMLElement) {
  const draw = async () => {
    const [pg, web, ports] = await Promise.all([
      call<PgStatus>("postgres_status"), call<Pgweb>("pgweb_status"), call<PortRow[]>("get_port_status").catch(() => [] as PortRow[]),
    ]);
    const reload = () => { void draw(); };
    root.replaceChildren(
      h("h1", {}, "Services"),
      h("p", { class: "sub" }, "Démarrez et arrêtez les composants gérés par MEPPO. Les ports sont ceux proposés par défaut, pas des ports réservés."),
      section("Services", table(["Service", "État", "Adresse", "Actions"], [
        ["PostgreSQL", dot(pg.running, pg.running ? "En marche" : pg.initialized ? "Arrêté" : "À initialiser"), `127.0.0.1:${pg.port}`,
          h("div", { class: "row" },
            !pg.initialized ? button("Initialiser", (b) => act(b, () => call("postgres_init"), "Cluster initialisé").then(reload), "primary") : null,
            button(pg.running ? "Restart" : "Start", (b) => act(b, () => call(pg.running ? "restart_postgresql" : "start_postgresql"), "OK").then(reload), "primary"),
            pg.running ? button("Stop", (b) => act(b, () => call("stop_postgresql"), "Arrêté").then(reload)) : null,
            !pg.service ? button("Installer comme service Windows", (b) => act(b, () => call("postgres_register_service"), "Service enregistré").then(reload)) : null)],
        ["pgweb", dot(web.running, web.running ? "En marche" : web.installed ? "Arrêté" : "Non installé"), web.url,
          h("div", { class: "row" },
            web.running
              ? [button("Ouvrir", () => { void call("open_path", { target: web.url }); }, "primary"), button("Stop", (b) => act(b, () => call("stop_pgweb"), "pgweb arrêté").then(reload))]
              : button("Start", (b) => act(b, () => call("start_pgweb", { database: null }), "pgweb démarré").then(reload), "primary"))],
      ])),
      section("Ports en écoute", table(["Port", "Service", "Processus", "PID", "Géré par MEPPO"],
        ports.filter((p) => p.watched).map((p) => [p.port, p.service ?? "", p.process, p.pid, p.managed ? "oui" : "non"]))),
      h("p", { class: "empty-note" }, "MEPPO ne termine que les processus qu'il a lancés. Un port occupé par un autre programme doit être libéré depuis ce programme."),
    );
  };
  await draw();
  const t = setInterval(() => { void draw(); }, 8000);
  return () => clearInterval(t);
}
