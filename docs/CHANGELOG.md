# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [1.0.0] - 2025-10-25

### Added
- 🎮 **Complete Tetris gameplay** with all 7 classic tetrominoes (I, O, T, S, Z, J, L)
- 🔄 **SRS rotation system** with wall kicks for smooth gameplay
- 📊 **Full scoring system**:
  - Single line: 100 × level
  - Double: 300 × level
  - Triple: 500 × level
  - Tetris: 800 × level
  - Soft drop: 1 point per cell
  - Hard drop: 2 points per cell
- 📈 **Level progression** (increases every 10 lines with speed scaling)
- 🎨 **Canvas 2D rendering**:
  - Main game board (10×20 grid)
  - Ghost piece for hard drop preview
  - Next piece preview
  - Hold piece display
  - Comprehensive HUD (score, level, lines, best score)
- ⌨️ **Full keyboard controls**:
  - Arrow keys for movement
  - Z/X for rotation
  - Space for hard drop
  - Shift for hold piece
  - P for pause/resume
  - R for restart
- 🎵 **WebAudio sound effects**:
  - Movement sounds
  - Rotation feedback
  - Hard drop impact
  - Line clear celebration
- 💾 **LocalStorage persistence** for best score tracking
- ⏸️ **Pause/Resume functionality**
- 🔄 **Restart capability**
- 📱 **Responsive design** with smooth 60 FPS rendering
- 🎯 **DAS (Delayed Auto Shift)** for responsive controls
- 🏗️ **Complete project structure**:
  - Modular Rust codebase
  - wasm-bindgen integration
  - Build automation script
  - Comprehensive documentation

### Technical Details
- Built with **Rust 2021 edition**
- Compiled to **WebAssembly** using wasm-bindgen
- Uses **web-sys** for browser API bindings
- Targets **wasm32-unknown-unknown**
- Optimized release builds with LTO

### Documentation
- 📖 Complete README.md with:
  - Quick start guide for macOS
  - Full controls reference
  - Detailed scoring table
  - Architecture diagrams
  - Testing checklist
  - Troubleshooting guide
  - Contributing guidelines
- 📝 Project plan (PLAN.md) with MCS framework
- 📄 MIT License
- 📋 This changelog

---

## [Unreleased]

### Planned Features
- Mobile touch controls
- Multiplayer mode
- Global leaderboards
- Custom themes
- Particle effects
- Background music
- Replay system
- Hard mode
- Tutorial mode
- Achievement system

---

## Release Tags

- **v1.0.0** - Initial stable release (2025-10-25)

---

## Contributing

See [CONTRIBUTING.md](CONTRIBUTING.md) for guidelines on:
- Branch naming conventions
- Commit message format
- Pull request process
- Code standards

---

[1.0.0]: https://github.com/your-repo/wasm-tetris/releases/tag/v1.0.0
[Unreleased]: https://github.com/your-repo/wasm-tetris/compare/v1.0.0...HEAD
