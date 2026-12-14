import { call } from "../api";
import { act, button, field, h, section } from "../ui";

type Settings = Record<string, string>;

export default async function (root: HTMLElement) {
  const s = await call<Settings>("get_settings");
  const input = (key: string) => h("input", { class: "field", value: s[key], "data-key": key });
  const offline = h("input", { type: "checkbox", checked: s.hex_offline === "1", "data-key": "hex_offline" });
  const form = h("div", {},
    field("Dossier des projets", input("projects_dir")),
    field("Port Phoenix par défaut (nouveaux projets)", input("phoenix_default_port")),
    field("Port PostgreSQL (redémarrage requis)", input("pg_port")),
    field("Port pgweb", input("pgweb_port")),
    h("label", { class: "row" }, offline, "Mode Hex hors ligne (utilise le cache embarqué)"));
  const save = button("Enregistrer", (b) => act(b, async () => {
    for (const el of Array.from(form.querySelectorAll<HTMLInputElement>("[data-key]"))) {
      const key = el.dataset.key!;
      const value = el.type === "checkbox" ? (el.checked ? "1" : "0") : el.value.trim();
      if (value !== s[key]) await call("set_setting", { key, value });
    }
  }, "Paramètres enregistrés"), "primary");
  root.replaceChildren(h("h1", {}, "Settings"), h("p", { class: "sub" }, "Préférences de MEPPO. Les chemins système (ProgramData, LocalAppData) ne sont pas modifiables."),
    section("Général", form, h("div", { class: "row end" }, save)));
}
