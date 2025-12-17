# Tasks: 智录屏 (Auto-Camera Screen Recorder)

**Input**: Design documents from `/specs/001-auto-camera-recorder/`
**Prerequisites**: plan.md, spec.md, research.md, data-model.md, contracts/tauri-ipc.md

**Organization**: Tasks are grouped by user story to enable independent implementation and testing of each story.

## Format: `[ID] [P?] [Story] Description`

- **[P]**: Can run in parallel (different files, no dependencies)
- **[Story]**: Which user story this task belongs to (e.g., US1, US2, US3)
- Include exact file paths in descriptions

## Path Conventions

- **Rust Backend**: `src-tauri/src/`
- **Frontend**: `src/`
- **Tests**: `tests/rust/`, `tests/e2e/`

---

## Phase 1: Setup (Shared Infrastructure)

**Purpose**: Project initialization and Tauri + React project structure

- [ ] T001 Initialize Tauri 2.0 project with React template at repository root
- [ ] T002 [P] Configure Cargo.toml with dependencies: ffmpeg-next, cpal, windows-rs, serde, tokio in src-tauri/Cargo.toml
- [ ] T003 [P] Configure package.json with React 18, Tailwind CSS, shadcn/ui dependencies
- [ ] T004 [P] Setup Tailwind CSS and shadcn/ui configuration in src/
- [ ] T005 [P] Configure tauri.conf.json with app metadata, window settings, and permissions
- [ ] T006 [P] Setup ESLint and Prettier for frontend in root config files
- [ ] T007 [P] Setup rustfmt and clippy configuration in src-tauri/
- [ ] T008 Create Rust module structure: capture/, events/, audio/, project/, camera/, export/ in src-tauri/src/

---

## Phase 2: Foundational (Blocking Prerequisites)

**Purpose**: Core infrastructure that MUST be complete before ANY user story can be implemented

**CRITICAL**: No user story work can begin until this phase is complete

### Core Types and Error Handling

- [ ] T009 Define core Rust types (Project, Event, WindowInfo, etc.) in src-tauri/src/types.rs
- [ ] T010 [P] Define frontend TypeScript types matching Rust types in src/types/index.ts
- [ ] T011 [P] Implement error types and error handling utilities in src-tauri/src/error.rs
- [ ] T012 [P] Setup Tauri command infrastructure in src-tauri/src/commands.rs

### Platform Abstraction Layer

- [ ] T013 Create screen capture trait and abstraction in src-tauri/src/capture/mod.rs
- [ ] T014 [P] Implement Windows Graphics Capture backend in src-tauri/src/capture/windows.rs
- [ ] T015 [P] Implement macOS ScreenCaptureKit backend in src-tauri/src/capture/macos.rs

### Event System

- [ ] T016 Create event track types and JSONL serialization in src-tauri/src/events/mod.rs
- [ ] T017 [P] Implement mouse event capture for Windows in src-tauri/src/events/mouse_windows.rs
- [ ] T018 [P] Implement mouse event capture for macOS in src-tauri/src/events/mouse_macos.rs
- [ ] T019 Implement window geometry tracking in src-tauri/src/events/window.rs

### Project Storage

- [ ] T020 Implement project directory structure and schema in src-tauri/src/project/schema.rs
- [ ] T021 Implement project storage operations (create, read, update, delete) in src-tauri/src/project/storage.rs
- [ ] T022 [P] Implement JSONL event track writer in src-tauri/src/project/event_writer.rs

### Frontend Foundation

- [ ] T023 Create Tauri IPC bridge service in src/services/tauri-bridge.ts
- [ ] T024 [P] Create Zustand project store in src/services/project-store.ts
- [ ] T025 [P] Setup React Router with pages structure in src/App.tsx
- [ ] T026 [P] Create base layout component in src/components/layout.tsx

**Checkpoint**: Foundation ready - user story implementation can now begin

---

## Phase 3: User Story 6 - First-Time Setup with Permissions (Priority: P1)

**Goal**: New macOS users can grant necessary permissions through guided setup

**Independent Test**: Launch app on fresh macOS, verify permission detection and guidance to enable Screen Recording permission

**Why first**: Permissions MUST work before recording can begin (blocking dependency for US1)

### Implementation for User Story 6

