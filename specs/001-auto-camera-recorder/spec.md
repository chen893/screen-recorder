# Feature Specification: Auto-Camera Screen Recorder

**Feature Branch**: `001-auto-camera-recorder`
**Created**: 2025-12-17
**Status**: Draft
**Input**: PRD v1.1 - Screen recording application with automatic camera-follow for creating promotional videos (Windows/macOS)

## Clarifications

### Session 2025-12-17

- Q: What is the maximum recording duration? → A: 60-minute maximum with warning at 50 minutes

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Record a Window and Auto-Generate Promotional Video (Priority: P1)

An independent developer wants to create a professional-looking promotional video for their software update. They select their application window, start recording while demonstrating features, and stop recording. The system automatically generates a polished video with smooth camera follow, cursor effects, and a professional template - no video editing required.

**Why this priority**: This is the core value proposition. Without this working end-to-end, the product has no purpose. Users must be able to go from recording to exportable promotional video in a single flow.

**Independent Test**: Can be fully tested by recording any window for 30 seconds, demonstrating mouse movements and clicks, then stopping recording and exporting. Delivers immediate value: a professional-looking video without manual editing.

**Acceptance Scenarios**:

1. **Given** the application is open and permissions are granted, **When** user selects a target window and clicks start recording, **Then** recording begins with a visible timer/indicator
2. **Given** recording is in progress, **When** user clicks stop recording, **Then** the application automatically creates a project and opens the preview page within 3 seconds
3. **Given** the preview page is open with default template and balanced camera settings, **When** user clicks export, **Then** the system exports an MP4 with smooth camera-follow movements, cursor visualization, and professional template styling
4. **Given** a completed export, **When** user plays the exported video, **Then** the video shows mouse-tracking camera movements (zooming toward cursor location), click ripple effects, and template styling (background, rounded corners, shadows)

---

### User Story 2 - Customize Output Settings Before Export (Priority: P2)

A content creator has completed a recording and wants to adjust the output style. They browse through different templates (Clean Light, Dark Studio, Blur Backdrop), adjust camera follow intensity (Soft/Balanced/Strong), toggle click effects, and select their preferred export resolution before exporting.

**Why this priority**: Customization allows users to match output to their brand/preference. Without recording working first (P1), customization has no meaning, but this adds significant value to the core flow.

**Independent Test**: Can be tested by opening an existing project, changing each setting (template, camera strength, click effects, resolution), and verifying the preview updates accordingly and export reflects the selected options.

**Acceptance Scenarios**:

1. **Given** a project is open in preview mode, **When** user selects a different template, **Then** the preview updates to show the new template styling in real-time
2. **Given** a project is open in preview mode, **When** user changes camera strength from Balanced to Strong, **Then** the preview shows more aggressive zoom/follow behavior
3. **Given** a project is open in preview mode, **When** user toggles click effects off, **Then** the preview no longer shows click ripple animations
4. **Given** user has selected 720p resolution, **When** user exports, **Then** the output file is 1280x720 at the specified bitrate

---

### User Story 3 - Manage Recording Projects (Priority: P3)

A user who makes multiple recordings wants to manage their projects. They can view a list of recent projects with thumbnails and metadata, open any project to re-export with different settings, delete projects they no longer need, and access project files on disk.

**Why this priority**: Project management enables workflow efficiency for repeat users. The core recording and export must work first (P1, P2), but this completes the user experience.

**Independent Test**: Can be tested by creating multiple recordings, then viewing the project list, opening an old project, re-exporting with different settings, and deleting a project.

**Acceptance Scenarios**:

1. **Given** multiple projects exist, **When** user opens the home/project list page, **Then** all projects are shown with thumbnails, duration, and creation date sorted by recency
2. **Given** the project list is displayed, **When** user clicks on a project, **Then** the project opens in preview mode ready for export
3. **Given** a project is selected, **When** user chooses "Open in Folder", **Then** the system file explorer opens to the project directory
4. **Given** user clicks delete on a project, **When** user confirms deletion, **Then** the project is removed from the list and disk space is freed

---

### User Story 4 - Record with Audio (Priority: P3)

A tutorial creator wants to record their screen with voice narration. Before recording, they select their microphone as the audio input. The exported video includes their voice synchronized with the screen recording.

**Why this priority**: Audio adds significant value for tutorials and demos, but core video recording must work first. System audio is platform-dependent and may have limitations.

**Independent Test**: Can be tested by enabling microphone recording, speaking during recording, and verifying the exported video has synchronized audio.

**Acceptance Scenarios**:

1. **Given** the recording setup page, **When** user enables microphone recording, **Then** available microphone devices are listed for selection
2. **Given** microphone is selected and recording is active, **When** user speaks, **Then** audio is captured and stored with the recording
3. **Given** a recording with audio exists, **When** user exports, **Then** the MP4 contains AAC audio at 48kHz synchronized with video
4. **Given** system audio is available on the platform, **When** user enables system audio, **Then** application sounds from the target window are captured

