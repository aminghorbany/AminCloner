pub mod launcher;

use std::collections::HashMap;
use std::process::Child;
use crate::isolation::LaunchOptions;

pub struct ProcessManager {
    processes: HashMap<String, Child>,
}

impl ProcessManager {
    pub fn new() -> Self {
        ProcessManager {
            processes: HashMap::new(),
        }
    }

    pub fn launch_mut(&mut self, instance_id: &str, opts: LaunchOptions) -> Result<u32, String> {
        if let Some(child) = self.processes.get(instance_id) {
            let pid = child.id();
            if is_process_alive(pid) {
                return Ok(pid);
            }
        }
        // Remove dead process if exists
        self.processes.remove(instance_id);

        let child = launcher::spawn_process(&opts)?;
        let pid = child.id();
        self.processes.insert(instance_id.to_string(), child);
        Ok(pid)
    }

    pub fn is_running(&self, instance_id: &str) -> bool {
        self.processes.get(instance_id)
            .map(|child| is_process_alive(child.id()))
            .unwrap_or(false)
    }

    pub fn get_pid(&self, instance_id: &str) -> Option<u32> {
        self.processes.get(instance_id)
            .filter(|c| is_process_alive(c.id()))
            .map(|c| c.id())
    }

    pub fn terminate(&mut self, instance_id: &str) -> Result<(), String> {
        if let Some(mut child) = self.processes.remove(instance_id) {
            child.kill().map_err(|e| format!("Failed to terminate: {}", e))?;
            let _ = child.wait();
            Ok(())
        } else {
            Err("Process not tracked".to_string())
        }
    }

    pub fn running_count(&self) -> usize {
        self.processes.values()
            .filter(|child| is_process_alive(child.id()))
            .count()
    }
}

fn is_process_alive(pid: u32) -> bool {
    #[cfg(target_os = "windows")]
    {
        // Use tasklist to check - simple and reliable
        let output = std::process::Command::new("tasklist")
            .args(["/FI", &format!("PID eq {}", pid), "/NH"])
            .output();
        match output {
            Ok(o) => {
                let stdout = String::from_utf8_lossy(&o.stdout);
                stdout.contains(&pid.to_string())
            }
            Err(_) => false,
        }
    }
    #[cfg(not(target_os = "windows"))]
    {
        let _ = pid;
        false
    }
}