- [ ] T027 [P] [US6] Implement macOS permission detection in src-tauri/src/permissions/mod.rs
- [ ] T028 [P] [US6] Implement permission request and settings opener in src-tauri/src/permissions/macos.rs
- [ ] T029 [US6] Implement check_permissions IPC command in src-tauri/src/commands.rs
- [ ] T030 [US6] Implement request_permission IPC command in src-tauri/src/commands.rs
- [ ] T031 [US6] Implement open_permission_settings IPC command in src-tauri/src/commands.rs
- [ ] T032 [P] [US6] Create permission status hook in src/hooks/use-permissions.ts
- [ ] T033 [US6] Create permission setup UI component in src/components/permissions/permission-setup.tsx
- [ ] T034 [US6] Integrate permission check into app startup flow in src/App.tsx

**Checkpoint**: macOS users can grant permissions through guided setup

---

## Phase 4: User Story 1 - Record a Window and Auto-Generate Promotional Video (Priority: P1)

**Goal**: Record a window and auto-generate polished video with camera-follow, cursor effects, and template

**Independent Test**: Select any window, record for 30 seconds with mouse movements/clicks, stop, verify preview loads in <3s, export produces professional video with smooth camera follow

**Why this priority**: Core value proposition - recording to exportable video in single flow

### Recording Infrastructure for User Story 1

- [ ] T035 [US1] Implement list_windows IPC command with thumbnails in src-tauri/src/commands.rs
- [ ] T036 [US1] Implement get_window_thumbnail IPC command in src-tauri/src/commands.rs
- [ ] T037 [US1] Create window picker UI component in src/components/window-picker/window-picker.tsx
- [ ] T038 [P] [US1] Create window list item component with thumbnail in src/components/window-picker/window-item.tsx
- [ ] T039 [P] [US1] Create window search/filter functionality in src/components/window-picker/window-search.tsx

### Recording Control for User Story 1

- [ ] T040 [US1] Implement recording state machine in src-tauri/src/capture/recording_state.rs
- [ ] T041 [US1] Implement start_recording IPC command in src-tauri/src/commands.rs
- [ ] T042 [US1] Implement stop_recording IPC command in src-tauri/src/commands.rs
- [ ] T043 [US1] Implement get_recording_status IPC command in src-tauri/src/commands.rs
- [ ] T044 [US1] Implement recording tick event emission in src-tauri/src/capture/mod.rs
- [ ] T045 [US1] Create recording status hook in src/hooks/use-recording.ts
- [ ] T046 [US1] Create recording floating bar UI in src/components/recording-bar/recording-bar.tsx
- [ ] T047 [P] [US1] Create recording timer display component in src/components/recording-bar/timer.tsx

### Event Capture Integration for User Story 1

- [ ] T048 [US1] Integrate mouse event capture with recording in src-tauri/src/capture/mod.rs
- [ ] T049 [US1] Integrate window geometry tracking with recording in src-tauri/src/capture/mod.rs
- [ ] T050 [US1] Implement coordinate normalization for mouse events in src-tauri/src/events/mouse.rs

### Auto Camera Algorithm for User Story 1

- [ ] T051 [US1] Implement camera preset parameters (Soft/Balanced/Strong) in src-tauri/src/camera/presets.rs
- [ ] T052 [US1] Implement spring-damper camera motion model in src-tauri/src/camera/smooth.rs
- [ ] T053 [US1] Implement dead-zone camera behavior in src-tauri/src/camera/track.rs
- [ ] T054 [US1] Implement camera track generation from event track in src-tauri/src/camera/mod.rs
- [ ] T055 [US1] Implement boundary clamping (no black borders) in src-tauri/src/camera/track.rs

### Template System for User Story 1

- [ ] T056 [P] [US1] Define template data structures in src-tauri/src/export/template.rs
- [ ] T057 [US1] Implement 3 built-in templates (Clean Light, Dark Studio, Blur Backdrop) in src-tauri/src/export/templates/
- [ ] T058 [US1] Implement cursor rendering with unified arrow style in src-tauri/src/export/cursor.rs
- [ ] T059 [US1] Implement click ripple effect rendering in src-tauri/src/export/cursor.rs

### Export Engine for User Story 1

- [ ] T060 [US1] Implement FFmpeg encoder wrapper with hardware detection in src-tauri/src/export/encoder.rs
- [ ] T061 [US1] Implement resolution presets (720p, 1080p, original) in src-tauri/src/export/presets.rs
- [ ] T062 [US1] Implement export pipeline (read frames → apply camera → render template → encode) in src-tauri/src/export/pipeline.rs
- [ ] T063 [US1] Implement start_export IPC command with progress events in src-tauri/src/commands.rs
- [ ] T064 [US1] Implement cancel_export IPC command in src-tauri/src/commands.rs
- [ ] T065 [US1] Implement get_export_status IPC command in src-tauri/src/commands.rs

