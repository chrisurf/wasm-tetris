# WebAssembly Tetris - Project Plan

**Project:** wasm-tetris  
**Target Platform:** macOS Chrome  
**Tech Stack:** Rust + wasm-bindgen + web-sys  
**Framework:** Modular Context System (MCS)

---

## 🎯 Objectives

Build a fully playable, guideline-compliant Tetris game compiled to WebAssembly with:
- Complete tetromino movement and SRS rotation
- Line clearing and scoring mechanics
- Level progression and speed scaling
- Hold and next queue features
- Keyboard controls optimized for macOS Chrome
- LocalStorage persistence for high scores
- WebAudio feedback
- 60 FPS Canvas 2D rendering

---

## 📋 Task Breakdown

### Phase 1: Foundation (Tasks 1-2)
**Branch:** `feature/project-setup`

- [x] Initialize Git repository (main branch)
- [x] Create directory structure (`src/`, `docs/`)
- [x] Configure `.gitignore`
- [ ] Create `Cargo.toml` with wasm-bindgen dependencies
- [ ] Create base `src/lib.rs` with wasm entry point
- [ ] Create `index.html` with canvas element
- [ ] Verify build pipeline: `cargo build --target wasm32-unknown-unknown`

**Deliverable:** Compilable skeleton project  
**Commit:** `chore: initial project setup and build configuration`

---

### Phase 2: Core Game Logic (Task 3-4)
**Branch:** `feature/core-game-logic`

#### Task 3: Game State & Pieces
- [ ] Define 7 tetromino types (I, O, T, S, Z, J, L)
- [ ] Implement SRS rotation system with wall kicks
- [ ] Create board representation (10×20 grid)
- [ ] Implement collision detection
- [ ] Add piece movement (left, right, down)
- [ ] Implement rotation logic

**Commit:** `feat: implement tetromino definitions and movement`

#### Task 4: Line Clear & Scoring
- [ ] Line detection algorithm
- [ ] Line clear animation timing
- [ ] Scoring rules (single: 100, double: 300, triple: 500, tetris: 800)
- [ ] Combo multipliers
- [ ] T-spin detection (bonus points)
- [ ] Level progression (every 10 lines)
- [ ] Speed curve calculation

**Commit:** `feat: add scoring system and level progression`

---

### Phase 3: Rendering (Task 5)
**Branch:** `feature/rendering-engine`

- [ ] Initialize Canvas 2D context via web-sys
- [ ] Implement board grid renderer
- [ ] Draw active tetromino with color mapping
- [ ] Draw ghost piece (hard drop preview)
- [ ] Render next piece queue
- [ ] Render hold piece
- [ ] Create HUD overlay (score, level, lines)
- [ ] Add game over screen
- [ ] Optimize for 60 FPS

**Commit:** `feat: complete Canvas 2D rendering engine and HUD`

---

### Phase 4: Input Controls (Task 6)
**Branch:** `feature/input-controls`

Keyboard mapping:
- ← → : Move left/right
- ↓ : Soft drop
- ↑ : Rotate clockwise (alternative to X)
- Z : Rotate counter-clockwise
- X : Rotate clockwise
- Space : Hard drop
- Shift : Hold piece
- P : Pause/Resume
- R : Restart game

**Implementation:**
- [ ] Set up event listeners via web-sys
- [ ] Implement DAS (Delayed Auto Shift) for held keys
- [ ] Add input buffering for responsive controls
- [ ] Prevent default browser behaviors

**Commit:** `feat: implement keyboard input with DAS and buffering`

---

### Phase 5: Audio (Task 7)
**Branch:** `feature/audio-system`

- [ ] Initialize AudioContext via web-sys
- [ ] Create tone generator utility
- [ ] Add sound for: movement, rotation, line clear, level up, game over
- [ ] Implement volume control
- [ ] Add audio toggle (mute/unmute)

**Commit:** `feat: integrate WebAudio sound effects`

---

### Phase 6: Persistence (Task 8)
**Branch:** `feature/persistence`

