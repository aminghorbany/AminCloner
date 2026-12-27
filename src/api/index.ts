import { invoke } from "@tauri-apps/api/core";
import type { Application, Instance, Backup, DashboardStats, ExeInfo, InstanceStatus } from "../types";

export const api = {
  // Applications
  listApplications: () => invoke<Application[]>("list_applications"),
  addApplication: (name: string, executablePath: string) =>
    invoke<Application>("add_application", { name, executablePath }),
  removeApplication: (id: string) => invoke<void>("remove_application", { id }),
  getExeInfo: (exePath: string) => invoke<ExeInfo>("get_application_exe_info", { exePath }),

  // Instances
  listInstances: () => invoke<Instance[]>("list_instances"),
  listInstancesByApp: (applicationId: string) =>
    invoke<Instance[]>("list_instances_by_app", { applicationId }),
  createInstance: (applicationId: string, displayName: string, accentColor?: string, isolationStrategy?: string, accountLabel?: string) =>
    invoke<Instance>("create_instance", { applicationId, displayName, accentColor, isolationStrategy, accountLabel }),
  updateInstance: (instance: Instance) => invoke<Instance>("update_instance", { instance }),
  deleteInstance: (id: string, deleteData: boolean) => invoke<void>("delete_instance", { id, deleteData }),
  duplicateInstance: (id: string) => invoke<Instance>("duplicate_instance", { id }),
  archiveInstance: (id: string, archived: boolean) => invoke<void>("archive_instance", { id, archived }),
  launchInstance: (id: string) => invoke<number>("launch_instance", { id }),
  getInstanceStatus: (id: string) => invoke<InstanceStatus>("get_instance_status", { id }),
  terminateInstance: (id: string) => invoke<void>("terminate_instance", { id }),

  // Backups
  createBackup: (instanceId: string, label?: string) =>
    invoke<Backup>("create_backup", { instanceId, label }),
  listBackups: (instanceId?: string) => invoke<Backup[]>("list_backups", { instanceId }),
  restoreBackup: (backupId: string) => invoke<void>("restore_backup", { backupId }),
  deleteBackup: (id: string) => invoke<void>("delete_backup", { id }),

  // Settings
  getSettings: () => invoke<[string, string][]>("get_settings"),
  updateSetting: (key: string, value: string) => invoke<void>("update_setting", { key, value }),
  getDashboardStats: () => invoke<DashboardStats>("get_dashboard_stats"),

  // Shortcuts
  createDesktopShortcut: (instanceId: string) => invoke<string>("create_desktop_shortcut", { instanceId }),
};
