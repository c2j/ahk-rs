# AHK-RS: Cross-Platform AutoHotkey in Rust

[中文文档](README_CN.md) | [English](README.md)

A modern, cross-platform implementation of AutoHotkey written in Rust, supporting Windows, Linux, and macOS.

## 📚 Documentation

- **[中文使用手册](README_CN.md)** - Complete Chinese documentation
- **[用户指南](docs/用户指南.md)** - Detailed user guide in Chinese
- **[快速参考](docs/快速参考.md)** - Quick reference in Chinese
- **[常见问题](docs/常见问题.md)** - FAQ in Chinese

## 🎯 Goals

- **Cross-Platform**: Single codebase that compiles natively on Windows, Linux, and macOS
- **Performance**: Fast execution with minimal memory footprint
- **Compatibility**: High compatibility with existing AutoHotkey v1 scripts
- **Safety**: Memory-safe implementation with minimal unsafe code
- **Embeddable**: Can be embedded as a library in other Rust applications

## 🚀 Features

### Core Features (Phase 1-3)
- ✅ Hotkeys and hotstrings
- ✅ Basic commands (Send, Run, MsgBox)
- ✅ Control flow (If/Else, Loop)
- ✅ Cross-platform window management
- ✅ Virtual machine with stack-based execution

### Platform Support
| Platform | Hotkeys | Hotstrings | Send | WinActivate | Status |
|----------|---------|------------|------|-------------|--------|
| Windows  | ✔       | ✔          | ✔    | ✔           | ✅ Full |
| Linux    | ✔       | ✔          | ✔    | ◐           | 🚧 X11 |
| macOS    | ✔       | ✔          | ✔    | ◐           | 🚧 Limited |

◐ = Partial support (requires specific permissions/setup)

## 📦 Installation

### From Source
```bash
git clone https://github.com/your-org/ahk-rs
cd ahk-rs
cargo build --release
```

### Pre-built Binaries
Download from [Releases](https://github.com/your-org/ahk-rs/releases)

## 🔧 Usage

### Command Line
```bash
# Run an AHK script
ahk-rs script.ahk

# Interactive mode
ahk-rs --interactive
```

### Embedded in Rust
```rust
use ahk_rt::{Engine, Error};

fn main() -> Result<(), Error> {
    let mut engine = Engine::new();
    engine.load_file("demo.ahk")?;
    engine.run()
}
```

### Example Script
```autohotkey
; demo.ahk - Compatible with original AutoHotkey syntax
^j::
Send, Hello from Rust-AHK
return

::btw::by the way
```

## 🏗️ Architecture

```
ahk-rs/
├── crates/
│   ├── ahk_core/      # Platform-agnostic lexer, parser, VM
│   ├── ahk_platform/  # Platform abstraction layer
│   ├── ahk_builtin/   # Built-in command implementations
│   ├── ahk_rt/        # Embeddable runtime API
│   └── ahk_cli/       # Command-line interface
├── scripts/           # Test scripts and examples
└── tests/             # Integration tests
```

## 🛠️ Development

### Prerequisites
- Rust 1.78+ (MSRV)
- Platform-specific dependencies:
  - **Linux**: X11 development libraries
  - **macOS**: Xcode command line tools
  - **Windows**: Windows SDK

### Building
```bash
# Build all crates
cargo build

# Run tests
cargo test

# Run with debug logging
RUST_LOG=debug cargo run -- script.ahk
```

### Platform-Specific Setup

#### Linux
```bash
# Ubuntu/Debian
sudo apt install libx11-dev libxtst-dev

# Fedora
sudo dnf install libX11-devel libXtst-devel
```

#### macOS
Enable "Accessibility" permissions for the terminal/IDE you're using.

## 📋 Roadmap

- [x] **Phase 0**: Project setup and design
- [x] **Phase 1**: Lexer and parser implementation
- [x] **Phase 2**: Virtual machine and runtime
- [x] **Phase 3**: Platform abstraction layer
- [ ] **Phase 4**: Built-in commands migration
- [ ] **Phase 5**: Cross-platform packaging and CI
- [ ] **Phase 6**: Plugin system and backward compatibility

## 🤝 Contributing

We welcome contributions! Please see [CONTRIBUTING.md](CONTRIBUTING.md) for guidelines.

## 📄 License

Licensed under either of:
- Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE))
- MIT License ([LICENSE-MIT](LICENSE-MIT))

at your option.

## 🙏 Acknowledgments

- Original [AutoHotkey](https://www.autohotkey.com/) project
- Rust community for excellent cross-platform libraries
