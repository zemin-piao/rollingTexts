# Rolling Texts - Professional Teleprompter

A modern, feature-rich teleprompter application built in Rust with egui. Perfect for video recording, live streaming, presentations, and public speaking.

![Rolling Texts Demo](https://img.shields.io/badge/Rust-000000?style=for-the-badge&logo=rust&logoColor=white)
![Platform](https://img.shields.io/badge/Platform-Windows%20%7C%20macOS%20%7C%20Linux-blue?style=for-the-badge)

## ✨ Features

### 🎯 Professional Teleprompter
- **Traditional upward scrolling** - Text flows upward through a central reading zone
- **Smooth, customizable speed** - Adjustable from 10-200 pixels per second
- **Large, readable fonts** - Font sizes from 18-72 points
- **Centered text display** - Easy-to-read format for any distance

### 🎨 Visual Modes
- **Black background mode** - Classic teleprompter look with white text on black
- **Transparent mode** - Overlay text on any background (video calls, presentations)
- **Text outlining** - Automatic black outline in transparent mode for readability
- **Fullscreen support** - F11 for distraction-free reading

### ⌨️ Keyboard Shortcuts
- **Space** - Start/Stop scrolling
- **R** - Reset to beginning
- **T** - Toggle transparent background
- **Tab** - Show/Hide controls
- **F11** - Toggle fullscreen

### 🎛️ User Interface
- **Simplified controls** - Essential buttons only
- **Hideable interface** - Clean presentation mode
- **Real-time adjustments** - Change speed and font size while scrolling
- **Multi-line text input** - Easy script editing

## 🚀 Getting Started

### Prerequisites
- Rust (latest stable version)
- Cargo package manager

### Installation

1. **Clone the repository:**
   ```bash
   git clone https://github.com/yourusername/rolling-texts.git
   cd rolling-texts
   ```

2. **Build and run:**
   ```bash
   cargo run
   ```

### Quick Start

1. **Enter your text** in the input area at the top
2. **Click "Load Text"** to prepare your script
3. **Adjust speed and font size** to your preference
4. **Press Space** or click "▶ Start" to begin scrolling
5. **Press Tab** to hide controls for clean presentation
6. **Press F11** for fullscreen mode

## 📖 Usage Guide

### Basic Operation
1. Type or paste your script into the text input area
2. Click "Load Text" to load it into the teleprompter
3. Use the speed slider to set your reading pace
4. Use the font size slider for optimal readability
5. Press Space to start/stop, R to reset

### Professional Tips
- **For video recording**: Use transparent mode to overlay on your video feed
- **For presentations**: Use fullscreen mode with hidden controls
- **For practice**: Start with slower speeds and increase gradually
- **For different distances**: Adjust font size based on your reading distance

### Transparency Mode
Perfect for:
- **Video calls** - Overlay script on Zoom/Teams
- **Live streaming** - Show script over streaming software
- **Presentations** - Display notes over slides
- **Screen recording** - Record only the text without background

## ⚙️ Configuration

### Keyboard Shortcuts Reference
| Key | Action |
|-----|--------|
| `Space` | Start/Stop scrolling |
| `R` | Reset to beginning |
| `T` | Toggle transparency |
| `Tab` | Show/Hide controls |
| `F11` | Toggle fullscreen |

### Default Settings
- **Font Size**: 36pt
- **Scroll Speed**: 50 pixels/second
- **Background**: Black (opaque)
- **Controls**: Visible

## 🛠️ Development

### Building from Source
```bash
# Debug build
cargo build

# Release build (optimized)
cargo build --release

# Run with development features
cargo run
```

### Dependencies
- `eframe` - Cross-platform GUI framework
- `egui` - Immediate mode GUI library

## 📋 System Requirements

### Minimum Requirements
- **OS**: Windows 10, macOS 10.14, or Linux (Ubuntu 18.04+)
- **RAM**: 100MB
- **CPU**: Any modern processor
- **Graphics**: Basic GPU support for hardware acceleration

### Recommended
- **Monitor**: 1920x1080 or higher for optimal text display
- **Multiple monitors**: For extended desktop teleprompter setup

## 🎯 Use Cases

### Content Creation
- **YouTube videos** - Professional script reading
- **Podcasts** - Show notes and talking points
- **Online courses** - Structured content delivery
- **Live streams** - Interactive script overlay

### Professional Speaking
- **Presentations** - Speaker notes and cues
- **Webinars** - Structured talking points
- **Video conferences** - Meeting agenda and notes
- **Training sessions** - Course material delivery

### Broadcasting
- **News reading** - Professional news delivery
- **Interviews** - Question prompts and notes
- **Live events** - Ceremony scripts and announcements
- **Educational content** - Lecture notes and materials

## 🔧 Troubleshooting

### Common Issues

**Text not scrolling?**
- Ensure you've clicked "Load Text" after entering your script
- Press Space to start scrolling
- Check that speed is set above 10 px/s

**Transparency not working?**
- Try pressing T key or clicking the transparency button
- Ensure window is not maximized (use fullscreen instead)
- Some systems may have compositor limitations

**Controls disappeared?**
- Press Tab to show/hide controls
- Click anywhere in the window first to ensure focus

### Performance Tips
- Use fullscreen mode for better performance
- Hide controls when not needed
- Close other applications for smooth scrolling

## 🤝 Contributing

We welcome contributions! Please feel free to submit issues and pull requests.

### Development Setup
1. Fork the repository
2. Create a feature branch
3. Make your changes
4. Test thoroughly
5. Submit a pull request

### Code Style
- Follow Rust conventions
- Use `cargo fmt` for formatting
- Run `cargo clippy` for linting

## 📄 License

This project is licensed under the MIT License - see the [LICENSE](LICENSE) file for details.

## 🙏 Acknowledgments

- Built with [egui](https://github.com/emilk/egui) - Amazing immediate mode GUI
- Inspired by professional broadcast teleprompters
- Thanks to the Rust community for excellent tooling

---

**Made with ❤️ and Rust**

For support or questions, please open an issue on GitHub.