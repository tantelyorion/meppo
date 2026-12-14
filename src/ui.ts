type Child = Node | string | number | null | undefined | false;

export function h<K extends keyof HTMLElementTagNameMap>(
  tag: K, props: Record<string, unknown> = {}, ...kids: (Child | Child[])[]
): HTMLElementTagNameMap[K] {
  const el = document.createElement(tag);
  for (const [k, v] of Object.entries(props)) {
    if (v == null || v === false) continue;
    if (k === "class") el.className = String(v);
    else if (k.startsWith("on") && typeof v === "function") el.addEventListener(k.slice(2).toLowerCase(), v as EventListener);
    else if (k === "value") (el as unknown as HTMLInputElement).value = String(v);
    else if (v === true) el.setAttribute(k, "");
    else el.setAttribute(k, String(v));
  }
  for (const c of kids.flat()) {
    if (c == null || c === false) continue;
    el.append(c instanceof Node ? c : document.createTextNode(String(c)));
  }
  return el;
}

export function toast(msg: string, kind: "ok" | "err" = "ok") {
  let box = document.getElementById("toasts");
  if (!box) { box = h("div", { id: "toasts" }); document.body.append(box); }
  const t = h("div", { class: `toast ${kind}`, role: "status" }, msg);
  box.append(t);
  setTimeout(() => t.remove(), kind === "err" ? 9000 : 3500);
}

/** Exécute une action en désactivant le bouton, puis affiche le résultat. */
export async function act<T>(btn: HTMLButtonElement | null, fn: () => Promise<T>, okMsg?: string | ((r: T) => string)): Promise<T | undefined> {
  if (btn) btn.disabled = true;
  try {
    const r = await fn();
    if (okMsg) toast(typeof okMsg === "function" ? okMsg(r) : okMsg);
    return r;
  } catch (e) {
    toast((e as Error).message, "err");
  } finally {
    if (btn) btn.disabled = false;
  }
}

export function button(label: string, onClick: (b: HTMLButtonElement) => void, variant: "primary" | "ghost" | "danger" = "ghost") {
  const b: HTMLButtonElement = h("button", { class: `btn ${variant}`, type: "button", onClick: () => onClick(b) }, label);
  return b;
}

/** Boîte de dialogue : renvoie le texte saisi, ou null si annulé. */
export function ask(o: { title: string; body: string; placeholder?: string; confirm: string; danger?: boolean; input?: boolean }): Promise<string | null> {
  return new Promise((resolve) => {
    const input = h("input", { class: "field", placeholder: o.placeholder ?? "", autofocus: true });
    const close = (v: string | null) => { overlay.remove(); resolve(v); };
    const overlay = h("div", { class: "overlay", onClick: (e: Event) => { if (e.target === overlay) close(null); } },
      h("div", { class: "dialog", role: "dialog", "aria-modal": "true" },
        h("h3", {}, o.title), h("p", {}, o.body),
        o.input === false ? null : input,
        h("div", { class: "row end" },
          button("Annuler", () => close(null)),
          button(o.confirm, () => close(input.value), o.danger ? "danger" : "primary"))));
    document.body.append(overlay);
    input.focus();
    input.addEventListener("keydown", (e) => { if (e.key === "Enter") close(input.value); if (e.key === "Escape") close(null); });
  });
}

export const bytes = (n: number) => n > 1e9 ? `${(n / 1e9).toFixed(1)} Go` : n > 1e6 ? `${(n / 1e6).toFixed(1)} Mo` : `${Math.round(n / 1e3)} Ko`;

export const dot = (on: boolean, label: string) => h("span", { class: `state ${on ? "on" : "off"}` }, h("i"), label);

export function section(title: string, ...kids: (Child | Child[])[]) {
  return h("section", { class: "panel" }, h("h2", {}, title), ...kids);
}

export function table(head: string[], rows: Child[][]) {
  return h("table", {}, h("thead", {}, h("tr", {}, head.map((x) => h("th", {}, x)))),
    h("tbody", {}, rows.length ? rows.map((r) => h("tr", {}, r.map((c) => h("td", {}, c)))) : [h("tr", {}, h("td", { colspan: head.length, class: "empty" }, "Rien à afficher pour l'instant."))]));
}

export function field(label: string, input: HTMLElement) { return h("label", { class: "lbl" }, label, input); }
