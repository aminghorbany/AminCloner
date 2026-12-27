import { useState, useEffect } from "react";
import { api } from "../api";
import { Save } from "lucide-react";

export default function Settings() {
  const [profileDir, setProfileDir] = useState("");
  const [sandboxiePath, setSandboxiePath] = useState("");
  const [autoLaunch, setAutoLaunch] = useState(false);
  const [saved, setSaved] = useState(false);

  useEffect(() => {
    api.getSettings().then((settings) => {
      const map = new Map(settings);
      setProfileDir(map.get("profile_dir") || "");
      setSandboxiePath(map.get("sandboxie_path") || "");
      setAutoLaunch(map.get("auto_launch") === "true");
    });
  }, []);

  const save = async () => {
    await api.updateSetting("profile_dir", profileDir);
    await api.updateSetting("sandboxie_path", sandboxiePath);
    await api.updateSetting("auto_launch", String(autoLaunch));
    setSaved(true);
    setTimeout(() => setSaved(false), 2000);
  };

  return (
    <div>
      <h1 className="text-2xl font-bold mb-6">Settings</h1>

      <div className="max-w-2xl space-y-6">
        <div className="card">
          <h3 className="font-semibold mb-3">Storage</h3>
          <div>
            <label className="text-sm text-[var(--text-secondary)] block mb-1">
              Custom Profile Directory (optional)
            </label>
            <input
              className="input"
              placeholder="Leave empty for default location"
              value={profileDir}
              onChange={(e) => setProfileDir(e.target.value)}
            />
            <p className="text-xs text-[var(--text-secondary)] mt-1">
              Where instance profiles are stored. Default: %APPDATA%/AminCloner/profiles
            </p>
          </div>
        </div>

        <div className="card">
          <h3 className="font-semibold mb-3">Sandboxie Integration</h3>
          <div>
            <label className="text-sm text-[var(--text-secondary)] block mb-1">
              Sandboxie Plus Path
            </label>
            <input
              className="input"
              placeholder="C:\Program Files\Sandboxie-Plus\Start.exe"
              value={sandboxiePath}
              onChange={(e) => setSandboxiePath(e.target.value)}
            />
            <p className="text-xs text-[var(--text-secondary)] mt-1">
              Path to Sandboxie Start.exe for advanced isolation. Leave empty for auto-detect.
            </p>
          </div>
        </div>

        <div className="card">
          <h3 className="font-semibold mb-3">Behavior</h3>
          <label className="flex items-center gap-3 cursor-pointer">
            <input
              type="checkbox"
              checked={autoLaunch}
              onChange={(e) => setAutoLaunch(e.target.checked)}
              className="w-4 h-4 rounded border-[var(--border)]"
            />
            <span className="text-sm">Launch instance on double-click (instead of opening details)</span>
          </label>
        </div>

        <div className="card">
          <h3 className="font-semibold mb-3">About</h3>
          <div className="text-sm text-[var(--text-secondary)] space-y-1">
            <p><strong>AminCloner</strong> v0.1.0</p>
            <p>Universal Windows Multi-Instance & Account Manager</p>
            <p>Built with Tauri 2 + Rust + React</p>
          </div>
        </div>

        <button className="btn-primary flex items-center gap-2" onClick={save}>
          <Save size={16} /> {saved ? "Saved!" : "Save Settings"}
        </button>
      </div>
    </div>
  );
}
