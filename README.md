# Meow

A minimal, zero-bloat, cross-platform GUI text editor in Rust using GPUI + embedded Neovim (`nvim --embed`) over msgpack-RPC.

## Architecture

Meow follows strict Clean Architecture boundaries with four crates:

```bash
crates/meow-core   - Pure domain types & traits (zero gpui/nvim deps)
crates/meow-engine - nvim --embed backend over async msgpack-RPC
crates/meow-ui     - Minimal GPUI frontend (grid canvas, cursor, highlights)
crates/meow-app    - Thin binary wiring dependency injection
```

### Layer Mapping

| Layer | Crate | Responsibility |
|-------|-------|----------------|
| Entities | meow-core | GridBuffer, Cell, HighlightAttr, CursorState, GridEvent, EditorAction, EditorEngine, Plugin |
| Interface Adapters | meow-engine | NvimEngine (adapts nvim msgpack-RPC to EditorEngine) |
| Frameworks & Drivers | meow-ui, meow-app | GPUI frontend, application bootstrap, CLI |

## Prerequisites

- Rust stable (1.87+) via [rustup](https://rustup.rs/)
- Neovim 0.12+ (`nvim --embed` support)

## Build

```bash
cd project
cargo build --workspace
```

## Test

```bash
cargo test --workspace
```

## Run

```bash
cargo run -p meow-app -- path/to/file.txt
```

## Performance Guardrails

- 120 FPS motion: Buffer Neovim redraw ops in memory, emit one state update per `flush` event
- Zero `.unwrap()`/`.expect()` in production paths
- Every `.rs` file under ~200 lines, single-responsibility
- Always use inner `cx` inside GPUI entity update closures
- Clean shutdown: window close or `:q` terminates embedded nvim

## License

MIT