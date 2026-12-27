import { useState, useEffect } from "react";
import { api } from "../api";
import type { Backup, Instance } from "../types";
import { Archive, RotateCcw, Trash2, Plus } from "lucide-react";

export default function Backups() {
  const [backups, setBackups] = useState<Backup[]>([]);
  const [instances, setInstances] = useState<Instance[]>([]);
  const [showCreate, setShowCreate] = useState(false);
  const [selectedInstance, setSelectedInstance] = useState("");
  const [label, setLabel] = useState("");

  useEffect(() => {
    load();
  }, []);

  const load = async () => {
    setBackups(await api.listBackups());
    setInstances(await api.listInstances());
  };

  const createBackup = async () => {
    if (!selectedInstance) return;
    try {
      await api.createBackup(selectedInstance, label || undefined);
      setShowCreate(false);
      setSelectedInstance("");
      setLabel("");
      await load();
    } catch (e) {
      alert(e);
    }
  };

  const restore = async (id: string) => {
    if (!confirm("Restore this backup? Current profile data will be replaced.")) return;
    try {
      await api.restoreBackup(id);
      alert("Backup restored successfully.");
    } catch (e) {
      alert(e);
    }
  };

  const deleteBackup = async (id: string) => {
    if (!confirm("Delete this backup permanently?")) return;
    await api.deleteBackup(id);
    await load();
  };

  const formatSize = (bytes: number) => {
    if (bytes < 1024) return `${bytes} B`;
    if (bytes < 1024 * 1024) return `${(bytes / 1024).toFixed(1)} KB`;
    return `${(bytes / (1024 * 1024)).toFixed(1)} MB`;
  };

  const getInstanceName = (id: string) => instances.find((i) => i.id === id)?.display_name || "Unknown";

  return (
    <div>
      <div className="flex justify-between items-center mb-6">
        <h1 className="text-2xl font-bold">Backups</h1>
        <button className="btn-primary flex items-center gap-2" onClick={() => setShowCreate(true)}>
          <Plus size={16} /> Create Backup
        </button>
      </div>

      {showCreate && (
        <div className="card mb-4 border-[var(--accent)]">
          <h3 className="font-semibold mb-3">New Backup</h3>
          <div className="grid grid-cols-1 md:grid-cols-2 gap-3">
            <div>
              <label className="text-sm text-[var(--text-secondary)] block mb-1">Instance</label>
              <select className="input" value={selectedInstance} onChange={(e) => setSelectedInstance(e.target.value)}>
                <option value="">Select instance...</option>
                {instances.filter((i) => !i.is_archived).map((i) => (
                  <option key={i.id} value={i.id}>{i.display_name}</option>
                ))}
              </select>
            </div>
            <div>
              <label className="text-sm text-[var(--text-secondary)] block mb-1">Label (optional)</label>
              <input className="input" placeholder="e.g. Before update" value={label} onChange={(e) => setLabel(e.target.value)} />
            </div>
          </div>
          <div className="flex gap-2 mt-4">
            <button className="btn-primary" onClick={createBackup}>Create</button>
            <button className="btn-secondary" onClick={() => setShowCreate(false)}>Cancel</button>
          </div>
        </div>
      )}

      {backups.length === 0 ? (
        <div className="card text-center py-12 text-[var(--text-secondary)]">
          No backups yet. Create a backup to preserve instance data.
        </div>
      ) : (
        <div className="space-y-3">
          {backups.map((b) => (
            <div key={b.id} className="card flex items-center gap-4">
              <div className="w-10 h-10 rounded-lg bg-amber-500/10 flex items-center justify-center">
                <Archive size={20} className="text-amber-500" />
              </div>
              <div className="flex-1">
                <div className="font-medium text-sm">{b.label || getInstanceName(b.instance_id)}</div>
                <div className="text-xs text-[var(--text-secondary)]">
                  {new Date(b.created_at).toLocaleString()} &middot; {formatSize(b.size_bytes)}
                </div>
              </div>
              <button className="btn-secondary !px-3 !py-1.5 text-xs flex items-center gap-1" onClick={() => restore(b.id)}>
                <RotateCcw size={14} /> Restore
              </button>
              <button className="p-1.5 text-red-400 hover:text-red-600" onClick={() => deleteBackup(b.id)}>
                <Trash2 size={16} />
              </button>
            </div>
          ))}
        </div>
      )}
    </div>
  );
}