---

### User Story 5 - Trim Recording Before Export (Priority: P3)

A user recorded extra content at the beginning and end of their demonstration. Before exporting, they use trim controls to set in/out points, removing the unwanted portions.

**Why this priority**: Trimming is a common need but the core recording and export must work first. This avoids the need to re-record due to minor mistakes.

**Independent Test**: Can be tested by recording with intentional extra content, using trim controls to cut beginning and end, and verifying export only includes the trimmed portion.

**Acceptance Scenarios**:

1. **Given** a project is open in preview mode, **When** user adjusts the trim-in point, **Then** playback starts from the new in point
2. **Given** trim points are set, **When** user exports, **Then** the exported video only includes content between trim-in and trim-out points
3. **Given** user is adjusting trim, **When** user sets trim points, **Then** trim precision is 0.1 seconds

---

### User Story 6 - First-Time Setup with Permissions (Priority: P1)

A new macOS user installs the application for the first time. The application detects missing permissions and guides them through enabling Screen Recording permission and optionally Microphone and Input Monitoring permissions, explaining what each permission enables.

**Why this priority**: Without proper permissions on macOS, the application cannot function. This is a critical path for new users and directly impacts first-use success rate.

**Independent Test**: Can be tested on a fresh macOS installation by launching the app and verifying it detects missing permissions and provides clear guidance to enable them.

**Acceptance Scenarios**:

1. **Given** Screen Recording permission is not granted on macOS, **When** user attempts to start recording, **Then** the application displays a clear message explaining the need and a button to open System Settings
2. **Given** microphone permission is not granted, **When** user enables microphone recording, **Then** the application requests permission with explanation of what it enables
3. **Given** input monitoring permission is missing, **When** recording would be started, **Then** the application warns that cursor tracking/click effects will not work and provides a path to enable the permission
4. **Given** all permissions are granted, **When** user opens the app, **Then** no permission warnings appear and all features are available

---

### Edge Cases

- **Target window closed during recording**: Recording stops automatically with a notification; existing recording up to that point is preserved and can be exported
- **Target window minimized during recording**: Recording continues but video may freeze/black screen; user is notified and advised to restore the window
- **Target window resized during recording**: Recording continues; the system adjusts coordinate mapping so cursor position remains accurate in export
- **Mouse leaves target window**: Cursor is hidden in export; camera holds its last stable position rather than tracking off-screen
- **Permissions denied on macOS**: Clear error messages with specific guidance; graceful degradation (recording without cursor tracking if input monitoring denied)
- **Export cancelled mid-process**: Partial export file is cleaned up; project remains intact for retry
- **Low disk space during recording**: Warning displayed; recording stops gracefully if space runs out
- **Application crash during recording**: Project auto-saves periodically; raw video and events are recoverable on restart
- **Recording approaches maximum duration**: Warning displayed at 50 minutes; recording automatically stops at 60 minutes with project saved and ready for export

## Requirements *(mandatory)*

### Functional Requirements

#### Recording (Capture)

- **FR-001**: System MUST display a list of available windows with application name, window title, and thumbnail preview
- **FR-002**: System MUST support window search/filtering in the window selection list
- **FR-003**: System MUST record the selected window's content including title bar but excluding system shadow
- **FR-004**: System MUST provide start/stop recording via customizable keyboard shortcut (default: Ctrl/Cmd+Shift+2)
- **FR-005**: System MUST display recording status with visible timer during active recording
- **FR-006**: System SHOULD support pause/resume during recording
- **FR-007**: System MUST record video without the system cursor (cursor rendered at export time)
- **FR-008**: System MUST NOT record its own UI controls into the output
- **FR-008a**: System MUST enforce a maximum recording duration of 60 minutes and display a warning when 50 minutes is reached

#### Event Tracking

- **FR-009**: System MUST capture mouse position at high frequency (minimum 60Hz, recommended 120Hz) with timestamps
- **FR-010**: System MUST record mouse click events (left/right button, down/up states)
- **FR-011**: System SHOULD record scroll wheel events with delta values
- **FR-012**: System MUST store mouse coordinates normalized to window content area (0-1 range)
- **FR-013**: System MUST track target window geometry changes (position, size, DPI scale)
- **FR-014**: System MUST use monotonic timestamps relative to recording start for all events

#### Auto Camera

- **FR-015**: System MUST generate camera movements (pan/zoom) automatically based on mouse position events
- **FR-016**: System MUST implement dead-zone behavior where minor mouse movements in center area don't trigger camera movement
- **FR-017**: System MUST apply smooth damping/easing to camera movements to prevent jittery motion
- **FR-018**: System MUST ensure camera transforms never create black borders (content must fill output frame)
- **FR-019**: System MUST provide three camera strength presets: Soft, Balanced (default), Strong
- **FR-020**: System MUST hide cursor and hold camera position when mouse is outside the target window

