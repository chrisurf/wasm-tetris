# Setup and Build Verification Guide

This document provides detailed instructions for setting up your development environment and verifying that the WebAssembly Tetris game builds and runs correctly.

---

## 📋 Prerequisites Checklist

Before building the project, ensure you have the following installed:

- [ ] **Rust** (latest stable version)
- [ ] **wasm-pack** (WebAssembly build tool)
- [ ] **Web browser** (Chrome recommended for macOS)
- [ ] **HTTP server** (Python 3, Node.js, or similar)
- [ ] **Git** (for version control)

---

## 🛠️ Step-by-Step Setup

### 1. Install Rust

**For macOS/Linux**:
```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

Follow the on-screen instructions, then:
```bash
source $HOME/.cargo/env
```

**Verify installation**:
```bash
rustc --version
cargo --version
```

Expected output (versions may vary):
```
rustc 1.75.0 (82e1608df 2023-12-21)
cargo 1.75.0 (1d8b05cdd 2023-11-20)
```

---

### 2. Add WebAssembly Target

```bash
rustup target add wasm32-unknown-unknown
```

**Verify**:
```bash
rustup target list | grep wasm32-unknown-unknown
```

Expected output:
```
wasm32-unknown-unknown (installed)
```

---

### 3. Install wasm-pack

```bash
cargo install wasm-pack
```

This may take several minutes.

**Verify**:
```bash
wasm-pack --version
```

Expected output:
```
wasm-pack 0.12.1
```

---

### 4. Clone the Repository

```bash
cd ~/Workspace/devops/ghub
git clone <repository-url> wasm-tetris
cd wasm-tetris
```

---

## 🔨 Building the Project

### Option 1: Using the Build Script (Recommended)

```bash
./build.sh
```

This script will:
1. Check if wasm-pack is installed
2. Build the project in release mode
3. Generate WASM bindings in `pkg/` directory
4. Provide instructions for running the game

**Expected output**:
```
🎮 Building WebAssembly Tetris...
📦 Building WASM module...
[INFO]: Checking for the Wasm target...
[INFO]: Compiling to Wasm...
   Compiling wasm-tetris v1.0.0
    Finished release [optimized] target(s) in 45.23s
[INFO]: Installing wasm-bindgen...
[INFO]: Optimizing wasm binaries with `wasm-opt`...
[INFO]: Optional fields missing from Cargo.toml: 'description', 'repository', and 'license'. These are not necessary, but recommended
[INFO]: ✨   Done in 46.12s
✅ Build complete!

To run the game:
1. Start a local server: python3 -m http.server 8080
2. Open http://localhost:8080 in Chrome
```

---

### Option 2: Manual Build

```bash
wasm-pack build --target web --out-dir pkg --release
```

---

## 🚀 Running the Game

### Step 1: Start a Local Web Server

**Python 3** (recommended):
```bash
python3 -m http.server 8080
```

**Node.js** (if you have `http-server` installed):
```bash
npx http-server -p 8080
```

**Rust** (if you have `miniserve` installed):
```bash
cargo install miniserve
miniserve . -p 8080
```

---

### Step 2: Open in Browser

1. Open **Chrome** (or your preferred browser)
2. Navigate to: `http://localhost:8080`
3. The game should load automatically

**Expected behavior**:
- You should see "TETRIS" title
- Canvas game board with grid
- Controls reference below the game
- "Loading WebAssembly module..." message should disappear quickly
- Game should be playable immediately

---

## ✅ Verification Checklist

After the game loads, verify the following:

### Visual Elements
- [ ] Game board (10×20 grid) is visible
- [ ] Title "TETRIS" appears at the top
- [ ] Controls reference is displayed
- [ ] Right-side HUD shows: SCORE, BEST, LEVEL, LINES, NEXT, HOLD

### Gameplay
- [ ] Tetromino appears at the top of the board
- [ ] Piece falls automatically (gravity)
- [ ] Arrow keys move the piece left/right/down
- [ ] Z/X keys rotate the piece
- [ ] Space bar performs hard drop
- [ ] Shift key holds the current piece
- [ ] P key pauses/resumes the game
- [ ] R key restarts the game

### Scoring
- [ ] Score increases when clearing lines
- [ ] Level increases every 10 lines
- [ ] Speed increases with level
- [ ] Best score persists after refresh

### Audio
- [ ] Sound plays when moving pieces
- [ ] Sound plays when rotating
- [ ] Sound plays on hard drop
- [ ] Sound plays when clearing lines

### Performance
- [ ] Game runs smoothly (60 FPS)
- [ ] No lag or stuttering
- [ ] No console errors (check browser DevTools)

---

## 🐛 Troubleshooting

### Build Errors

#### Error: `rustc not found`
**Solution**: Rust is not installed or not in PATH
```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
source $HOME/.cargo/env
```

#### Error: `wasm-pack not found`
**Solution**: Install wasm-pack
```bash
cargo install wasm-pack
```

#### Error: `error: failed to download ...`
**Solution**: Network issues or crates.io is down
```bash
# Try again with cargo's offline mode disabled
cargo clean
./build.sh
```