### Preview System for User Story 1

- [ ] T066 [US1] Implement preview frame generation in src-tauri/src/preview/mod.rs
- [ ] T067 [US1] Implement get_preview_frame IPC command in src-tauri/src/commands.rs
- [ ] T068 [US1] Implement WebGPU renderer for preview in src/components/preview/webgpu-renderer.ts
- [ ] T069 [US1] Create preview player component in src/components/preview/player.tsx
- [ ] T070 [US1] Create timeline scrubber component in src/components/preview/timeline.tsx

### Pages for User Story 1

- [ ] T071 [US1] Create setup page (window selection before recording) in src/pages/setup.tsx
- [ ] T072 [US1] Create editor page (preview and export) in src/pages/editor.tsx
- [ ] T073 [US1] Implement auto-navigation: recording stop → editor page in src/services/project-store.ts

### Edge Cases for User Story 1

- [ ] T074 [US1] Handle target window closed during recording in src-tauri/src/capture/mod.rs
- [ ] T075 [US1] Handle target window minimized during recording in src-tauri/src/capture/mod.rs
- [ ] T076 [US1] Handle target window resized during recording in src-tauri/src/capture/mod.rs
- [ ] T077 [US1] Handle mouse leaving target window (hide cursor, hold camera) in src-tauri/src/camera/track.rs

**Checkpoint**: User Story 1 complete - users can record a window and export polished video with default settings

---

## Phase 5: User Story 2 - Customize Output Settings Before Export (Priority: P2)

**Goal**: Users can customize template, camera strength, click effects, and resolution before export

**Independent Test**: Open existing project, change each setting, verify preview updates in real-time and export reflects selected options

### Implementation for User Story 2

- [ ] T078 [P] [US2] Create template picker component in src/components/settings/template-picker.tsx
- [ ] T079 [P] [US2] Create camera strength selector component in src/components/settings/camera-strength.tsx
- [ ] T080 [P] [US2] Create click effects toggle component in src/components/settings/click-effects.tsx
- [ ] T081 [P] [US2] Create cursor style selector (size, color) in src/components/settings/cursor-style.tsx
- [ ] T082 [P] [US2] Create resolution preset selector in src/components/settings/export-options.tsx
- [ ] T083 [US2] Implement save_project_settings IPC command in src-tauri/src/commands.rs
- [ ] T084 [US2] Implement real-time preview update on settings change in src/components/preview/player.tsx
- [ ] T085 [US2] Integrate all settings components into editor page sidebar in src/pages/editor.tsx

**Checkpoint**: User Story 2 complete - users can customize all output settings with live preview

---

## Phase 6: User Story 3 - Manage Recording Projects (Priority: P3)

**Goal**: Users can view, open, re-export, and delete recording projects

**Independent Test**: Create multiple recordings, view project list with thumbnails and metadata, open old project, re-export with different settings, delete a project

### Implementation for User Story 3

- [ ] T086 [US3] Implement list_projects IPC command with thumbnails and metadata in src-tauri/src/commands.rs
- [ ] T087 [US3] Implement open_project IPC command in src-tauri/src/commands.rs
- [ ] T088 [US3] Implement delete_project IPC command with disk space feedback in src-tauri/src/commands.rs
- [ ] T089 [US3] Implement open_project_folder IPC command in src-tauri/src/commands.rs
- [ ] T090 [P] [US3] Create project list component in src/components/project-list/project-list.tsx
- [ ] T091 [P] [US3] Create project card component with thumbnail, duration, date in src/components/project-list/project-card.tsx
- [ ] T092 [US3] Create delete confirmation dialog with size info in src/components/project-list/delete-dialog.tsx
- [ ] T093 [US3] Create home page with project list in src/pages/home.tsx
- [ ] T094 [US3] Implement project list sorting (by recency) in src/services/project-store.ts

**Checkpoint**: User Story 3 complete - users can manage their recording projects

---

## Phase 7: User Story 4 - Record with Audio (Priority: P3)

**Goal**: Users can record screen with microphone audio synchronized to video

**Independent Test**: Enable microphone recording, speak during recording, verify exported video has synchronized audio

### Implementation for User Story 4

