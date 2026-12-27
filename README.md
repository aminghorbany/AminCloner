# AminCloner

**AminCloner** is a free, open-source Windows tool to run **multiple isolated instances of the same
application at the same time** — each with its own data folder, settings and login session.

Think "run several accounts of the same app side by side": multiple browser profiles, multiple
chat/email/desktop clients, multiple game or tool sessions — without them fighting over a single
shared config.

- 🪶 Tiny native desktop app (Tauri + Rust, ~9 MB, no Electron runtime of its own)
- 🔒 Per-instance data isolation (separate profile directories)
- 🌙 Dark / light UI, 6 pages, desktop shortcuts, backup/restore
- 🆓 MIT licensed, source fully included

---

## ⬇️ Download

Grab the latest build from the **Releases** page:

| File | What it is | Link |
|------|------------|------|
| `AminCloner-portable.zip` | Portable — extract, then run `AminCloner.exe` | [Download](https://github.com/aminghorbany/AminCloner/releases/latest/download/AminCloner-portable.zip) |
| `AminCloner_0.1.0_x64-setup.exe` | NSIS installer (recommended) | [Download](https://github.com/aminghorbany/AminCloner/releases/latest/download/AminCloner_0.1.0_x64-setup.exe) |

> **First run note:** the binary is unsigned, so Windows SmartScreen may warn — choose *Run anyway*.
> The portable build needs the Microsoft **WebView2 Runtime** (preinstalled on Windows 11 / recent
> Windows 10). If it's missing, install it from Microsoft once.

---

## 🚀 Quick start

1. **Add an application** — go to **Applications → Add**, pick the program's `.exe`.
   AminCloner records it and (when possible) its icon.
2. **Create an instance** — go to **Instances → Create Instance**, choose the application, give it a
   name and an accent color, and pick an **isolation strategy** (see below).
3. **Launch** — click **Launch**. A new, independent copy of the app opens with its own data folder.
   Repeat to get as many parallel instances as you want — each remembers its own login.

The Instances page shows a live **Running / Not launched** indicator, so you can Stop a running
instance or relaunch one you closed.

---

## 🧩 Isolation strategies

Different apps locate their data in different ways. Pick the strategy that matches the app:

| Strategy | How it isolates | Best for |
|----------|-----------------|----------|
| **Profile (CLI args)** | Launches the app with `--user-data-dir=<profile>` | Electron / Chromium apps and browsers that honor that flag |
| **Environment Redirect** | Points `APPDATA`, `LOCALAPPDATA`, `USERPROFILE`, `TEMP` to a per-instance folder | Apps that read their data path from environment variables |
| **Direct** | Launches the exe as-is (no flags injected) | Apps that already carry their own isolated data location |

> **Honest limitation:** AminCloner can only isolate apps that *allow* a custom data location.
> A few apps hard-code their data path or use a fixed system-wide lock, and won't run twice this
> way. The general, well-behaved cases (browsers, most Electron apps that accept `--user-data-dir`,
> env-configurable tools) work great.

---

## 🧪 Sample tools included

Two small, self-contained Rust apps are in the repo and are the reference proof that the isolation
mechanism works:

- **CloneDemo** — a tiny GUI that keeps its own persistent launch counter, so you can *see* that
  each instance has separate data.
- **CloneLauncher** — clones any program into N simultaneously-running isolated instances.

```powershell
# build the sample apps (needs Rust + MinGW/MSVC toolchain)
cd CloneDemo    && cargo build --release
cd CloneLauncher && cargo build --release

# example: 3 isolated CloneDemo instances at once
CloneLauncher\target\release\CloneLauncher.exe `
  CloneDemo\target\release\CloneDemo.exe --count 3 --name-prefix user
```

---

## 🏗️ Building from source

Requirements: **Node.js 18+**, **Rust** (MSVC or GNU toolchain), and the **Tauri 2** prerequisites
for Windows.

```bash
npm install
npx tauri build            # produces the portable exe + installers under src-tauri/target/release
```

Project layout:

```
/                     React + TypeScript + Tailwind frontend (src/)
/src-tauri            Rust backend: commands, SQLite, isolation strategies, process launcher
/CloneDemo            sample app (proof of isolation)
/CloneLauncher        generic multi-instance launcher
ARCHITECTURE.md       design notes
ROADMAP.md            planned features
```

---

## 📄 License

Released under the **MIT License** — see [LICENSE](LICENSE).

---

## 🇮🇷 راهنمای سریع (فارسی)

**AminCloner** یک ابزار رایگان و متن‌باز ویندوز برای اجرای **چند نمونه‌ی همزمان و مستقل از یک
برنامه** است؛ هر نمونه دیتا، تنظیمات و لاگین جداگانه‌ی خودش را دارد.

1. از تب **Applications** برنامه‌ی مورد نظر (`.exe`) را اضافه کنید.
2. از تب **Instances** یک اینستنس بسازید و **استراتژی ایزولاسیون** را انتخاب کنید
   (Profile برای برنامه‌های Electron، Environment Redirect برای برنامه‌هایی که مسیر دیتا را از
   متغیرهای محیطی می‌خوانند، Direct برای اجرای مستقیم).
3. روی **Launch** بزنید. هر بار یک نمونه‌ی مستقل با لاگین جدا باز می‌شود.

فایل قابل‌اجرا را از بخش **Releases** دانلود کنید: یا نصبی `AminCloner_0.1.0_x64-setup.exe` و یا پرتابل `AminCloner-portable.zip` (استخراج کنید و `AminCloner.exe` را اجرا کنید). چون باینری امضا نشده
است، ویندوز ممکن است هشدار دهد؛ برای اجرای نسخه‌ی پرتابل به **WebView2 Runtime** مایکروسافت نیاز
است (روی ویندوز ۱۱ معمولاً نصب است).

> نکته‌ی صادقانه: ایزولاسیون فقط برای برنامه‌هایی کار می‌کند که اجازه‌ی تغییر مسیر دیتا را بدهند.
> برنامه‌هایی که مسیر دیتا را قفل کرده‌اند با این روش چند-نمونه‌ای اجرا نمی‌شوند.
