# Contributing to WebAssembly Tetris

Thank you for your interest in contributing! This document provides guidelines and best practices for contributing to the project.

---

## 🌟 How to Contribute

### Reporting Bugs

1. **Check existing issues** to avoid duplicates
2. **Use the bug report template** when creating a new issue
3. **Provide detailed information**:
   - Browser and version
   - Operating system
   - Steps to reproduce
   - Expected vs actual behavior
   - Screenshots if applicable
   - Console error messages

### Suggesting Features

1. **Search existing feature requests** first
2. **Create a detailed proposal** including:
   - Use case and motivation
   - Proposed implementation approach
   - Potential drawbacks
   - Alternatives considered

### Submitting Pull Requests

1. **Fork the repository**
2. **Create a feature branch** from `main`
3. **Make your changes** following our code standards
4. **Write/update tests** as needed
5. **Update documentation** (README, comments, etc.)
6. **Commit with semantic messages**
7. **Push to your fork**
8. **Open a pull request** against `main`

---

## 🔀 Git Workflow

### Branch Naming

Use descriptive branch names following this pattern:

```
<type>/<short-description>
```

**Types**:
- `feature/` - New features
- `fix/` - Bug fixes
- `docs/` - Documentation updates
- `refactor/` - Code refactoring
- `test/` - Test additions/updates
- `chore/` - Maintenance tasks

**Examples**:
```
feature/tspin-detection
fix/rotation-wall-kick
docs/update-scoring-table
refactor/optimize-renderer
test/add-collision-tests
chore/update-dependencies
```

### Commit Messages

Follow the **Conventional Commits** specification:

```
<type>(<scope>): <subject>

[optional body]

[optional footer]
```

#### Types

- `feat`: New feature
- `fix`: Bug fix
- `docs`: Documentation only
- `style`: Code style (formatting, missing semicolons, etc.)
- `refactor`: Code change that neither fixes a bug nor adds a feature
- `perf`: Performance improvement
- `test`: Adding or updating tests
- `chore`: Maintenance tasks (dependencies, build, etc.)

#### Scopes

- `game` - Core game logic
- `render` - Rendering system
- `input` - Input handling
- `audio` - Audio engine
- `tetromino` - Piece definitions
- `build` - Build system
- `docs` - Documentation

#### Examples

```
feat(game): add T-spin detection and bonus scoring

Implements T-spin detection algorithm based on the last rotation
performed. Awards bonus points for T-spin singles and doubles.

Closes #42
```

```
fix(render): correct ghost piece position calculation

The ghost piece was appearing one row too high when near the
bottom of the board.

Fixes #58
```

```
docs(readme): update installation instructions for Windows

Added specific steps for Windows users including PowerShell
commands and common troubleshooting steps.
```

---

## 💻 Development Setup

### Prerequisites

```bash
# Install Rust
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
source $HOME/.cargo/env

# Add WebAssembly target
rustup target add wasm32-unknown-unknown

# Install wasm-pack
cargo install wasm-pack

# Install development tools
cargo install cargo-watch  # Auto-rebuild on changes
cargo install cargo-edit   # Manage dependencies
```

### Building

```bash
# Development build
wasm-pack build --target web --out-dir pkg --dev

# Production build (optimized)
wasm-pack build --target web --out-dir pkg --release

# Using the build script
./build.sh
```

### Testing

```bash
# Run Rust tests
cargo test

# Format code
cargo fmt

# Lint code
cargo clippy -- -D warnings

# Run all checks
cargo fmt && cargo clippy && cargo test
```

### Local Development Server

```bash
# Python 3
python3 -m http.server 8080

# Node.js (if you have http-server installed)
npx http-server -p 8080

# Rust (if you have miniserve installed)
cargo install miniserve
miniserve . -p 8080
```

---

## 📝 Code Standards

### Rust Guidelines

1. **Follow Rust idioms**:
   - Use `Result` and `Option` for error handling
   - Prefer `&str` over `String` for function parameters
   - Use iterators instead of loops where appropriate
   - Leverage the type system for safety

2. **Naming conventions**:
   - `snake_case` for functions and variables
   - `PascalCase` for types and structs
   - `SCREAMING_SNAKE_CASE` for constants

3. **Documentation**:
   - Add doc comments (`///`) for public APIs
   - Include examples in doc comments when helpful
   - Document panics and edge cases

4. **Error handling**:
   - Use `?` operator for propagating errors
   - Return `Result` for fallible operations
   - Log errors to console in WASM context

### Code Organization

- **Keep modules focused**: Each file should have a single responsibility
- **Minimize public APIs**: Only expose what's necessary
- **Avoid global state**: Use dependency injection where possible
- **Write small functions**: Aim for <50 lines per function

