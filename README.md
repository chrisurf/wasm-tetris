# 🎮 WebAssembly Tetris

A fully playable, guideline-compliant Tetris game built with **Rust** and compiled to **WebAssembly** using **wasm-bindgen**. Features include SRS rotation system, scoring mechanics, level progression, hold queue, and WebAudio feedback.

![License](https://img.shields.io/badge/license-MIT-blue.svg)
![Rust](https://img.shields.io/badge/rust-2021-orange.svg)
![WebAssembly](https://img.shields.io/badge/wasm-ready-brightgreen.svg)

---

## ✨ Features

- ✅ **7 Classic Tetrominoes** (I, O, T, S, Z, J, L)
- ✅ **SRS Rotation System** with wall kicks
- ✅ **Complete Scoring System** (singles, doubles, triples, Tetris)
- ✅ **Level Progression** (speed increases every 10 lines)
- ✅ **Hold Piece** functionality
- ✅ **Next Piece Preview**
- ✅ **Ghost Piece** (hard drop preview)
- ✅ **Soft Drop** and **Hard Drop**
- ✅ **Pause/Resume** and **Restart**
- ✅ **LocalStorage Persistence** (best score tracking)
- ✅ **WebAudio Sound Effects**
- ✅ **60 FPS Canvas 2D Rendering**
- ✅ **Responsive Keyboard Controls** with DAS (Delayed Auto Shift)

---

## 📸 Screenshots

```
┌─────────────────────────────────────┐
│         TETRIS GAME BOARD           │
│  ┌─────────────────┐  ┌─────────┐  │
│  │                 │  │ SCORE   │  │
│  │   ████          │  │ 1250    │  │
│  │   ████          │  │         │  │
│  │     ██          │  │ BEST    │  │
│  │     ██  ██      │  │ 5430    │  │
│  │   ██████        │  │         │  │
│  │ ████████        │  │ LEVEL   │  │
│  │ ██████████████  │  │ 3       │  │
│  └─────────────────┘  │         │  │
│                        │ LINES   │  │
│                        │ 25      │  │
│                        │         │  │
│                        │ NEXT    │  │
│                        │ ████    │  │
│                        │ ████    │  │
│                        │         │  │
│                        │ HOLD    │  │
│                        │  ██     │  │
│                        │ ████    │  │
│                        └─────────┘  │
└─────────────────────────────────────┘
```

---

## 🚀 Quick Start (macOS)

### Prerequisites

1. **Install Rust** (if not already installed):
   ```bash
   curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
   source $HOME/.cargo/env
   ```

2. **Add WebAssembly target**:
   ```bash
   rustup target add wasm32-unknown-unknown
   ```

3. **Install wasm-pack**:
   ```bash
   cargo install wasm-pack
   ```

4. **Verify Chrome is installed** (recommended browser for WebAssembly)

### Build and Run

1. **Clone the repository**:
   ```bash
   git clone <repository-url>
   cd wasm-tetris
   ```

2. **Build the project**:
   ```bash
   ./build.sh
   ```
   
   Or manually:
   ```bash
   wasm-pack build --target web --out-dir pkg --release
   ```

3. **Start a local web server**:
   ```bash
   python3 -m http.server 8080
   ```

4. **Open in Chrome**:
   ```
   http://localhost:8080
   ```

5. **Start playing!** 🎮

---

## 🎮 Controls

| Key | Action |
|-----|--------|
| **◀** (Left Arrow) | Move piece left |
| **▶** (Right Arrow) | Move piece right |
| **▼** (Down Arrow) | Soft drop (move down faster) |
| **▲** (Up Arrow) | Rotate clockwise |
| **Z** | Rotate counter-clockwise |
| **X** | Rotate clockwise |
| **SPACE** | Hard drop (instant drop) |
| **SHIFT** | Hold current piece |
| **P** | Pause/Resume game |
| **R** | Restart game |

### Control Mechanics

- **DAS (Delayed Auto Shift)**: Holding left/right will continuously move the piece after a brief delay
- **Soft Drop**: Pressing down arrow increases score by 1 point per cell
- **Hard Drop**: Space bar instantly drops the piece and awards 2 points per cell
- **Hold**: Can only be used once per piece (resets after piece locks)

---

## 📊 Scoring System

| Action | Base Points | Calculation |
|--------|-------------|-------------|
| **Single Line** | 100 | 100 × level |
| **Double Line** | 300 | 300 × level |
| **Triple Line** | 500 | 500 × level |
| **Tetris (4 lines)** | 800 | 800 × level |
| **Soft Drop** | 1 | 1 point per cell |
| **Hard Drop** | 2 | 2 points per cell |

### Level Progression

- **Level starts at**: 1
- **Level up condition**: Every 10 lines cleared
- **Speed increase**: Drop interval = 1000ms / (1 + (level - 1) × 0.1)
- **Score multiplier**: All line clear scores are multiplied by current level

**Example**: Clearing a Tetris at level 5 = 800 × 5 = **4000 points**

---

## 🏗️ Architecture

### Project Structure

```
wasm-tetris/
├── src/
│   ├── lib.rs          # WASM entry point and module exports
│   ├── game.rs         # Core game state and logic
│   ├── tetromino.rs    # Piece definitions and SRS rotation
│   ├── input.rs        # Keyboard event handling
│   ├── renderer.rs     # Canvas 2D rendering engine
│   └── audio.rs        # WebAudio sound effects
├── docs/
│   ├── PLAN.md         # Detailed project plan
│   └── CHANGELOG.md    # Version history
├── Cargo.toml          # Rust dependencies
├── index.html          # Web interface
├── build.sh            # Build automation script
└── README.md           # This file
```

### System Diagram

```
┌──────────────────────────────────────────────────┐
│              Browser (Chrome/macOS)              │
├──────────────────────────────────────────────────┤
│  index.html                                      │
│  ├─ Canvas element (400×600px)                   │
│  └─ WASM module loader                           │
└────────────────┬─────────────────────────────────┘
                 │
                 ▼
┌──────────────────────────────────────────────────┐
│         Rust/WASM (wasm_tetris.wasm)             │
├──────────────────────────────────────────────────┤
│  ┌────────────────────────────────────────────┐  │
│  │  Game State Manager (game.rs)             │  │
│  │  • Board: 10×20 grid                      │  │
│  │  • Current piece                          │  │
│  │  • Next piece queue                       │  │
│  │  • Hold piece                             │  │
│  │  • Score, level, lines                    │  │
│  │  • State machine (Playing/Paused/GameOver)│  │
│  └────────────────────────────────────────────┘  │
│                                                   │
│  ┌────────────────────────────────────────────┐  │
│  │  Tetromino System (tetromino.rs)          │  │
│  │  • 7 piece types (I,O,T,S,Z,J,L)          │  │
│  │  • SRS rotation with wall kicks          │  │
│  │  • Random piece generation                │  │
│  └────────────────────────────────────────────┘  │
│                                                   │
│  ┌────────────────────────────────────────────┐  │
│  │  Input Handler (input.rs)                 │  │
│  │  • Keyboard event listeners               │  │
│  │  • Key state tracking                     │  │
│  │  • DAS (Delayed Auto Shift)               │  │
│  └────────────────────────────────────────────┘  │
│                                                   │
│  ┌────────────────────────────────────────────┐  │
│  │  Renderer (renderer.rs)                   │  │
│  │  • Canvas 2D context (web-sys)            │  │
│  │  • Board grid rendering                   │  │
│  │  • Piece drawing (current + ghost)        │  │
│  │  • HUD overlays (score, level, next, hold)│  │
│  │  • Pause/Game Over screens                │  │
│  └────────────────────────────────────────────┘  │
│                                                   │
│  ┌────────────────────────────────────────────┐  │
│  │  Audio Engine (audio.rs)                  │  │
│  │  • AudioContext (web-sys)                 │  │
│  │  • Oscillator-based tone synthesis        │  │
│  │  • Sound effects: move, rotate, drop, etc.│  │
│  └────────────────────────────────────────────┘  │
│                                                   │
│  ┌────────────────────────────────────────────┐  │
│  │  Main Loop (lib.rs → game.rs)             │  │
│  │  • requestAnimationFrame integration      │  │
│  │  • Delta time calculation                 │  │
│  │  • 60 FPS rendering                       │  │
│  │  • Gravity system (auto-drop)             │  │
│  └────────────────────────────────────────────┘  │
│                                                   │
│  ┌────────────────────────────────────────────┐  │
│  │  LocalStorage (web-sys)                   │  │
│  │  • Best score persistence                 │  │
│  │  • Load on game start                     │  │
│  │  • Save on game over                      │  │
│  └────────────────────────────────────────────┘  │
└──────────────────────────────────────────────────┘
```

### Key Technologies

- **Rust 2021**: Systems programming language with memory safety
- **wasm-bindgen**: Rust/JavaScript interop library
- **web-sys**: Rust bindings for Web APIs (Canvas, Audio, Storage, Events)
- **js-sys**: Rust bindings for JavaScript built-in objects
- **WebAssembly**: Portable binary instruction format for the web

---

## 🧪 Testing Checklist

Before considering the game complete, verify all of the following:

### Core Mechanics
- [ ] All 7 tetrominoes spawn correctly (I, O, T, S, Z, J, L)
- [ ] Pieces move left, right, and down without glitches
- [ ] Rotation works in both directions (clockwise and counter-clockwise)
- [ ] Wall kicks allow rotation near edges
- [ ] Collision detection prevents pieces from overlapping
- [ ] Pieces lock after landing

### Scoring & Progression
- [ ] Single line clear awards 100 × level points
- [ ] Double line clear awards 300 × level points
- [ ] Triple line clear awards 500 × level points
- [ ] Tetris (4 lines) awards 800 × level points
- [ ] Soft drop adds 1 point per cell
- [ ] Hard drop adds 2 points per cell
- [ ] Level increases every 10 lines
- [ ] Speed increases with each level

### Advanced Features
- [ ] Hold piece works correctly (swaps current with held)
- [ ] Hold can only be used once per piece
- [ ] Next piece preview displays correctly
- [ ] Ghost piece shows hard drop position
- [ ] Hard drop is instantaneous

### UI & UX
- [ ] Score displays and updates correctly
- [ ] Best score persists across browser sessions
- [ ] Level displays correctly
- [ ] Lines cleared counter is accurate
- [ ] Pause overlay appears when P is pressed
- [ ] Game Over screen appears when pieces reach top
- [ ] Restart (R) resets the game properly

### Audio
- [ ] Move sound plays when piece moves left/right
- [ ] Rotate sound plays on rotation
- [ ] Hard drop sound plays on space bar
- [ ] Line clear sound plays when lines are cleared
- [ ] Audio can be toggled (if implemented)

### Performance
- [ ] Game runs at smooth 60 FPS
- [ ] No lag or frame drops during gameplay
- [ ] WASM module loads quickly (<2 seconds)
- [ ] Memory usage is stable (no leaks)

### Browser Compatibility
- [ ] Works in Chrome (primary target)
- [ ] Works in Firefox
- [ ] Works in Safari
- [ ] Works in Edge

---

## 🐛 Troubleshooting

### Issue: "Failed to load WASM module"

**Solution**:
- Ensure you're serving the files via HTTP (not `file://`)
- Use `python3 -m http.server` or similar
- Check browser console for specific error messages
- Verify `pkg/` directory exists and contains `.wasm` files

### Issue: "Rust/Cargo not found"

**Solution**:
```bash
# Install Rust
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
source $HOME/.cargo/env

# Verify installation
cargo --version
rustc --version
```

### Issue: "wasm-pack command not found"

**Solution**:
```bash
cargo install wasm-pack
```

### Issue: "Build fails with dependency errors"

**Solution**:
```bash
# Update Rust toolchain
rustup update

# Clean build artifacts
cargo clean

# Rebuild
./build.sh
```

### Issue: "No sound in the game"

**Solution**:
- Check browser audio permissions
- Ensure browser tab is not muted
- Check system volume
- Some browsers require user interaction before enabling audio

### Issue: "Controls not responding"

**Solution**:
- Click on the canvas area to focus
- Ensure no other extensions are intercepting keyboard events
- Check browser console for JavaScript errors

### Issue: "Game runs slowly"

**Solution**:
- Close other browser tabs
- Disable browser extensions
- Try a different browser (Chrome recommended)
- Check CPU usage (other applications may be consuming resources)

---

## 🤝 Contributing

We welcome contributions! Please follow these guidelines:

### Git Workflow

1. **Fork the repository**
2. **Create a feature branch**:
   ```bash
   git checkout -b feature/your-feature-name
   ```

3. **Make your changes** and commit using semantic commit messages:
   ```
   feat: add T-spin detection
   fix: correct rotation wall kick behavior
   docs: update scoring table in README
   refactor: optimize rendering loop
   test: add unit tests for collision detection
   chore: update dependencies
   ```

4. **Push to your fork**:
   ```bash
   git push origin feature/your-feature-name
   ```

5. **Create a Pull Request** against `main` branch

### Commit Message Format

```
<type>(<scope>): <subject>

<body>

<footer>
```

**Types**: `feat`, `fix`, `docs`, `style`, `refactor`, `test`, `chore`  
**Scope**: `game`, `render`, `input`, `audio`, `build`, etc.  
**Subject**: Short description (imperative mood, lowercase)

**Example**:
```
feat(game): implement T-spin detection and bonus scoring

- Add T-spin detection algorithm
- Award bonus points for T-spin singles/doubles
- Update scoring display to show T-spin indicators

Closes #42
```

### Code Standards

- Follow Rust idioms and best practices
- Run `cargo fmt` before committing
- Run `cargo clippy` and fix warnings
- Add comments for complex logic
- Keep functions small and focused
- Write descriptive variable names

### Testing

- Test your changes in Chrome (macOS)
- Run through the testing checklist above
- Document any new features in README
- Update CHANGELOG.md

---

## 📜 License

This project is licensed under the **MIT License**.

```
MIT License

Copyright (c) 2025 wasm-tetris contributors

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.
```

---

## 🎯 Roadmap

Future enhancements being considered:

- [ ] **Mobile touch controls** (swipe gestures)
- [ ] **Multiplayer mode** (WebRTC peer-to-peer)
- [ ] **Leaderboard system** (global high scores)
- [ ] **Custom themes** (color schemes, backgrounds)
- [ ] **Particle effects** (explosions on line clear)
- [ ] **Music tracks** (background music with WebAudio)
- [ ] **Replay system** (save and playback games)
- [ ] **Hard mode** (faster gravity, no ghost piece)
- [ ] **Tutorial mode** (guided learning)
- [ ] **Achievements system** (unlock badges)

---

## 🙏 Acknowledgments

- **Tetris Guideline**: Based on official Tetris gameplay standards
- **SRS Rotation**: Super Rotation System implementation
- **Rust Community**: For excellent WebAssembly tooling
- **wasm-bindgen Team**: For seamless Rust/JS interop

---

## 📚 References

- [Tetris Guideline](https://tetris.wiki/Tetris_Guideline)
- [SRS Rotation System](https://tetris.wiki/Super_Rotation_System)
- [Rust WebAssembly Book](https://rustwasm.github.io/docs/book/)
- [wasm-bindgen Documentation](https://rustwasm.github.io/wasm-bindgen/)
- [web-sys API Reference](https://rustwasm.github.io/wasm-bindgen/api/web_sys/)

---

## 📞 Contact

For questions, issues, or suggestions:
- **Open an issue** on GitHub
- **Submit a pull request** with improvements
- **Star the repository** if you enjoy the game! ⭐

---

<div align="center">

**Built with ❤️ using Rust and WebAssembly**

🎮 [Play Now](#-quick-start-macos) | 📖 [Documentation](#-architecture) | 🤝 [Contribute](#-contributing)

</div>
