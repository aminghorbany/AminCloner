import { useState, useEffect } from "react";
import { api } from "../api";
import type { DashboardStats, Instance } from "../types";
import { Play, Activity, AppWindow, Boxes } from "lucide-react";

export default function Dashboard() {
  const [stats, setStats] = useState<DashboardStats | null>(null);
  const [recentInstances, setRecentInstances] = useState<Instance[]>([]);

  useEffect(() => {
    api.getDashboardStats().then(setStats).catch(console.error);
    api.listInstances().then((instances) => {
      const sorted = instances
        .filter((i) => !i.is_archived)
        .sort((a, b) => (b.last_launched_at || b.created_at).localeCompare(a.last_launched_at || a.created_at));
      setRecentInstances(sorted.slice(0, 6));
    }).catch(console.error);
  }, []);

  return (
    <div>
      <h1 className="text-2xl font-bold mb-6">Dashboard</h1>

      {/* Stats Grid */}
      <div className="grid grid-cols-1 md:grid-cols-3 gap-4 mb-8">
        <div className="card flex items-center gap-4">
          <div className="w-12 h-12 rounded-xl bg-blue-500/10 flex items-center justify-center">
            <AppWindow size={24} className="text-blue-500" />
          </div>
          <div>
            <div className="text-2xl font-bold">{stats?.total_applications ?? 0}</div>
            <div className="text-sm text-[var(--text-secondary)]">Applications</div>
          </div>
        </div>
        <div className="card flex items-center gap-4">
          <div className="w-12 h-12 rounded-xl bg-purple-500/10 flex items-center justify-center">
            <Boxes size={24} className="text-purple-500" />
          </div>
          <div>
            <div className="text-2xl font-bold">{stats?.total_instances ?? 0}</div>
            <div className="text-sm text-[var(--text-secondary)]">Instances</div>
          </div>
        </div>
        <div className="card flex items-center gap-4">
          <div className="w-12 h-12 rounded-xl bg-green-500/10 flex items-center justify-center">
            <Activity size={24} className="text-green-500" />
          </div>
          <div>
            <div className="text-2xl font-bold">{stats?.running_instances ?? 0}</div>
            <div className="text-sm text-[var(--text-secondary)]">Running</div>
          </div>
        </div>
      </div>

      {/* Recent Instances */}
      <h2 className="text-lg font-semibold mb-4">Recent Instances</h2>
      {recentInstances.length === 0 ? (
        <div className="card text-center py-12 text-[var(--text-secondary)]">
          No instances yet. Add an application and create your first instance.
        </div>
      ) : (
        <div className="grid grid-cols-1 md:grid-cols-2 lg:grid-cols-3 gap-3">
          {recentInstances.map((inst) => (
            <div key={inst.id} className="card flex items-center gap-3">
              <div
                className="w-10 h-10 rounded-lg flex items-center justify-center text-white text-sm font-bold"
                style={{ backgroundColor: inst.accent_color }}
              >
                {inst.display_name.charAt(0).toUpperCase()}
              </div>
              <div className="flex-1 min-w-0">
                <div className="font-medium text-sm truncate">{inst.display_name}</div>
                <div className="text-xs text-[var(--text-secondary)]">
                  {inst.last_launched_at ? `Last: ${new Date(inst.last_launched_at).toLocaleString()}` : "Never launched"}
                </div>
              </div>
              <button
                className="btn-primary !px-3 !py-1.5 text-xs"
                onClick={() => api.launchInstance(inst.id).catch(alert)}
              >
                <Play size={14} />
              </button>
            </div>
          ))}
        </div>
      )}
    </div>
  );
}
