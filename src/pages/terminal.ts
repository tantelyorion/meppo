import { call, onLog, LogLine, Project } from "../api";
import { act, button, h, section } from "../ui";

export default async function (root: HTMLElement) {
  const projects = await call<Project[]>("list_projects");
  let session: string | null = null;
  const shell = h("select", { class: "field" }, [["powershell", "PowerShell"], ["cmd", "CMD"], ["iex", "IEx (Elixir interactif)"]].map(([v, l]) => h("option", { value: v }, l)));
  const cwd = h("select", { class: "field" }, h("option", { value: "" }, "Dossier des projets"), projects.map((p) => h("option", { value: p.dir }, p.name)));
  const out = h("div", { class: "log", style: "height:420px" });
  const input = h("input", { class: "field", placeholder: "Commande…  (Entrée pour envoyer)", disabled: true });
  const status = h("span", { class: "chip" }, "Aucune session");

  const append = (l: LogLine) => { out.append(h("div", {}, l.line)); out.scrollTop = out.scrollHeight; };
  const send = async () => {
    if (!session || !input.value) return;
    const text = input.value; input.value = "";
    out.append(h("div", { class: "c" }, `> ${text}`));
    await act(null, () => call("terminal_write", { id: session, text }));
  };
  input.addEventListener("keydown", (e) => { if (e.key === "Enter") void send(); });

  const open = button("Ouvrir la session", (b) => act(b, async () => {
    if (session) await call("terminal_close", { id: session });
    out.replaceChildren();
    session = await call<string>("open_terminal", { shell: shell.value, cwd: cwd.value || null });
    status.textContent = `Session ${session}`; input.disabled = false; input.focus();
  }), "primary");
  const close = button("Fermer", (b) => act(b, async () => {
    if (session) await call("terminal_close", { id: session });
    session = null; input.disabled = true; status.textContent = "Aucune session";
  }));

  root.replaceChildren(
    h("h1", {}, "Terminal"),
    h("p", { class: "sub" }, "Le terminal utilise le PATH privé de MEPPO (Erlang, Elixir, PostgreSQL). Le PATH global de Windows n'est jamais modifié."),
    section("Session", h("div", { class: "row" }, h("div", { style: "width:220px" }, shell), h("div", { style: "width:220px" }, cwd), open, close, status), h("div", { style: "margin-top:12px" }, out), h("div", { style: "margin-top:8px" }, input)),
  );
  const off = await onLog((l) => { if (l.category === "terminal") append(l); });
  return () => { off(); if (session) void call("terminal_close", { id: session }).catch(() => {}); };
}
