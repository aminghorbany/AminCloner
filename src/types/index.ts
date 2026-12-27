export interface Application {
  id: string;
  name: string;
  executable_path: string;
  original_icon_path: string | null;
  created_at: string;
}

export interface Instance {
  id: string;
  application_id: string;
  display_name: string;
  profile_path: string;
  icon_path: string | null;
  accent_color: string;
  isolation_strategy: string;
  launch_arguments: string | null;
  environment_variables: string | null;
  description: string | null;
  tags: string | null;
  category: string | null;
  account_label: string | null;
  is_archived: boolean;
  created_at: string;
  last_launched_at: string | null;
  last_pid: number | null;
}

export interface Backup {
  id: string;
  instance_id: string;
  backup_path: string;
  created_at: string;
  size_bytes: number;
  label: string | null;
}

export interface DashboardStats {
  total_applications: number;
  total_instances: number;
  running_instances: number;
}

export interface ExeInfo {
  file_name: string;
  version: string | null;
  company: string | null;
  description: string | null;
  icon_base64: string | null;
}

export interface InstanceStatus {
  instance_id: string;
  is_running: boolean;
  pid: number | null;
}
