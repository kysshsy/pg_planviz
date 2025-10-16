# 🗺️ pg_planviz

**PostgreSQL Query Plan Visualizer** - Convert PostgreSQL `nodeToString` output to beautiful, interactive Graphviz diagrams in your browser.

![License](https://img.shields.io/badge/license-MIT-blue.svg)
![Rust](https://img.shields.io/badge/rust-1.70%2B-orange.svg)
![PostgreSQL](https://img.shields.io/badge/postgresql-any-336791.svg)

## ✨ Features

- 🎨 **Interactive Visualization** - Pan, zoom, and explore query plans with smooth interactions
- 🌐 **Client-Side Rendering** - No Graphviz installation required! Uses WebAssembly
- 📱 **Touch Support** - Works great on mobile devices
- ⚡ **Fast & Lightweight** - Built with Rust and Actix-web
- 🎯 **Easy to Use** - Simple web interface, just paste and visualize
- 🔍 **Fullscreen Mode** - Dedicated viewer for complex query plans
- ⌨️ **Keyboard Shortcuts** - Efficient navigation with hotkeys

## 🚀 Quick Start

### Prerequisites

- Rust 1.70 or higher
- A web browser with WebAssembly support (all modern browsers)

### Installation

```bash
# Clone the repository
git clone https://github.com/YOUR_USERNAME/pg_planviz.git
cd pg_planviz

# Build and run
cargo run --bin server
```

### Usage

1. **Start the server**:
   ```bash
   cargo run --bin server
   ```

2. **Open your browser**:
   - Navigate to `http://127.0.0.1:8080`

3. **Visualize**:
   - Paste your PostgreSQL `nodeToString` output into the left panel
   - Click "🎨 Visualize"
   - Explore your query plan interactively!

## 🎮 Interactive Controls

### Mouse
- **Drag** - Pan the visualization
- **Scroll** - Zoom in/out
- **Click SVG** - Open fullscreen mode

### Touch (Mobile)
- **One finger drag** - Pan
- **Pinch** - Zoom

### Keyboard Shortcuts
- `ESC` - Close fullscreen
- `+` / `=` - Zoom in
- `-` - Zoom out
- `R` / `0` - Reset view
- `F` - Fit to screen

## 📖 How It Works

1. **Input**: Paste PostgreSQL `nodeToString` output (from query plan dumps)
2. **Parse**: Rust backend parses the node tree structure
3. **Convert**: Generates DOT format (Graphviz)
4. **Render**: Client-side WebAssembly renders DOT to SVG
5. **Interact**: Pan, zoom, and explore the visualization

## 🛠️ Architecture

```
┌─────────────────┐
│  PostgreSQL     │
│  nodeToString   │
└────────┬────────┘
         │
         v
┌─────────────────┐
│  Rust Backend   │
│  - Parse Tree   │
│  - Generate DOT │
└────────┬────────┘
         │
         v
┌─────────────────┐
│  Web Frontend   │
│  - Graphviz WASM│
│  - DOT → SVG    │
│  - Interactive  │
└─────────────────┘
```

## 📦 Project Structure

```
pg_planviz/
├── src/
│   ├── lib.rs              # Core parsing logic
│   └── bin/
│       ├── dot.rs          # CLI DOT generator
│       └── server.rs       # Web server
├── Cargo.toml
└── README.md
```

## 🔧 Development

### Build

```bash
cargo build --release
```

### Run Tests

```bash
cargo test
```

### Generate DOT from CLI

```bash
cargo run --bin dot < plan.txt > output.dot
```

## 🌟 Example

Input (PostgreSQL nodeToString):
```
{PLANNEDSTMT :commandType 1 :queryId 0 ...}
```

Output: Interactive SVG diagram showing the complete query execution plan with nodes for:
- Seq Scan
- Hash Join
- Aggregate
- Sort
- And more...

## 🤝 Contributing

Contributions are welcome! Please feel free to submit a Pull Request.

1. Fork the repository
2. Create your feature branch (`git checkout -b feature/amazing-feature`)
3. Commit your changes (`git commit -m 'Add some amazing feature'`)
4. Push to the branch (`git push origin feature/amazing-feature`)
5. Open a Pull Request

## 📝 License

This project is licensed under the MIT License - see the [LICENSE](LICENSE) file for details.

## 🙏 Acknowledgments

- [Graphviz](https://graphviz.org/) - Graph visualization software
- [@hpcc-js/wasm](https://github.com/hpcc-systems/hpcc-js-wasm) - Graphviz WebAssembly port
- [Actix-web](https://actix.rs/) - Rust web framework
- PostgreSQL community for the amazing database

## 📧 Contact

Project Link: [https://github.com/YOUR_USERNAME/pg_planviz](https://github.com/YOUR_USERNAME/pg_planviz)

---

Made with ❤️ and Rust 🦀