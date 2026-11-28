# HiveUI

A dark, desktop AI-chat interface starter built with **Rust + Slint**. The UI is based on the supplied reference screenshots and includes an expandable sidebar, recent conversations, a welcome screen, and a message composer.

## Features

- Collapsed icon rail and expanded sidebar with recent conversations
- New Chat, Search, MCP Servers, and Settings navigation callbacks
- Selectable, independently scrollable conversation list
- Multiline message editor and send callback
- Model/context badges (`qwen3`, `4B`, `thinking`, `2507`)
- Dark theme and responsive main content area
- No backend required; interactions are logged to the terminal

## Requirements

- Rust toolchain (stable) and Cargo
- A desktop environment supported by Slint

## Run

```bash
cargo run
```

## Build a release binary

```bash
cargo build --release
```

## Project structure

```text
HiveUI/
├── Cargo.toml
├── build.rs
├── README.md
├── src/
│   ├── main.rs
│   └── ui/
│       └── app.slint
└── assets/
    └── icons/
```

## Backend integration points

`src/main.rs` currently provides mock event handling:

- `send-message`: receives submitted message text
- `new-chat`: starts a new chat action
- `navigation`: receives `Search`, `MCP Servers`, `Settings`, or `Attach file`
- `conversation-selected`: receives the selected conversation title

Connect these callbacks to your model runtime, persistence layer, file picker, and MCP client when you are ready.

## Notes

The project targets Slint 1.13. The build script compiles `src/ui/app.slint` during Cargo builds. This environment did not have Rust/Cargo installed, so the project could not be compiled or runtime-verified here. Run `cargo check` and `cargo run` on a machine with the Rust toolchain installed; if your installed Slint toolchain reports API or syntax differences, use the compiler diagnostics to adjust the UI file.
