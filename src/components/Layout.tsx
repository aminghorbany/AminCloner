import { ReactNode } from "react";
import { useLocation, useNavigate } from "react-router-dom";
import {
  LayoutDashboard,
  AppWindow,
  Boxes,
  Users,
  Archive,
  Settings,
  Sun,
  Moon,
} from "lucide-react";

interface Props {
  children: ReactNode;
  dark: boolean;
  onToggleTheme: () => void;
}

const navItems = [
  { path: "/", label: "Dashboard", icon: LayoutDashboard },
  { path: "/applications", label: "Applications", icon: AppWindow },
  { path: "/instances", label: "Instances", icon: Boxes },
  { path: "/accounts", label: "Accounts", icon: Users },
  { path: "/backups", label: "Backups", icon: Archive },
  { path: "/settings", label: "Settings", icon: Settings },
];

export default function Layout({ children, dark, onToggleTheme }: Props) {
  const location = useLocation();
  const navigate = useNavigate();

  return (
    <div className="flex h-screen bg-[var(--bg-primary)]">
      {/* Sidebar */}
      <aside className="w-56 flex flex-col border-r border-[var(--border)] bg-[var(--bg-secondary)]/50">
        <div className="p-4 flex items-center gap-2">
          <div className="w-8 h-8 rounded-lg bg-[var(--accent)] flex items-center justify-center">
            <Boxes size={18} className="text-white" />
          </div>
          <span className="font-semibold text-sm">AminCloner</span>
        </div>

        <nav className="flex-1 px-3 space-y-1">
          {navItems.map((item) => (
            <button
              key={item.path}
              onClick={() => navigate(item.path)}
              className={`sidebar-item w-full ${location.pathname === item.path ? "active" : ""}`}
            >
              <item.icon size={18} />
              <span>{item.label}</span>
            </button>
          ))}
        </nav>

        <div className="p-3 border-t border-[var(--border)]">
          <button onClick={onToggleTheme} className="sidebar-item w-full">
            {dark ? <Sun size={18} /> : <Moon size={18} />}
            <span>{dark ? "Light Mode" : "Dark Mode"}</span>
          </button>
        </div>
      </aside>

      {/* Main Content */}
      <main className="flex-1 overflow-auto">
        <div className="p-6">{children}</div>
      </main>
    </div>
  );
}