- [ ] T095 [P] [US4] Implement audio device enumeration using cpal in src-tauri/src/audio/mod.rs
- [ ] T096 [P] [US4] Implement microphone capture in src-tauri/src/audio/microphone.rs
- [ ] T097 [US4] Implement system audio capture for Windows (WASAPI loopback) in src-tauri/src/audio/system_windows.rs
- [ ] T098 [US4] Implement system audio capture for macOS (ScreenCaptureKit) in src-tauri/src/audio/system_macos.rs
- [ ] T099 [US4] Implement list_audio_devices IPC command in src-tauri/src/commands.rs
- [ ] T100 [US4] Integrate audio capture with recording pipeline in src-tauri/src/capture/mod.rs
- [ ] T101 [US4] Implement audio-video synchronization in export pipeline in src-tauri/src/export/pipeline.rs
- [ ] T102 [US4] Implement AAC encoding at 48kHz in src-tauri/src/export/encoder.rs
- [ ] T103 [P] [US4] Create audio device selector component in src/components/settings/audio-devices.tsx
- [ ] T104 [US4] Integrate audio settings into setup page in src/pages/setup.tsx

**Checkpoint**: User Story 4 complete - users can record with synchronized audio

---

## Phase 8: User Story 5 - Trim Recording Before Export (Priority: P3)

**Goal**: Users can set in/out trim points to remove unwanted content before export

**Independent Test**: Record with extra content at start/end, use trim controls, verify export only includes trimmed portion

### Implementation for User Story 5

- [ ] T105 [US5] Implement trim range storage in project settings in src-tauri/src/project/schema.rs
- [ ] T106 [US5] Apply trim range to export pipeline in src-tauri/src/export/pipeline.rs
- [ ] T107 [US5] Create trim handle components for timeline in src/components/preview/trim-handles.tsx
- [ ] T108 [US5] Implement 0.1 second precision trim controls in src/components/preview/timeline.tsx
- [ ] T109 [US5] Update playback to respect trim range in src/components/preview/player.tsx

**Checkpoint**: User Story 5 complete - users can trim recordings before export

---

## Phase 9: Polish & Cross-Cutting Concerns

**Purpose**: Improvements that affect multiple user stories

### Keyboard Shortcuts

- [ ] T110 Implement global keyboard shortcut for start/stop recording in src-tauri/src/shortcuts.rs
- [ ] T111 [P] Implement get_settings and update_settings IPC commands in src-tauri/src/commands.rs
- [ ] T112 Create shortcut settings UI in src/components/settings/shortcuts.tsx

### Recording Safety

- [ ] T113 Implement 60-minute maximum recording with 50-minute warning in src-tauri/src/capture/mod.rs
- [ ] T114 Implement low disk space warning in src-tauri/src/capture/mod.rs
- [ ] T115 Implement crash recovery (auto-save, recoverable projects) in src-tauri/src/project/recovery.rs

### Performance Optimization

- [ ] T116 Optimize preview frame caching in src-tauri/src/preview/cache.rs
- [ ] T117 Implement hardware encoder fallback chain in src-tauri/src/export/encoder.rs
- [ ] T118 Optimize event track memory usage with streaming write in src-tauri/src/project/event_writer.rs

### Pause/Resume Recording

- [ ] T119 Implement pause_recording IPC command in src-tauri/src/commands.rs
- [ ] T120 Implement resume_recording IPC command in src-tauri/src/commands.rs
- [ ] T121 Add pause/resume controls to recording bar in src/components/recording-bar/recording-bar.tsx

### Preview Playback

- [ ] T122 Implement start_preview_playback with frame streaming in src-tauri/src/commands.rs
- [ ] T123 Implement stop_preview_playback and seek_preview in src-tauri/src/commands.rs
- [ ] T124 Implement play/pause controls in preview player in src/components/preview/player.tsx

### Final Validation

- [ ] T125 Validate all acceptance scenarios from spec.md
- [ ] T126 Run quickstart.md validation steps
- [ ] T127 Performance validation: 60fps recording, <3s preview load, >=1x export speed

---

## Dependencies & Execution Order

### Phase Dependencies

- **Setup (Phase 1)**: No dependencies - can start immediately
- **Foundational (Phase 2)**: Depends on Setup completion - BLOCKS all user stories
- **User Story 6 (Phase 3)**: Depends on Foundational - BLOCKS User Story 1 (permissions needed first)
- **User Story 1 (Phase 4)**: Depends on User Story 6 (permissions) - Core functionality
- **User Story 2 (Phase 5)**: Depends on User Story 1 (needs recording to customize)
- **User Story 3 (Phase 6)**: Depends on User Story 1 (needs projects to manage)
- **User Story 4 (Phase 7)**: Depends on User Story 1 (extends recording)
- **User Story 5 (Phase 8)**: Depends on User Story 1 (needs recording to trim)
- **Polish (Phase 9)**: Depends on core stories (US1, US6) being complete

