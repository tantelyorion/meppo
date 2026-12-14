import { call, onLog, LogLine } from "../api";
import { button, h } from "../ui";

export default async function (root: HTMLElement) {
  const cats = await call<string[]>("list_log_categories");
  const sel = h("select", { class: "field" }, h("option", { value: "all" }, "Toutes les catégories"), cats.map((c) => h("option", { value: c }, c)));
  const search = h("input", { class: "field", placeholder: "Rechercher…" });
  const box = h("div", { class: "log", style: "height:calc(100vh - 230px)" });
  let lines: LogLine[] = [];

  const render = () => {
    const q = search.value.toLowerCase();
    box.replaceChildren(...lines.filter((l) => !q || l.line.toLowerCase().includes(q)).map((l) =>
      h("div", {}, h("span", { class: "t" }, l.ts), h("span", { class: "c" }, l.category), l.line)));
    box.scrollTop = box.scrollHeight;
  };
  const load = async () => { lines = await call<LogLine[]>("get_process_logs", { category: sel.value, limit: 1000 }); render(); };
  sel.addEventListener("change", () => { void load(); });
  search.addEventListener("input", render);

  const exportBtn = button("Exporter", () => {
    const text = lines.map((l) => `${l.ts} [${l.category}] ${l.line}`).join("\n");
    const a = h("a", { href: URL.createObjectURL(new Blob([text], { type: "text/plain" })), download: `meppo-${sel.value}.log` });
    a.click();
  });

  root.replaceChildren(
    h("h1", {}, "Logs"),
    h("p", { class: "sub" }, "Journaux en temps réel. Les mots de passe et secrets sont masqués avant l'affichage et l'écriture. Rotation automatique à 5 Mo."),
    h("div", { class: "row", style: "margin-bottom:12px" }, h("div", { style: "width:240px" }, sel), h("div", { style: "flex:1" }, search), exportBtn), box);
  await load();
  return await onLog((l) => {
    if (sel.value !== "all" && sel.value !== l.category) return;
    lines.push(l); if (lines.length > 2000) lines.shift(); render();
  });
}
