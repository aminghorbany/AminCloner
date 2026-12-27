# ROADMAP.md â€” AminCloner

## Phase 1: Architecture & Feasibility âœ…
- [x] Define tech stack
- [x] Design isolation strategies
- [x] Database schema
- [x] Process management approach

## Phase 2: Rust Backend & Database âœ…
- [x] SQLite with migrations
- [x] CRUD for applications, instances, backups, settings
- [x] UUID-based identifiers

## Phase 3: Application Registration & Instance Creation âœ…
- [x] Add/remove applications (exe validation)
- [x] Create/rename/duplicate/archive/delete instances
- [x] Profile directory management

## Phase 4: Isolation Engine âœ…
- [x] Strategy A: Profile-based (Electron --user-data-dir)
- [x] Strategy B: Environment redirection (APPDATA, LOCALAPPDATA)
- [x] Strategy C: Sandboxie integration (optional)
- [x] Compatibility detection

## Phase 5: Process Management âœ…
- [x] Launch processes with isolation config
- [x] Track PIDs, detect termination
- [x] Graceful termination
- [x] Multiple simultaneous instances

## Phase 6: React UI âœ…
- [x] Dashboard with stats
- [x] Applications page
- [x] Instances page with cards
- [x] Account Manager
- [x] Backups page
- [x] Settings page
- [x] Dark/Light mode
- [x] Responsive layout

## Phase 7: Electron App Support (Partial)
- [x] Electron detection works for common Electron apps
- [x] Profile-based isolation applies
- [ ] Verify with additional Electron apps
- [ ] Test persistent sessions across restarts

## Phase 8: Testing
- [x] Unit tests for DB operations
- [ ] Integration tests for isolation
- [ ] Test with small test application
- [ ] Multi-instance concurrent launch test

## Phase 9: Build & Delivery
- [x] Tauri build configuration
- [ ] NSIS installer generation
- [ ] Desktop shortcut creation
- [ ] Code signing (if cert available)
- [ ] Portable EXE variant

## Future Enhancements
- [ ] Strategy D: Windows User isolation
- [ ] Import/Export profiles
- [ ] Instance groups & workspaces
- [ ] Auto-update mechanism
- [ ] Plugin system for custom isolation
- [ ] System tray integration
- [ ] Launch history analytics
