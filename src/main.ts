import "./styles/main.css";
import { h } from "./ui";
import { call, onLog, PgStatus } from "./api";

type Page = (root: HTMLElement) => Promise<void | (() => void)>;

const pages: { id: string; label: string; load: () => Promise<{ default: Page }> }[] = [
  { id: "dashboard", label: "Dashboard", load: () => import("./pages/dashboard") },
  { id: "services", label: "Services", load: () => import("./pages/services") },
  { id: "runtimes", label: "Runtime Manager", load: () => import("./pages/runtimes") },
  { id: "projects", label: "Project Manager", load: () => import("./pages/projects") },
  { id: "phoenix", label: "Phoenix Manager", load: () => import("./pages/phoenix") },
  { id: "database", label: "Database Manager", load: () => import("./pages/database") },
  { id: "mix", label: "Mix Manager", load: () => import("./pages/mix") },
  { id: "terminal", label: "Terminal", load: () => import("./pages/terminal") },
  { id: "logs", label: "Logs", load: () => import("./pages/logs") },
  { id: "settings", label: "Settings", load: () => import("./pages/settings") },
];

const app = document.getElementById("app")!;
const main = h("main");
const nav = h("nav", {}, h("div", { class: "brand" }, h("img", { src: "/favicon.svg", alt: "" }), h("div", {}, "MEPPO", h("small", {}, "Control Center"))),
  ...pages.map((p) => h("a", { href: `#${p.id}`, "data-id": p.id, tabindex: 0 }, p.label)),
  h("div", { class: "foot", id: "pgfoot" }, "PostgreSQL…"));
app.append(nav, main);

let cleanup: void | (() => void);
let token = 0;

async function route() {
  const id = location.hash.slice(1) || "dashboard";
  const page = pages.find((p) => p.id === id) ?? pages[0];
  const mine = ++token;
  if (typeof cleanup === "function") cleanup();
  cleanup = undefined;
  nav.querySelectorAll("a").forEach((a) => a.classList.toggle("active", a.getAttribute("data-id") === page.id));
  main.replaceChildren();
  const mod = await page.load();
  if (mine !== token) return;
  try { cleanup = await mod.default(main); }
  catch (e) { main.replaceChildren(h("p", { class: "empty-note" }, `Erreur : ${(e as Error).message}`)); }
}

async function refreshFooter() {
  try {
    const s = await call<PgStatus>("postgres_status");
    document.getElementById("pgfoot")!.textContent = s.running ? `PostgreSQL actif · :${s.port}` : "PostgreSQL arrêté";
  } catch { /* hors application */ }
}

window.addEventListener("hashchange", route);
document.getElementById("app")!.addEventListener("keydown", (e) => {
  const t = e.target as HTMLElement;
  if (e.key === "Enter" && t.tagName === "A") t.click();
});
onLog(() => {});
route();
refreshFooter();
setInterval(refreshFooter, 5000);