### Performance

- **Profile before optimizing**: Don't guess, measure
- **Avoid unnecessary allocations**: Reuse buffers when possible
- **Use appropriate data structures**: HashMap vs Vec, etc.
- **Minimize WASM/JS boundary crossings**: Batch operations

---

## 🧪 Testing Guidelines

### What to Test

- **Core game logic**: Piece movement, rotation, collision
- **Scoring calculations**: All line clear combinations
- **Edge cases**: Boundary conditions, empty board, full board
- **State transitions**: Playing → Paused → GameOver

### Test Structure

```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_single_line_score() {
        let mut game = Game::new_for_testing();
        game.clear_lines(1);
        assert_eq!(game.score, 100);
    }
}
```

### Manual Testing Checklist

Before submitting a PR, verify:
- [ ] All features work in Chrome (macOS)
- [ ] No console errors
- [ ] Smooth 60 FPS performance
- [ ] Controls are responsive
- [ ] Audio plays correctly
- [ ] LocalStorage persists data
- [ ] Game can be restarted
- [ ] Pause/resume works

---

## 📚 Documentation

### Code Comments

```rust
/// Calculates the ghost piece position for hard drop preview.
///
/// Returns the Y coordinate where the current piece would land
/// if dropped immediately, or None if no piece is active.
///
/// # Examples
///
/// ```
/// let ghost_y = game.calculate_ghost_position();
/// ```
fn calculate_ghost_position(&self) -> Option<i32> {
    // Implementation
}
```

### README Updates

When adding features, update:
- Features list
- Controls table (if adding new controls)
- Architecture diagram (if adding new modules)
- Testing checklist
- Troubleshooting section (if applicable)

---

## 🔍 Code Review Process

### For Contributors

- **Self-review** before submitting
- **Keep PRs focused**: One feature/fix per PR
- **Write descriptive PR descriptions**
- **Link related issues**: Use "Closes #123" syntax
- **Respond to feedback** promptly
- **Resolve merge conflicts** before requesting review

### For Reviewers

- **Be respectful and constructive**
- **Explain reasoning** for suggested changes
- **Focus on**: correctness, maintainability, performance
- **Approve when ready**: Don't block on minor style issues
- **Test the changes** locally when possible

---

## 📋 Pull Request Template

```markdown
## Description
Brief description of changes

## Type of Change
- [ ] Bug fix (non-breaking change)
- [ ] New feature (non-breaking change)
- [ ] Breaking change
- [ ] Documentation update

## Testing
- [ ] Tested in Chrome (macOS)
- [ ] No console errors
- [ ] Smooth performance
- [ ] All manual tests pass

## Checklist
- [ ] Code follows style guidelines
- [ ] Self-reviewed code
- [ ] Commented complex logic
- [ ] Updated documentation
- [ ] No new warnings from clippy
- [ ] Added tests if applicable

## Related Issues
Closes #(issue number)

## Screenshots (if applicable)
```

---

## 🚀 Release Process

### Versioning

Follow [Semantic Versioning](https://semver.org/):

- **MAJOR**: Breaking changes
- **MINOR**: New features (backward compatible)
- **PATCH**: Bug fixes (backward compatible)

### Release Checklist

1. Update version in `Cargo.toml`
2. Update `CHANGELOG.md` with release notes
3. Commit: `chore: bump version to X.Y.Z`
4. Tag: `git tag -a vX.Y.Z -m "Release vX.Y.Z"`
5. Push: `git push origin main --tags`
6. Build release: `./build.sh`
7. Verify build works locally
8. Create GitHub release with notes

---

## 🎯 Areas for Contribution

Looking for ideas? Consider these areas:

### High Priority
- [ ] Add unit tests for core game logic
- [ ] Improve mobile compatibility
- [ ] Optimize rendering performance
- [ ] Add accessibility features (keyboard navigation, screen reader support)

### Medium Priority
- [ ] Implement T-spin detection
- [ ] Add particle effects for line clears
- [ ] Create custom themes
- [ ] Add background music

### Low Priority
- [ ] Multiplayer mode
- [ ] Replay system
- [ ] Global leaderboard
- [ ] Achievement system

---

## 📞 Getting Help

- **GitHub Issues**: For bugs and feature requests
- **Discussions**: For questions and general discussion
- **Code Review**: Request review in your PR

---

## 🙏 Recognition

Contributors are recognized in:
- GitHub contributors list
- Release notes
- Project README (for significant contributions)

Thank you for contributing to WebAssembly Tetris! 🎮
