# 🎮 WASM Tetris

A fun hobby project: classic Tetris built with **Rust** and compiled to **WebAssembly**. 

By [@chrisurf](https://github.com/chrisurf) 🚀

---

## ✨ What's Inside

- 🧩 All 7 classic tetrominoes
- 🔄 SRS rotation system with wall kicks
- 📊 Proper scoring (singles, doubles, triples, Tetris!)
- 📈 Level progression with increasing speed
- 🎯 Hold piece and next piece preview
- 👻 Ghost piece for perfect drops
- 🎵 Simple sound effects
- 💾 Best score saved locally
- ⌨️ Smooth keyboard controls

---

## 📷 Screenshots

![Screenshot 1](docs/img/wasm-tetris.png)

---

## 🚀 Quick Start

Need Rust? Get it here: https://rustup.rs/

```bash
git clone git@github.com:chrisurf/wasm-tetris.git
cd wasm-tetris
./build.sh
python3 -m http.server 8080
```

Then open http://localhost:8080 and play! 🎮

---

## 🎮 Controls

| Key | Action |
|-----|--------|
| **Arrow Keys** | Move and rotate pieces |
| **Z/X** | Rotate left/right |
| **Space** | Hard drop |
| **Shift** | Hold piece |
| **P** | Pause |
| **R** | Restart |

---

## �️ Tech Stack

- **Rust** - Because why not? 🦀
- **WebAssembly** - For that sweet native performance
- **Canvas 2D** - Old school rendering
- **Web APIs** - Audio, storage, events

Built with `wasm-bindgen` and a lot of ☕

---

## 📜 License

MIT - Do whatever you want with it!