#### Error: `linking with 'rust-lld' failed`
**Solution**: Add wasm32 target
```bash
rustup target add wasm32-unknown-unknown
```

---

### Runtime Errors

#### Error: "Failed to load WASM module"
**Cause**: Files not served via HTTP

**Solution**: Ensure you're using a web server
```bash
# Don't open index.html directly as file://
# Instead, use HTTP:
python3 -m http.server 8080
# Then open http://localhost:8080
```

#### Error: "Module not found: pkg/wasm_tetris.js"
**Cause**: Build didn't complete successfully

**Solution**: Rebuild the project
```bash
cargo clean
./build.sh
```

#### Error: Console shows "Uncaught TypeError"
**Cause**: WASM/JS version mismatch

**Solution**: Clear browser cache and rebuild
```bash
# Clear cache in Chrome:
# DevTools → Application → Clear storage → Clear site data

# Rebuild:
cargo clean
./build.sh
```

---

### Performance Issues

#### Game runs slowly (< 60 FPS)
**Possible causes**:
- Other browser tabs consuming resources
- Browser extensions interfering
- Hardware limitations

**Solutions**:
```bash
# 1. Close other tabs
# 2. Disable browser extensions
# 3. Try different browser
# 4. Check CPU usage:
top  # macOS/Linux
```

#### High memory usage
**Solution**: Refresh the page or restart the game with 'R' key

---

### Audio Issues

#### No sound
**Possible causes**:
- Browser audio is muted
- System volume is off
- Audio context requires user interaction

**Solutions**:
1. Check browser tab isn't muted (look for speaker icon)
2. Check system volume
3. Click on the canvas to ensure focus
4. Check browser audio permissions

---

## 📊 Build Output Analysis

### Successful Build

After running `./build.sh`, you should see:

```
pkg/
├── wasm_tetris.d.ts
├── wasm_tetris.js
├── wasm_tetris_bg.wasm
├── wasm_tetris_bg.wasm.d.ts
└── package.json
```

**File sizes** (approximate):
- `wasm_tetris_bg.wasm`: ~50-100 KB (release mode)
- `wasm_tetris.js`: ~5-10 KB

### Release vs Debug Builds

| Build Type | Command | Size | Performance |
|------------|---------|------|-------------|
| **Debug** | `wasm-pack build --dev` | ~200 KB | Slower, easier debugging |
| **Release** | `wasm-pack build --release` | ~50 KB | Faster, optimized |

**Recommendation**: Use release builds for production, debug for development.

---

## 🧪 Testing the Build

### Automated Checks

Run these commands to ensure code quality:

```bash
# Format check
cargo fmt --check

# Lint check
cargo clippy -- -D warnings

# Run tests (if any)
cargo test
```

### Manual Testing

Follow the [Testing Checklist](README.md#-testing-checklist) in the main README.

---

## 🔄 Development Workflow

### During Development

1. **Make changes** to Rust source files in `src/`
2. **Rebuild**:
   ```bash
   ./build.sh
   ```
3. **Refresh browser** (Cmd+R on macOS)
4. **Test changes**

### Auto-rebuild on Changes (Optional)

Install `cargo-watch`:
```bash
cargo install cargo-watch
```

Then run:
```bash
cargo watch -s "./build.sh"
```

This will automatically rebuild when you save changes to Rust files.

---

## 📁 Project Structure

```
wasm-tetris/
├── src/
│   ├── lib.rs          # Entry point
│   ├── game.rs         # Game logic
│   ├── tetromino.rs    # Piece definitions
│   ├── input.rs        # Input handling
│   ├── renderer.rs     # Rendering
│   └── audio.rs        # Audio engine
├── pkg/                # Generated WASM output (after build)
├── target/             # Rust build artifacts
├── docs/
│   ├── PLAN.md         # Project plan
│   └── CHANGELOG.md    # Version history
├── Cargo.toml          # Rust dependencies
├── index.html          # Web interface
├── build.sh            # Build script
├── README.md           # Main documentation
├── CONTRIBUTING.md     # Contribution guide
└── LICENSE             # MIT license
```

---

## 🚀 Next Steps

Once you've successfully built and verified the game:

1. **Read the [README.md](README.md)** for full documentation
2. **Try all controls** to familiarize yourself with gameplay
3. **Review the code** in `src/` to understand implementation
4. **Make contributions** following [CONTRIBUTING.md](CONTRIBUTING.md)

---

## 📞 Getting Help

If you encounter issues not covered in this guide:

1. **Check browser console** (F12 → Console tab) for errors
2. **Search existing issues** on GitHub
3. **Create a new issue** with:
   - Your OS and browser version
   - Rust and wasm-pack versions
   - Complete error messages
   - Steps to reproduce

---

## ✅ Success Criteria

You've successfully set up and verified the project when:

- ✅ Build completes without errors
- ✅ `pkg/` directory contains WASM files
- ✅ Game loads in browser without console errors
- ✅ All controls respond correctly
- ✅ Audio plays (optional, but recommended)
- ✅ Game runs smoothly at 60 FPS
- ✅ No memory leaks or performance degradation

**Congratulations! You're ready to play or develop!** 🎮

---

*Last updated: 2025-10-25*
