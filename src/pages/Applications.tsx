import { useState, useEffect } from "react";
import { api } from "../api";
import type { Application } from "../types";
import { Plus, Trash2, FolderOpen } from "lucide-react";
import { open } from "@tauri-apps/plugin-dialog";

export default function Applications() {
  const [apps, setApps] = useState<Application[]>([]);
  const [showAdd, setShowAdd] = useState(false);
  const [newName, setNewName] = useState("");
  const [newPath, setNewPath] = useState("");

  useEffect(() => {
    api.listApplications().then(setApps).catch(console.error);
  }, []);

  const browseExe = async () => {
    const selected = await open({
      multiple: false,
      filters: [{ name: "Executable", extensions: ["exe"] }],
    });
    if (selected && typeof selected === "string") {
      setNewPath(selected);
      const fileName = selected.split("\\").pop() || "";
      const nameWithoutExt = fileName.replace(".exe", "");
      if (!newName) setNewName(nameWithoutExt);
    }
  };

  const addApp = async () => {
    if (!newName || !newPath) return;
    try {
      await api.addApplication(newName, newPath);
      setApps(await api.listApplications());
      setShowAdd(false);
      setNewName("");
      setNewPath("");
    } catch (e) {
      alert(e);
    }
  };

  const removeApp = async (id: string) => {
    if (!confirm("Remove this application? Existing instances will remain.")) return;
    await api.removeApplication(id);
    setApps(await api.listApplications());
  };

  return (
    <div>
      <div className="flex justify-between items-center mb-6">
        <h1 className="text-2xl font-bold">Applications</h1>
        <button className="btn-primary flex items-center gap-2" onClick={() => setShowAdd(true)}>
          <Plus size={16} /> Add Application
        </button>
      </div>

      {showAdd && (
        <div className="card mb-4 border-[var(--accent)]">
          <h3 className="font-semibold mb-3">Add New Application</h3>
          <div className="space-y-3">
            <div>
              <label className="text-sm text-[var(--text-secondary)] block mb-1">Name</label>
              <input
                className="input"
                placeholder="e.g. QwenWork"
                value={newName}
                onChange={(e) => setNewName(e.target.value)}
              />
            </div>
            <div>
              <label className="text-sm text-[var(--text-secondary)] block mb-1">Executable Path</label>
              <div className="flex gap-2">
                <input
                  className="input flex-1"
                  placeholder="C:\Program Files\App\App.exe"
                  value={newPath}
                  onChange={(e) => setNewPath(e.target.value)}
                />
                <button className="btn-secondary flex items-center gap-1" onClick={browseExe}>
                  <FolderOpen size={16} /> Browse
                </button>
              </div>
            </div>
            <div className="flex gap-2">
              <button className="btn-primary" onClick={addApp}>Add</button>
              <button className="btn-secondary" onClick={() => setShowAdd(false)}>Cancel</button>
            </div>
          </div>
        </div>
      )}

      {apps.length === 0 ? (
        <div className="card text-center py-12 text-[var(--text-secondary)]">
          No applications registered. Click "Add Application" to get started.
        </div>
      ) : (
        <div className="grid grid-cols-1 md:grid-cols-2 gap-4">
          {apps.map((app) => (
            <div key={app.id} className="card">
              <div className="flex items-start justify-between">
                <div className="flex items-center gap-3">
                  <div className="w-10 h-10 rounded-lg bg-[var(--accent)]/10 flex items-center justify-center">
                    <span className="text-[var(--accent)] font-bold text-sm">
                      {app.name.charAt(0).toUpperCase()}
                    </span>
                  </div>
                  <div>
                    <div className="font-semibold">{app.name}</div>
                    <div className="text-xs text-[var(--text-secondary)] truncate max-w-[250px]">
                      {app.executable_path}
                    </div>
                  </div>
                </div>
                <button
                  className="text-red-400 hover:text-red-600 p-1"
                  onClick={() => removeApp(app.id)}
                >
                  <Trash2 size={16} />
                </button>
              </div>
              <div className="mt-3 text-xs text-[var(--text-secondary)]">
                Added: {new Date(app.created_at).toLocaleDateString()}
              </div>
            </div>
          ))}
        </div>
      )}
    </div>
  );
}
