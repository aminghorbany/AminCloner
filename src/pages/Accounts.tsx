import { useState, useEffect } from "react";
import { api } from "../api";
import type { Instance } from "../types";
import { Users, Play } from "lucide-react";

export default function Accounts() {
  const [instances, setInstances] = useState<Instance[]>([]);

  useEffect(() => {
    api.listInstances().then(setInstances).catch(console.error);
  }, []);

  const groups = instances.reduce((acc, inst) => {
    const label = inst.account_label || "Unassigned";
    if (!acc[label]) acc[label] = [];
    acc[label].push(inst);
    return acc;
  }, {} as Record<string, Instance[]>);

  return (
    <div>
      <h1 className="text-2xl font-bold mb-6">Account Manager</h1>
      <p className="text-sm text-[var(--text-secondary)] mb-6">
        Instances organized by account labels. Each account maps to its own persistent profile.
      </p>

      {Object.keys(groups).length === 0 ? (
        <div className="card text-center py-12 text-[var(--text-secondary)]">
          No instances. Create instances with account labels to organize them here.
        </div>
      ) : (
        <div className="space-y-6">
          {Object.entries(groups).map(([label, items]) => (
            <div key={label}>
              <h2 className="text-lg font-semibold flex items-center gap-2 mb-3">
                <Users size={18} className="text-[var(--accent)]" />
                {label}
              </h2>
              <div className="grid grid-cols-1 md:grid-cols-2 lg:grid-cols-3 gap-3">
                {items.map((inst) => (
                  <div key={inst.id} className="card flex items-center gap-3">
                    <div
                      className="w-8 h-8 rounded-lg flex items-center justify-center text-white text-xs font-bold"
                      style={{ backgroundColor: inst.accent_color }}
                    >
                      {inst.display_name.charAt(0)}
                    </div>
                    <div className="flex-1 min-w-0">
                      <div className="text-sm font-medium truncate">{inst.display_name}</div>
                      <div className="text-xs text-[var(--text-secondary)]">
                        Strategy: {inst.isolation_strategy}
                      </div>
                    </div>
                    <button
                      className="p-1.5 rounded-lg bg-green-500/10 text-green-500 hover:bg-green-500/20"
                      onClick={() => api.launchInstance(inst.id).catch(alert)}
                    >
                      <Play size={14} />
                    </button>
                  </div>
                ))}
              </div>
            </div>
          ))}
        </div>
      )}
    </div>
  );
}
