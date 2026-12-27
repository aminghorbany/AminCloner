use rusqlite::{Connection, params};
use std::path::Path;
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use chrono::Utc;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Application {
    pub id: String,
    pub name: String,
    pub executable_path: String,
    pub original_icon_path: Option<String>,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Instance {
    pub id: String,
    pub application_id: String,
    pub display_name: String,
    pub profile_path: String,
    pub icon_path: Option<String>,
    pub accent_color: String,
    pub isolation_strategy: String,
    pub launch_arguments: Option<String>,
    pub environment_variables: Option<String>,
    pub description: Option<String>,
    pub tags: Option<String>,
    pub category: Option<String>,
    pub account_label: Option<String>,
    pub is_archived: bool,
    pub created_at: String,
    pub last_launched_at: Option<String>,
    pub last_pid: Option<u32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Backup {
    pub id: String,
    pub instance_id: String,
    pub backup_path: String,
    pub created_at: String,
    pub size_bytes: i64,
    pub label: Option<String>,
}

pub struct Database {
    conn: Connection,
}

impl Database {
    pub fn new(path: &Path) -> Result<Self, rusqlite::Error> {
        let conn = Connection::open(path)?;
        let db = Database { conn };
        db.run_migrations()?;
        Ok(db)
    }

    fn run_migrations(&self) -> Result<(), rusqlite::Error> {
        self.conn.execute_batch("
            CREATE TABLE IF NOT EXISTS _migrations (
                id INTEGER PRIMARY KEY,
                name TEXT NOT NULL UNIQUE,
                applied_at TEXT NOT NULL
            );
        ")?;

        let migrations: Vec<(&str, &str)> = vec![
            ("001_init", "
                CREATE TABLE IF NOT EXISTS applications (
                    id TEXT PRIMARY KEY,
                    name TEXT NOT NULL,
                    executable_path TEXT NOT NULL,
                    original_icon_path TEXT,
                    created_at TEXT NOT NULL
                );

                CREATE TABLE IF NOT EXISTS instances (
                    id TEXT PRIMARY KEY,
                    application_id TEXT NOT NULL REFERENCES applications(id) ON DELETE CASCADE,
                    display_name TEXT NOT NULL,
                    profile_path TEXT NOT NULL,
                    icon_path TEXT,
                    accent_color TEXT NOT NULL DEFAULT '#6366f1',
                    isolation_strategy TEXT NOT NULL DEFAULT 'profile',
                    launch_arguments TEXT,
                    environment_variables TEXT,
                    description TEXT,
                    tags TEXT,
                    category TEXT,
                    account_label TEXT,
                    is_archived INTEGER NOT NULL DEFAULT 0,
                    created_at TEXT NOT NULL,
                    last_launched_at TEXT,
                    last_pid INTEGER
                );

                CREATE TABLE IF NOT EXISTS backups (
                    id TEXT PRIMARY KEY,
                    instance_id TEXT NOT NULL REFERENCES instances(id) ON DELETE CASCADE,
                    backup_path TEXT NOT NULL,
                    created_at TEXT NOT NULL,
                    size_bytes INTEGER NOT NULL DEFAULT 0,
                    label TEXT
                );

                CREATE TABLE IF NOT EXISTS settings (
                    key TEXT PRIMARY KEY,
                    value TEXT NOT NULL
                );

                CREATE INDEX IF NOT EXISTS idx_instances_app ON instances(application_id);
                CREATE INDEX IF NOT EXISTS idx_backups_instance ON backups(instance_id);
            "),
        ];

        for (name, sql) in migrations {
            let exists: bool = self.conn.query_row(
                "SELECT COUNT(*) > 0 FROM _migrations WHERE name = ?1",
                params![name],
                |row| row.get(0),
            ).unwrap_or(false);

            if !exists {
                self.conn.execute_batch(sql)?;
                self.conn.execute(
                    "INSERT INTO _migrations (name, applied_at) VALUES (?1, ?2)",
                    params![name, Utc::now().to_rfc3339()],
                )?;
            }
        }

        Ok(())
    }

    // Applications
    pub fn list_applications(&self) -> Result<Vec<Application>, rusqlite::Error> {
        let mut stmt = self.conn.prepare(
            "SELECT id, name, executable_path, original_icon_path, created_at FROM applications ORDER BY created_at DESC"
        )?;
        let apps = stmt.query_map([], |row| {
            Ok(Application {
                id: row.get(0)?,
                name: row.get(1)?,
                executable_path: row.get(2)?,
                original_icon_path: row.get(3)?,
                created_at: row.get(4)?,
            })
        })?.collect::<Result<Vec<_>, _>>()?;
        Ok(apps)
    }

    pub fn add_application(&self, name: &str, exe_path: &str, icon_path: Option<&str>) -> Result<Application, rusqlite::Error> {
        let id = Uuid::new_v4().to_string();
        let now = Utc::now().to_rfc3339();
        self.conn.execute(
            "INSERT INTO applications (id, name, executable_path, original_icon_path, created_at) VALUES (?1, ?2, ?3, ?4, ?5)",
            params![id, name, exe_path, icon_path, now],
        )?;
        Ok(Application { id, name: name.to_string(), executable_path: exe_path.to_string(), original_icon_path: icon_path.map(|s| s.to_string()), created_at: now })
    }

    pub fn remove_application(&self, id: &str) -> Result<(), rusqlite::Error> {
        self.conn.execute("DELETE FROM applications WHERE id = ?1", params![id])?;
        Ok(())
    }

    pub fn get_application(&self, id: &str) -> Result<Option<Application>, rusqlite::Error> {
        let mut stmt = self.conn.prepare(
            "SELECT id, name, executable_path, original_icon_path, created_at FROM applications WHERE id = ?1"
        )?;
        let app = stmt.query_row(params![id], |row| {
            Ok(Application {
                id: row.get(0)?,
                name: row.get(1)?,
                executable_path: row.get(2)?,
                original_icon_path: row.get(3)?,
                created_at: row.get(4)?,
            })
        }).ok();
        Ok(app)
    }

    // Instances
    pub fn list_instances(&self) -> Result<Vec<Instance>, rusqlite::Error> {
        let mut stmt = self.conn.prepare("
            SELECT id, application_id, display_name, profile_path, icon_path, accent_color,
                   isolation_strategy, launch_arguments, environment_variables,
                   description, tags, category, account_label, is_archived,
                   created_at, last_launched_at, last_pid
            FROM instances ORDER BY is_archived ASC, created_at DESC
        ")?;
        let instances = stmt.query_map([], |row| {
            Ok(Instance {
                id: row.get(0)?,
                application_id: row.get(1)?,
                display_name: row.get(2)?,
                profile_path: row.get(3)?,
                icon_path: row.get(4)?,
                accent_color: row.get(5)?,
                isolation_strategy: row.get(6)?,
                launch_arguments: row.get(7)?,
                environment_variables: row.get(8)?,
                description: row.get(9)?,
                tags: row.get(10)?,
                category: row.get(11)?,
                account_label: row.get(12)?,
                is_archived: row.get::<_, i32>(13)? != 0,
                created_at: row.get(14)?,
                last_launched_at: row.get(15)?,
                last_pid: row.get(16)?,
            })
        })?.collect::<Result<Vec<_>, _>>()?;
        Ok(instances)
    }

    pub fn list_instances_by_app(&self, app_id: &str) -> Result<Vec<Instance>, rusqlite::Error> {
        let mut stmt = self.conn.prepare("
            SELECT id, application_id, display_name, profile_path, icon_path, accent_color,
                   isolation_strategy, launch_arguments, environment_variables,
                   description, tags, category, account_label, is_archived,
                   created_at, last_launched_at, last_pid
            FROM instances WHERE application_id = ?1 ORDER BY created_at DESC
        ")?;
        let instances = stmt.query_map(params![app_id], |row| {
            Ok(Instance {
                id: row.get(0)?,
                application_id: row.get(1)?,
                display_name: row.get(2)?,
                profile_path: row.get(3)?,
                icon_path: row.get(4)?,
                accent_color: row.get(5)?,
                isolation_strategy: row.get(6)?,
                launch_arguments: row.get(7)?,
                environment_variables: row.get(8)?,
                description: row.get(9)?,
                tags: row.get(10)?,
                category: row.get(11)?,
                account_label: row.get(12)?,
                is_archived: row.get::<_, i32>(13)? != 0,
                created_at: row.get(14)?,
                last_launched_at: row.get(15)?,
                last_pid: row.get(16)?,
            })
        })?.collect::<Result<Vec<_>, _>>()?;
        Ok(instances)
    }

    pub fn get_instance(&self, id: &str) -> Result<Option<Instance>, rusqlite::Error> {
        let mut stmt = self.conn.prepare("
            SELECT id, application_id, display_name, profile_path, icon_path, accent_color,
                   isolation_strategy, launch_arguments, environment_variables,
                   description, tags, category, account_label, is_archived,
                   created_at, last_launched_at, last_pid
            FROM instances WHERE id = ?1
        ")?;
        let inst = stmt.query_row(params![id], |row| {
            Ok(Instance {
                id: row.get(0)?,
                application_id: row.get(1)?,
                display_name: row.get(2)?,
                profile_path: row.get(3)?,
                icon_path: row.get(4)?,
                accent_color: row.get(5)?,
                isolation_strategy: row.get(6)?,
                launch_arguments: row.get(7)?,
                environment_variables: row.get(8)?,
                description: row.get(9)?,
                tags: row.get(10)?,
                category: row.get(11)?,
                account_label: row.get(12)?,
                is_archived: row.get::<_, i32>(13)? != 0,
                created_at: row.get(14)?,
                last_launched_at: row.get(15)?,
                last_pid: row.get(16)?,
            })
        }).ok();
        Ok(inst)
    }

    pub fn create_instance(&self, inst: &Instance) -> Result<(), rusqlite::Error> {
        self.conn.execute("
            INSERT INTO instances (id, application_id, display_name, profile_path, icon_path, accent_color,
                isolation_strategy, launch_arguments, environment_variables, description, tags, category,
                account_label, is_archived, created_at, last_launched_at, last_pid)
            VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12,?13,?14,?15,?16,?17)
        ", params![
            inst.id, inst.application_id, inst.display_name, inst.profile_path,
            inst.icon_path, inst.accent_color, inst.isolation_strategy,
            inst.launch_arguments, inst.environment_variables, inst.description,
            inst.tags, inst.category, inst.account_label,
            inst.is_archived as i32, inst.created_at, inst.last_launched_at, inst.last_pid
        ])?;
        Ok(())
    }

    pub fn update_instance(&self, inst: &Instance) -> Result<(), rusqlite::Error> {
        self.conn.execute("
            UPDATE instances SET display_name=?1, profile_path=?2, icon_path=?3, accent_color=?4,
                isolation_strategy=?5, launch_arguments=?6, environment_variables=?7,
                description=?8, tags=?9, category=?10, account_label=?11, is_archived=?12,
                last_launched_at=?13, last_pid=?14
            WHERE id=?15
        ", params![
            inst.display_name, inst.profile_path, inst.icon_path, inst.accent_color,
            inst.isolation_strategy, inst.launch_arguments, inst.environment_variables,
            inst.description, inst.tags, inst.category, inst.account_label,
            inst.is_archived as i32, inst.last_launched_at, inst.last_pid, inst.id
        ])?;
        Ok(())
    }

    pub fn delete_instance(&self, id: &str) -> Result<(), rusqlite::Error> {
        self.conn.execute("DELETE FROM instances WHERE id = ?1", params![id])?;
        Ok(())
    }

    // Backups
    pub fn list_backups(&self, instance_id: Option<&str>) -> Result<Vec<Backup>, rusqlite::Error> {
        let mut stmt = if let Some(iid) = instance_id {
            self.conn.prepare("SELECT id, instance_id, backup_path, created_at, size_bytes, label FROM backups WHERE instance_id = ?1 ORDER BY created_at DESC")?
        } else {
            self.conn.prepare("SELECT id, instance_id, backup_path, created_at, size_bytes, label FROM backups ORDER BY created_at DESC")?
        };

        let backups = if let Some(iid) = instance_id {
            stmt.query_map(params![iid], |row| Ok(Backup {
                id: row.get(0)?, instance_id: row.get(1)?, backup_path: row.get(2)?,
                created_at: row.get(3)?, size_bytes: row.get(4)?, label: row.get(5)?,
            }))?.collect::<Result<Vec<_>, _>>()?
        } else {
            stmt.query_map([], |row| Ok(Backup {
                id: row.get(0)?, instance_id: row.get(1)?, backup_path: row.get(2)?,
                created_at: row.get(3)?, size_bytes: row.get(4)?, label: row.get(5)?,
            }))?.collect::<Result<Vec<_>, _>>()?
        };
        Ok(backups)
    }

    pub fn add_backup(&self, instance_id: &str, backup_path: &str, size_bytes: i64, label: Option<&str>) -> Result<Backup, rusqlite::Error> {
        let id = Uuid::new_v4().to_string();
        let now = Utc::now().to_rfc3339();
        self.conn.execute(
            "INSERT INTO backups (id, instance_id, backup_path, created_at, size_bytes, label) VALUES (?1,?2,?3,?4,?5,?6)",
            params![id, instance_id, backup_path, now, size_bytes, label],
        )?;
        Ok(Backup { id, instance_id: instance_id.to_string(), backup_path: backup_path.to_string(), created_at: now, size_bytes, label: label.map(|s| s.to_string()) })
    }

    pub fn delete_backup(&self, id: &str) -> Result<(), rusqlite::Error> {
        self.conn.execute("DELETE FROM backups WHERE id = ?1", params![id])?;
        Ok(())
    }

    // Settings
    pub fn get_settings(&self) -> Result<Vec<(String, String)>, rusqlite::Error> {
        let mut stmt = self.conn.prepare("SELECT key, value FROM settings")?;
        let settings = stmt.query_map([], |row| {
            Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
        })?.collect::<Result<Vec<_>, _>>()?;
        Ok(settings)
    }

    pub fn get_setting(&self, key: &str) -> Result<Option<String>, rusqlite::Error> {
        let val = self.conn.query_row(
            "SELECT value FROM settings WHERE key = ?1",
            params![key],
            |row| row.get::<_, String>(0),
        ).ok();
        Ok(val)
    }

    pub fn set_setting(&self, key: &str, value: &str) -> Result<(), rusqlite::Error> {
        self.conn.execute(
            "INSERT INTO settings (key, value) VALUES (?1, ?2) ON CONFLICT(key) DO UPDATE SET value = ?2",
            params![key, value],
        )?;
        Ok(())
    }

    // Stats
    pub fn get_stats(&self) -> Result<(i64, i64, i64), rusqlite::Error> {
        let apps: i64 = self.conn.query_row("SELECT COUNT(*) FROM applications", [], |r| r.get(0))?;
        let instances: i64 = self.conn.query_row("SELECT COUNT(*) FROM instances WHERE is_archived = 0", [], |r| r.get(0))?;
        let running: i64 = 0; // Will be computed from process manager
        Ok((apps, instances, running))
    }
}
