import { useState, useEffect } from "react";
import { api } from "../api";
import type { Instance, Application } from "../types";
import { Play, Square, MoreVertical, Copy, Archive, Trash2, Monitor } from "lucide-react";

const PRESET_COLORS = ["#6366f1", "#ec4899", "#f59e0b", "#10b981", "#3b82f6", "#8b5cf6", "#ef4444", "#06b6d4"];

export default function Instances() {
  const [instances, setInstances] = useState<Instance[]>([]);
  const [apps, setApps] = useState<Application[]>([]);
  const [showCreate, setShowCreate] = useState(false);
  const [newAppId, setNewAppId] = useState("");
  const [newName, setNewName] = useState("");
  const [newColor, setNewColor] = useState(PRESET_COLORS[0]);
  const [newStrategy, setNewStrategy] = useState("direct");
  const [menuOpen, setMenuOpen] = useState<string | null>(null);
  const [running, setRunning] = useState<Record<string, boolean>>({});

  useEffect(() => {
    load();
    const t = setInterval(refreshStatus, 3000);
    return () => clearInterval(t);
  }, []);

  const load = async () => {
    const list = await api.listInstances();
    setInstances(list);
    setApps(await api.listApplications());
    refreshStatus(list.length ? list : undefined);
  };

  const refreshStatus = async (list?: Instance[]) => {
    const items = list ?? instances;
    const map: Record<string, boolean> = {};
    await Promise.all(
      items.map(async (i) => {
        try {
          const s = await api.getInstanceStatus(i.id);
          map[i.id] = s.is_running;
        } catch {
          map[i.id] = false;
        }
      })
    );
    setRunning(map);
  };

  const createInstance = async () => {
    if (!newAppId || !newName) return;
    try {
      await api.createInstance(newAppId, newName, newColor, newStrategy);
      setShowCreate(false);
      setNewName("");
      await load();
    } catch (e) {
      alert(e);
    }
  };

  const launch = async (id: string) => {
    try {
      await api.launchInstance(id);
      await load();
    } catch (e) {
      alert(e);
    }
  };

  const terminate = async (id: string) => {
    try {
      await api.terminateInstance(id);
    } catch (e) {
      alert(e);
    }
    await load();
  };

  const deleteInstance = async (id: string) => {
    const mode = confirm("Delete data as well? OK = config only, Cancel to abort.");
    try {
      await api.deleteInstance(id, mode);
      await load();
    } catch (e) {
      alert(e);
    }
  };

  const duplicate = async (id: string) => {
    await api.duplicateInstance(id);
    await load();
  };

  const archive = async (id: string, archived: boolean) => {
    await api.archiveInstance(id, archived);
    await load();
  };

  const createShortcut = async (id: string) => {
    try {
      const path = await api.createDesktopShortcut(id);
      alert(`Shortcut created: ${path}`);
    } catch (e) {
      alert(e);
    }
  };

  const getAppName = (appId: string) => apps.find((a) => a.id === appId)?.name || "Unknown";

  return (
    <div>
      <div className="flex justify-between items-center mb-6">
        <h1 className="text-2xl font-bold">Instances</h1>
        <button className="btn-primary flex items-center gap-2" onClick={() => setShowCreate(true)}>
          <Play size={16} /> Create Instance
        </button>
      </div>

      {showCreate && (
        <div className="card mb-4 border-[var(--accent)]">
          <h3 className="font-semibold mb-3">New Instance</h3>
          <div className="grid grid-cols-1 md:grid-cols-2 gap-3">
            <div>
              <label className="text-sm text-[var(--text-secondary)] block mb-1">Application</label>
              <select className="input" value={newAppId} onChange={(e) => setNewAppId(e.target.value)}>
                <option value="">Select application...</option>
                {apps.map((a) => (
                  <option key={a.id} value={a.id}>{a.name}</option>
                ))}
              </select>
            </div>
            <div>
              <label className="text-sm text-[var(--text-secondary)] block mb-1">Instance Name</label>
              <input className="input" placeholder="e.g. Work Account" value={newName} onChange={(e) => setNewName(e.target.value)} />
            </div>
            <div>
              <label className="text-sm text-[var(--text-secondary)] block mb-1">Accent Color</label>
              <div className="flex gap-2">
                {PRESET_COLORS.map((c) => (
                  <button
                    key={c}
                    className={`w-8 h-8 rounded-full border-2 ${newColor === c ? "border-white scale-110" : "border-transparent"}`}
                    style={{ backgroundColor: c }}
                    onClick={() => setNewColor(c)}
                  />
                ))}
              </div>
            </div>
            <div>
              <label className="text-sm text-[var(--text-secondary)] block mb-1">Isolation Strategy</label>
              <select className="input" value={newStrategy} onChange={(e) => setNewStrategy(e.target.value)}>
                <option value="direct">Direct (patched clone / baked isolation)</option>
                <option value="profile">Profile (CLI args)</option>
                <option value="env_redirect">Environment Redirect</option>
              </select>
            </div>
          </div>
          <div className="flex gap-2 mt-4">
            <button className="btn-primary" onClick={createInstance}>Create</button>
            <button className="btn-secondary" onClick={() => setShowCreate(false)}>Cancel</button>
          </div>
        </div>
      )}

      {instances.filter((i) => !i.is_archived).length === 0 ? (
        <div className="card text-center py-12 text-[var(--text-secondary)]">
          No instances yet. Create one from an application.
        </div>
      ) : (
        <div className="grid grid-cols-1 md:grid-cols-2 lg:grid-cols-3 gap-4">
          {instances.filter((i) => !i.is_archived).map((inst) => (
            <div key={inst.id} className="card relative">
              <div className="flex items-start gap-3">
                <div
                  className="w-10 h-10 rounded-lg flex items-center justify-center text-white font-bold shrink-0"
                  style={{ backgroundColor: inst.accent_color }}
                >
                  {inst.display_name.charAt(0).toUpperCase()}
                </div>
                <div className="flex-1 min-w-0">
                  <div className="font-medium text-sm truncate">{inst.display_name}</div>
                  <div className="text-xs text-[var(--text-secondary)]">{getAppName(inst.application_id)}</div>
                  {inst.account_label && (
                    <div className="text-xs mt-1 px-2 py-0.5 rounded-full bg-[var(--accent)]/10 text-[var(--accent)] inline-block">
                      {inst.account_label}
                    </div>
                  )}
                </div>
                <div className="relative">
                  <button
                    className="p-1 hover:bg-[var(--bg-secondary)] rounded"
                    onClick={() => setMenuOpen(menuOpen === inst.id ? null : inst.id)}
                  >
                    <MoreVertical size={16} />
                  </button>
                  {menuOpen === inst.id && (
                    <div className="absolute right-0 top-8 z-10 bg-[var(--bg-card)] border border-[var(--border)] rounded-lg shadow-lg py-1 w-44">
                      <button className="w-full text-left px-3 py-1.5 text-sm hover:bg-[var(--bg-secondary)]" onClick={() => { duplicate(inst.id); setMenuOpen(null); }}>
                        <Copy size={14} className="inline mr-2" /> Duplicate
                      </button>
                      <button className="w-full text-left px-3 py-1.5 text-sm hover:bg-[var(--bg-secondary)]" onClick={() => { createShortcut(inst.id); setMenuOpen(null); }}>
                        <Monitor size={14} className="inline mr-2" /> Desktop Shortcut
                      </button>
                      <button className="w-full text-left px-3 py-1.5 text-sm hover:bg-[var(--bg-secondary)]" onClick={() => { archive(inst.id, true); setMenuOpen(null); }}>
                        <Archive size={14} className="inline mr-2" /> Archive
                      </button>
                      <hr className="my-1 border-[var(--border)]" />
                      <button className="w-full text-left px-3 py-1.5 text-sm text-red-500 hover:bg-red-50 dark:hover:bg-red-900/20" onClick={() => { deleteInstance(inst.id); setMenuOpen(null); }}>
                        <Trash2 size={14} className="inline mr-2" /> Delete
                      </button>
                    </div>
                  )}
                </div>
              </div>
              <div className="mt-3 flex items-center justify-between">
                <span className="text-xs text-[var(--text-secondary)] flex items-center gap-1.5">
                  <span className={`inline-block w-2 h-2 rounded-full ${running[inst.id] ? "bg-green-500" : "bg-gray-400"}`} />
                  {running[inst.id] ? "Running" : (inst.last_launched_at ? new Date(inst.last_launched_at).toLocaleString() : "Not launched")}
                </span>
                <button
                  className={`px-3 py-1 rounded-lg text-xs font-medium ${
                    running[inst.id] ? "bg-red-500/10 text-red-500" : "bg-green-500/10 text-green-500"
                  }`}
                  onClick={() => running[inst.id] ? terminate(inst.id) : launch(inst.id)}
                >
                  {running[inst.id] ? <Square size={12} className="inline mr-1" /> : <Play size={12} className="inline mr-1" />}
                  {running[inst.id] ? "Stop" : "Launch"}
                </button>
              </div>
            </div>
          ))}
        </div>
      )}
    </div>
  );
}
