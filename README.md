# Oxidoro - A TUI Pomodoro Timer

> **Note**: This project is a test case for the [Amp](https://sourcegraph.com/amp) agentic coding tool. It demonstrates how AI coding agents can be used to build functional TUI applications from scratch.

Oxidoro is a minimalist pomodoro timer built with Rust, featuring a terminal user interface (TUI) with a beautiful 7-segment display for the timer visualization. Boost your productivity with customizable work and rest intervals.

## Features

- **Pomodoro Timer**: Default 25 minutes work / 5 minutes rest
- **Customizable Durations**: Change work and rest times on the fly
- **7-Segment Display**: Large, easy-to-read timer display
- **Full Controls**: Start, pause, resume, and reset functionality
- **Session Tracking**: Visual indication of current session type (Work/Rest)
- **State Display**: Shows whether timer is Idle, Running, or Paused

## Installation

### Prerequisites

- Rust 1.70 or later
- An interactive terminal (won't work in headless environments)

### Build from Source

```bash
git clone <repo-url>
cd oxidoro
cargo build --release
./target/release/oxidoro
```

Or run directly with:

```bash
cargo run
```

## Usage

### Controls

| Key       | Action                         |
| --------- | ------------------------------ |
| **s**     | Start/Resume timer             |
| **p**     | Pause timer                    |
| **r**     | Reset timer                    |
| **w**     | Edit work duration (when idle) |
| **e**     | Edit rest duration (when idle) |
| **↑/↓**   | Increase/decrease edit value   |
| **Enter** | Confirm time changes           |
| **Esc**   | Cancel editing                 |
| **q**     | Quit application               |

### Workflow

1. **View Timer**: Start the app to see the default 25:00 work session
2. **Customize (Optional)**: Press 'w' or 'e' to adjust work/rest times before starting
3. **Start Session**: Press 's' to begin the timer
4. **Work**: Focus while the timer counts down
5. **Auto-Switch**: Timer automatically switches to rest session when work completes
6. **Repeat**: Continue cycling through work and rest sessions

## Architecture

The application is built with:

- **[ratatui](https://ratatui.rs/)**: Modern Rust TUI framework
- **[tokio](https://tokio.rs/)**: Async runtime for event handling
- **[crossterm](https://github.com/crossterm-rs/crossterm)**: Terminal manipulation
- **[atty](https://github.com/softprops/atty)**: TTY detection

### Key Components

- **App**: Main state struct managing timer state, durations, and edit mode
- **TimerState**: Enum tracking Running/Paused/Idle states
- **EditMode**: Enum managing work/rest time editing UI
- **7-Segment Renderer**: Custom ASCII art rendering for timer display

## Development

### Build

```bash
cargo build
```

### Run with Debug Info

```bash
cargo run
```

### Check Code Quality

```bash
cargo clippy
cargo fmt --check
```

### Auto-Format Code

```bash
cargo fmt
```

## Project Structure

```
oxidoro/
├── src/
│   └── main.rs          # Single-file implementation
├── Cargo.toml           # Dependencies and metadata
├── AGENTS.md            # Instructions for AI coding tools
└── README.md            # This file
```

## License

This project is provided as-is for educational and testing purposes.