- [ ] Implement LocalStorage wrapper via web-sys
- [ ] Save best score on game over
- [ ] Load best score on game start
- [ ] Display best score in HUD
- [ ] Handle storage quota errors gracefully

**Commit:** `feat: add LocalStorage persistence for high scores`

---

### Phase 7: Main Loop (Task 9)
**Branch:** `feature/main-loop`

- [ ] Set up requestAnimationFrame loop
- [ ] Implement delta time calculation
- [ ] Create gravity system (piece auto-drop)
- [ ] Add lock delay mechanism
- [ ] Implement state machine (Playing, Paused, GameOver)
- [ ] FPS counter for debugging
- [ ] Integrate all subsystems

**Commit:** `feat: implement main game loop with state machine`

---

### Phase 8: Polish & QA (Task 10)
**Branch:** `fix/polish-and-testing`

- [ ] Add pause screen overlay
- [ ] Implement restart functionality
- [ ] Add particle effects for line clears
- [ ] Tune gravity curve for difficulty balance
- [ ] Execute QA checklist in Chrome

**QA Checklist:**
- [ ] All 7 pieces spawn correctly
- [ ] Rotations follow SRS with wall kicks
- [ ] Line clears award correct points
- [ ] Level increases every 10 lines
- [ ] Speed increases with level
- [ ] Hold piece works correctly
- [ ] Hard drop is instant
- [ ] Soft drop increases score
- [ ] Pause/resume maintains state
- [ ] Game over triggers correctly
- [ ] Best score persists across sessions
- [ ] Audio plays for all events
- [ ] 60 FPS maintained during gameplay

**Commit:** `fix: polish gameplay mechanics and pass QA checklist`

---

### Phase 9: Documentation (Task 11)
**Branch:** `docs/comprehensive-readme`

Create comprehensive `README.md` with:
- [ ] Project overview and features
- [ ] Screenshot placeholders
- [ ] macOS setup instructions
- [ ] Build process (Rust, wasm-bindgen, local server)
- [ ] Controls reference table
- [ ] Scoring and level mechanics
- [ ] Architecture diagram
- [ ] Testing checklist
- [ ] Troubleshooting guide
- [ ] Contributing guidelines (branching, commits, PRs)
- [ ] MIT License

Also create:
- [ ] `CHANGELOG.md` with version history
- [ ] `CONTRIBUTING.md` with Git workflow rules

**Commit:** `docs: complete comprehensive project documentation`

---

### Phase 10: Release (Task 12)
**Branch:** `main` (merge all features)

- [ ] Merge all feature branches to main
- [ ] Verify clean build on main branch
- [ ] Tag release: `v1.0.0`
- [ ] Generate final CHANGELOG entry
- [ ] Verify README instructions are accurate

**Commit:** `release: stable v1.0.0 playable Tetris build`

---

## 🌳 Git Workflow

### Branch Naming Convention
- `feature/<short-description>` - New features
- `fix/<bug-description>` - Bug fixes
- `docs/<section>` - Documentation updates
- `refactor/<component>` - Code refactoring
- `chore/<task>` - Maintenance tasks

### Commit Message Format
```
<type>(<scope>): <subject>

<body>

<footer>
```

**Types:** feat, fix, docs, style, refactor, test, chore  
**Example:** `feat(input): add DAS mechanism for smooth movement`

### Merge Strategy
- Feature branches merge to `main` via fast-forward when possible
- Rebase feature branches before merge to maintain linear history
- Squash commits only for minor fixups
- Tag stable milestones as `v0.x.y` or `v1.0.0`

---

## 📊 Progress Tracking