### User Story Dependencies

```
Phase 1: Setup
    ↓
Phase 2: Foundational
    ↓
Phase 3: US6 (Permissions) ─────────────────────────┐
    ↓                                                │
Phase 4: US1 (Core Recording) ←─────────────────────┘
    ↓
    ├──→ Phase 5: US2 (Customization) [can parallel]
    ├──→ Phase 6: US3 (Project Management) [can parallel]
    ├──→ Phase 7: US4 (Audio) [can parallel]
    └──→ Phase 8: US5 (Trimming) [can parallel]
    ↓
Phase 9: Polish
```

### Within Each User Story

- IPC commands before UI components
- Backend implementation before frontend integration
- Core functionality before edge cases

### Parallel Opportunities

- All Setup tasks marked [P] can run in parallel
- All Foundational tasks marked [P] can run in parallel
- Once US1 is complete, US2/US3/US4/US5 can start in parallel
- All settings components (T078-T082) can run in parallel
- Project list components (T090-T091) can run in parallel

---

## Parallel Example: Setup Phase

```bash
# Launch all parallel setup tasks together:
Task: "Configure Cargo.toml with dependencies" (T002)
Task: "Configure package.json with React dependencies" (T003)
Task: "Setup Tailwind CSS configuration" (T004)
Task: "Configure tauri.conf.json" (T005)
Task: "Setup ESLint and Prettier" (T006)
Task: "Setup rustfmt and clippy" (T007)
```

## Parallel Example: User Story 2

```bash
# Launch all settings components in parallel:
Task: "Create template picker component" (T078)
Task: "Create camera strength selector" (T079)
Task: "Create click effects toggle" (T080)
Task: "Create cursor style selector" (T081)
Task: "Create resolution preset selector" (T082)
```

---

## Implementation Strategy

### MVP First (User Stories 6 + 1 Only)

1. Complete Phase 1: Setup
2. Complete Phase 2: Foundational (CRITICAL - blocks all stories)
3. Complete Phase 3: User Story 6 (Permissions)
4. Complete Phase 4: User Story 1 (Core Recording)
5. **STOP and VALIDATE**: Test recording → export flow independently
6. Deploy/demo if ready

### Incremental Delivery

1. Setup + Foundational + US6 + US1 → MVP (record and export with defaults)
2. Add US2 → Customization options
3. Add US3 → Project management
4. Add US4 → Audio support
5. Add US5 → Trimming
6. Polish → Shortcuts, safety, performance

### Parallel Team Strategy

With multiple developers:

1. Team completes Setup + Foundational together
2. US6 must complete before US1 can start
3. Once US1 is done:
   - Developer A: User Story 2 (Customization)
   - Developer B: User Story 3 (Projects)
   - Developer C: User Story 4 (Audio)
   - Developer D: User Story 5 (Trimming)
4. Stories complete and integrate independently

---

## Notes

- [P] tasks = different files, no dependencies
- [Story] label maps task to specific user story for traceability
- Each user story should be independently completable and testable
- Commit after each task or logical group
- Stop at any checkpoint to validate story independently
- Avoid: vague tasks, same file conflicts, cross-story dependencies that break independence

---

## Summary

| Metric | Count |
|--------|-------|
| **Total Tasks** | 127 |
| **Phase 1 (Setup)** | 8 |
| **Phase 2 (Foundational)** | 18 |
| **Phase 3 (US6 - Permissions)** | 8 |
| **Phase 4 (US1 - Core Recording)** | 43 |
| **Phase 5 (US2 - Customization)** | 8 |
| **Phase 6 (US3 - Projects)** | 9 |
| **Phase 7 (US4 - Audio)** | 10 |
| **Phase 8 (US5 - Trimming)** | 5 |
| **Phase 9 (Polish)** | 18 |

**MVP Scope**: Phase 1 + Phase 2 + Phase 3 + Phase 4 = 77 tasks

**Parallel Opportunities**:
- Setup: 6 parallel tasks
- Foundational: 10 parallel tasks
- US2: 5 parallel settings components
- US3: 2 parallel list components
- US4: 2 parallel audio components
- After US1: US2/US3/US4/US5 can all proceed in parallel
