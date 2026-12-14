import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";

export const inTauri = "__TAURI_INTERNALS__" in window;

export interface Project {
  name: string; kind: string; dir: string; elixir?: string; otp?: string; phoenix?: string;
  db_name?: string; port: number; created_at: string; running: boolean;
}
export interface LogLine { category: string; ts: string; line: string }
export interface PgStatus { initialized: boolean; running: boolean; service: boolean; port: number; host: string }
export interface Versions { otp?: string; elixir?: string; mix?: string; hex?: string; phoenix?: string; postgresql?: string; pgweb?: string }
export interface SystemStatus {
  version: string; cpu: number; mem_used: number; mem_total: number; projects: number; postgres: PgStatus;
  running: { id: string; pid: number; port?: number; label: string }[];
  paths: { install: string; data: string; projects: string };
}
export interface PortRow { port: number; pid: number; process: string; service?: string; managed: boolean; watched: boolean }

/** En navigateur (npm run dev sans Tauri), des données de démonstration s'affichent. */
const demo: Record<string, unknown> = {
  get_system_status: { version: "1.0.0", cpu: 12, mem_used: 6e9, mem_total: 16e9, projects: 2,
    postgres: { initialized: true, running: true, service: true, port: 5432, host: "127.0.0.1" }, running: [],
    paths: { install: "C:\\Program Files\\MEPPO", data: "C:\\ProgramData\\MEPPO", projects: "C:\\Users\\dev\\MEPPO\\Projects" } },
  get_runtime_versions: { otp: "27", elixir: "1.18.1", mix: "1.18.1", hex: "2.1.1", phoenix: "1.7.18", postgresql: "17.2", pgweb: "0.16.2" },
  list_projects: [{ name: "blog", kind: "liveview", dir: "C:\\Users\\dev\\MEPPO\\Projects\\blog", elixir: "1.18.1", otp: "27", phoenix: "1.7.18", db_name: "blog_dev", port: 4000, created_at: new Date().toISOString(), running: false }],
  get_port_status: [{ port: 5432, pid: 4120, process: "postgres.exe", service: "PostgreSQL", managed: false, watched: true }],
  pg_list_databases: [{ name: "blog_dev", owner: "meppo", size: 8_400_000 }],
  pg_list_roles: [{ name: "meppo", superuser: true, createdb: true, login: true }],
  pg_connections: [], pg_list_backups: [], get_process_logs: [], list_log_categories: ["meppo", "postgresql", "phoenix", "mix"],
  get_settings: { projects_dir: "C:\\Users\\dev\\MEPPO\\Projects", phoenix_default_port: "4000", pg_port: "5432", pgweb_port: "8081", hex_offline: "1" },
  pgweb_status: { installed: true, running: false, port: 8081, url: "http://127.0.0.1:8081" },
  get_mix_history: [],
};

export async function call<T>(cmd: string, args: Record<string, unknown> = {}): Promise<T> {
  if (!inTauri) {
    if (cmd in demo) return demo[cmd] as T;
    throw new Error("Disponible uniquement dans l'application MEPPO.");
  }
  try { return await invoke<T>(cmd, args); }
  catch (e) { throw new Error(typeof e === "string" ? e : (e as Error).message ?? String(e)); }
}

export function onLog(cb: (l: LogLine) => void): Promise<() => void> {
  if (!inTauri) return Promise.resolve(() => {});
  return listen<LogLine>("meppo://log", (e) => cb(e.payload));
}