| Phase | Branch | Status | Commits |
|-------|--------|--------|---------|
| 1. Setup | feature/project-setup | 🔄 In Progress | 0 |
| 2. Core Logic | feature/core-game-logic | ⏳ Pending | 0 |
| 3. Rendering | feature/rendering-engine | ⏳ Pending | 0 |
| 4. Input | feature/input-controls | ⏳ Pending | 0 |
| 5. Audio | feature/audio-system | ⏳ Pending | 0 |
| 6. Persistence | feature/persistence | ⏳ Pending | 0 |
| 7. Main Loop | feature/main-loop | ⏳ Pending | 0 |
| 8. Polish | fix/polish-and-testing | ⏳ Pending | 0 |
| 9. Docs | docs/comprehensive-readme | ⏳ Pending | 0 |
| 10. Release | main | ⏳ Pending | 0 |

---

## 🔧 Technical Architecture

```
┌─────────────────────────────────────────┐
│          index.html (Entry)             │
│  - Canvas element                       │
│  - WASM module loader                   │
└─────────────────────────────────────────┘
                    │
                    ▼
┌─────────────────────────────────────────┐
│       Rust/WASM (lib.rs)                │
│  ┌───────────────────────────────────┐  │
│  │  Game State Manager               │  │
│  │  - Board (10×20 grid)             │  │
│  │  - Current piece                  │  │
│  │  - Next queue (preview)           │  │
│  │  - Hold piece                     │  │
│  │  - Score, level, lines            │  │
│  └───────────────────────────────────┘  │
│  ┌───────────────────────────────────┐  │
│  │  Tetromino System                 │  │
│  │  - 7 piece types                  │  │
│  │  - SRS rotation system            │  │
│  │  - Wall kick data                 │  │
│  └───────────────────────────────────┘  │
│  ┌───────────────────────────────────┐  │
│  │  Input Handler (web-sys)          │  │
│  │  - Event listeners                │  │
│  │  - DAS/ARR timing                 │  │
│  └───────────────────────────────────┘  │
│  ┌───────────────────────────────────┐  │
│  │  Renderer (Canvas 2D via web-sys) │  │
│  │  - Board drawing                  │  │
│  │  - HUD overlays                   │  │
│  └───────────────────────────────────┘  │
│  ┌───────────────────────────────────┐  │
│  │  Audio Engine (WebAudio)          │  │
│  │  - Tone synthesis                 │  │
│  └───────────────────────────────────┘  │
│  ┌───────────────────────────────────┐  │
│  │  Persistence (LocalStorage)       │  │
│  │  - High score save/load           │  │
│  └───────────────────────────────────┘  │
│  ┌───────────────────────────────────┐  │
│  │  Main Loop (requestAnimationFrame)│  │
│  │  - State machine                  │  │
│  │  - Timing control                 │  │
│  └───────────────────────────────────┘  │
└─────────────────────────────────────────┘
```

---

## 📈 Scoring System

| Action | Points | Notes |
|--------|--------|-------|
| Single line | 100 × level | 1 line cleared |
| Double | 300 × level | 2 lines cleared |
| Triple | 500 × level | 3 lines cleared |
| Tetris | 800 × level | 4 lines cleared |
| T-Spin Mini | 100 × level | T-piece rotation clear |
| T-Spin | 400 × level | T-piece rotation clear |
| Soft drop | 1 per cell | Manual down movement |
| Hard drop | 2 per cell | Space bar instant drop |

**Level Progression:** Level increases every 10 lines cleared  
**Gravity Curve:** Drop speed = 1000ms / (1 + level × 0.1)

---

## ✅ Definition of Done

Each phase is complete when:
1. ✅ Code compiles without warnings
2. ✅ Feature passes manual testing in Chrome
3. ✅ Git commit follows semantic conventions
4. ✅ No merge conflicts with main
5. ✅ PLAN.md progress table updated

Final release (v1.0.0) is complete when:
1. ✅ All 12 tasks completed
2. ✅ QA checklist 100% passed
3. ✅ README.md instructions tested end-to-end
4. ✅ Clean build from fresh clone
5. ✅ Tagged and merged to main

---

**Status:** Phase 1 In Progress  
**Last Updated:** 2025-10-25  
**MCS Contexts:** Context7 ✓ | TaskPlanner ✓ | GitKraken ✓ | Documentation ✓
