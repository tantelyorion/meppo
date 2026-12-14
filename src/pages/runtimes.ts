import { call, Versions } from "../api";
import { act, button, h, section, table, toast } from "../ui";

export default async function (root: HTMLElement) {
  const v = await call<Versions>("get_runtime_versions");
  const out = h("div", { class: "empty-note" });
  const row = (name: string, value?: string, extra?: HTMLElement | null) => [name, value ?? "non détecté", extra ?? ""];
  const check = button("Vérifier OTP / Elixir", (b) => act(b, async () => {
    if (!v.otp || !v.elixir) throw new Error("OTP ou Elixir non détecté.");
    const r = await call<{ compatible: boolean }>("check_compatibility", { otp: v.otp, elixir: v.elixir });
    out.textContent = r.compatible ? `OTP ${v.otp} et Elixir ${v.elixir} sont compatibles.` : `OTP ${v.otp} n'est pas listé comme compatible avec Elixir ${v.elixir}.`;
  }));
  root.replaceChildren(
    h("h1", {}, "Runtime Manager"),
    h("p", { class: "sub" }, "Les runtimes sont embarqués dans l'installation. Une mise à jour incompatible ne remplace jamais un runtime qui fonctionne."),
    section("Composants", table(["Composant", "Version", ""], [
      row("Erlang/OTP", v.otp), row("Elixir", v.elixir), row("Mix", v.mix),
      row("Hex", v.hex, button("Installer depuis l'archive embarquée", (b) => act(b, () => call("install_runtime", { component: "hex" }), "Hex installé"))),
      row("Phoenix (phx_new)", v.phoenix, button("Installer depuis l'archive embarquée", (b) => act(b, () => call("install_runtime", { component: "phoenix" }), "Phoenix installé"))),
      row("PostgreSQL", v.postgresql), row("pgweb", v.pgweb),
    ])),
    section("Compatibilité", h("div", { class: "row" }, check), out),
    section("Mises à jour", button("Rechercher", (b) => act(b, async () => {
      const r = await call<{ note: string }>("check_updates");
      toast(r.note);
    }))),
  );
}