#### Templates

- **FR-021**: System MUST render output to a 16:9 canvas regardless of source window aspect ratio
- **FR-022**: System MUST provide at least 3 templates: Clean Light (default), Dark Studio, Blur Backdrop
- **FR-023**: Templates MUST define: background style, content padding, corner radius, shadow, and optional border
- **FR-024**: System MUST apply click ripple/highlight effects at click locations (toggleable)
- **FR-025**: System MUST render a consistent cursor style (unified arrow, not system cursor shapes)
- **FR-026**: System SHOULD allow cursor size (small/medium/large) and color (white/black) selection

#### Preview

- **FR-027**: System MUST provide real-time rendered preview without requiring export first
- **FR-028**: Preview MUST support play, pause, and timeline scrubbing
- **FR-029**: System MUST allow trim in/out point adjustment with 0.1 second precision
- **FR-030**: System MUST allow settings changes (template, camera strength, effects) with live preview update

#### Export

- **FR-031**: System MUST export to MP4 container with H.264 video and AAC audio
- **FR-032**: System MUST support hardware-accelerated encoding when available, falling back to software encoding
- **FR-033**: System MUST provide resolution presets: 720p (1280x720), 1080p (1920x1080, default), and Original (up to 4K)
- **FR-034**: System MUST display export progress with estimated time remaining
- **FR-035**: System MUST allow export cancellation without corrupting the project
- **FR-036**: System MUST support re-exporting the same project with different settings
- **FR-037**: Export MUST run as a background task, not blocking preview or settings adjustment

#### Audio

- **FR-038**: System MUST support microphone recording with device selection
- **FR-039**: System SHOULD support system/application audio capture where platform allows
- **FR-040**: System MUST allow export without audio (video-only option)
- **FR-041**: Audio MUST be encoded as AAC at 48kHz sample rate
- **FR-042**: Audio-video sync drift MUST be imperceptible (under 80ms)

#### Project Management

- **FR-043**: System MUST auto-create a project directory when recording stops
- **FR-044**: Project MUST store: raw video file, event data (JSONL), window geometry data, and project settings (JSON)
- **FR-045**: System MUST display project list with thumbnails, duration, creation time, and last export time
- **FR-046**: System MUST allow project deletion with confirmation showing space to be freed
- **FR-047**: System MUST provide "Open in folder" functionality for projects

#### Permissions (macOS specific)

- **FR-048**: System MUST detect and guide users through Screen Recording permission setup
- **FR-049**: System MUST request Microphone permission only when microphone recording is enabled
- **FR-050**: System MUST detect Input Monitoring permission status and explain impact if missing
- **FR-051**: System MUST provide direct links/buttons to open relevant System Settings panes

### Key Entities

- **Project**: A complete recording session containing raw video, event tracks, settings, and exports. Stored as a directory structure on disk.
- **Event Track**: Time-series data of mouse movements, clicks, and window geometry changes. Stored as line-delimited JSON for efficient append during recording.
- **Camera Track**: Computed pan/zoom transformations per frame based on event track and camera strength settings. Generated at preview/export time.
- **Template**: A visual styling preset defining background, padding, corners, shadow, and border for the output canvas.
- **Export**: An MP4 file rendered from a project with specific settings. Multiple exports can exist per project.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: New users can complete their first recording and export within 5 minutes of launching the application (including permission setup)
- **SC-002**: First-time export success rate exceeds 90% (users successfully export a video on their first attempt)
- **SC-003**: Users can enter preview mode within 3 seconds of stopping recording
- **SC-004**: Export completes at minimum 1x real-time speed (10-minute recording exports in under 10 minutes with hardware encoding)
- **SC-005**: Exported video shows no perceptible audio-video sync issues (drift under 80ms)
- **SC-006**: Camera movements appear smooth without visible jitter or abrupt changes
- **SC-007**: Default template and Balanced camera strength produce professional-looking output without user adjustment
- **SC-008**: Application completes 20 consecutive record-export cycles without crashes
- **SC-009**: Users can re-export the same recording with different templates/settings without re-recording
- **SC-010**: 90% of test users rate the default output as "professional" or "polished" compared to raw screen recording

## Assumptions

- Users have standard desktop hardware capable of screen recording (integrated or discrete GPU)
- Target windows use standard window APIs (not fullscreen exclusive games or DRM-protected content)
- Users have sufficient disk space for raw recordings (estimated 100MB-500MB per minute at high quality)
- macOS users are willing to grant necessary permissions when guided
- Windows users are on Windows 10 or later with modern media APIs available
- Users prefer automated "good defaults" over granular manual control
- The application focuses on single-window recording; multi-window or full-screen is out of scope for MVP
