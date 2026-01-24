# Auto Clipper with AI Analysis 🎬✨

[![Rust](https://img.shields.io/badge/rust-%23000000.svg?style=for-the-badge&logo=rust&logoColor=white)](https://www.rust-lang.org/)
[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](https://opensource.org/licenses/MIT)
[![GitHub issues](https://img.shields.io/github/issues/Hans02-Neo/clipper-rust)](https://github.com/Hans02-Neo/clipper-rust/issues)
[![GitHub stars](https://img.shields.io/github/stars/Hans02-Neo/clipper-rust)](https://github.com/Hans02-Neo/clipper-rust/stargazers)

> 🚀 **Intelligent video clipper powered by Gemini AI** - Automatically analyze YouTube videos and create viral-worthy clips with AI-suggested timestamps.

## ✨ Features

- 🤖 **AI-Powered Analysis**: Gemini AI automatically identifies viral-worthy moments
- 📺 **YouTube Integration**: Direct download and processing from YouTube URLs
- ⚡ **High Performance**: Built with Rust for maximum speed and efficiency
- 🎯 **Smart Clipping**: Generates 3-5 optimized clips (10-30 seconds each)
- 📝 **Flexible Configuration**: Support both AI mode and manual JSON configuration
- 🔒 **Secure**: Environment-based API key management
- 🎨 **User-Friendly**: Beautiful progress indicators and emoji feedback

## 🚀 Quick Start

### Prerequisites

```bash
# Ubuntu/Debian
sudo apt install rustc cargo ffmpeg yt-dlp curl

# macOS
brew install rust ffmpeg yt-dlp curl

# Windows (using Chocolatey)
choco install rust ffmpeg yt-dlp curl
```

### Installation

1. **Clone the repository**
```bash
git clone https://github.com/Hans02-Neo/clipper-rust.git
cd clipper-rust
```

2. **Set up environment**
```bash
cp .env.example .env
# Edit .env and add your Gemini API key
```

3. **Build the project**
```bash
cargo build --release
```

### Usage

#### 🤖 AI Mode (Recommended)
```bash
./target/release/auto-clipper "https://www.youtube.com/watch?v=dQw4w9WgXcQ"
```

#### 📝 Manual Mode
```bash
./target/release/auto-clipper config.json
```

## 📖 Documentation

- [📚 **Full Documentation**](docs/README.md)
- [🛠️ **Installation Guide**](docs/installation.md)
- [🎯 **Usage Examples**](docs/usage.md)
- [🔧 **Configuration**](docs/configuration.md)
- [🤝 **Contributing**](CONTRIBUTING.md)
- [📋 **API Reference**](docs/api.md)

## 🎬 Demo

```bash
# Download and analyze a YouTube video
$ ./target/release/auto-clipper "https://www.youtube.com/watch?v=dQw4w9WgXcQ"

🔍 Analyzing YouTube video...
📥 Downloading video...
⏱️  Video duration: 213.0s
🤖 Getting AI analysis...
📝 AI suggested clips:
{
  "input_video": "video.mp4",
  "clips": [
    {
      "start": "00:00:07",
      "end": "00:00:22",
      "output": "viral_clip_1.mp4"
    },
    // ... more clips
  ]
}
🎬 Processing 4 clips from video.mp4
✓ Created: viral_clip_1.mp4
✓ Created: viral_clip_2.mp4
✓ Created: viral_clip_3.mp4
✓ Created: viral_clip_4.mp4
🎉 Done!
```

## 🏗️ Architecture

```
┌─────────────────┐    ┌─────────────────┐    ┌─────────────────┐
│   YouTube URL   │───▶│   yt-dlp        │───▶│   Video File    │
└─────────────────┘    └─────────────────┘    └─────────────────┘
                                                        │
┌─────────────────┐    ┌─────────────────┐             │
│   Gemini AI     │◀───│   AI Analysis   │◀────────────┘
└─────────────────┘    └─────────────────┘
         │                       │
         ▼                       ▼
┌─────────────────┐    ┌─────────────────┐    ┌─────────────────┐
│  JSON Config    │───▶│   FFmpeg        │───▶│   Viral Clips   │
└─────────────────┘    └─────────────────┘    └─────────────────┘
```

## 🤝 Contributing

We welcome contributions! Please see our [Contributing Guide](CONTRIBUTING.md) for details.

### Development Setup

```bash
# Clone and setup
git clone https://github.com/Hans02-Neo/clipper-rust.git
cd clipper-rust

# Install dependencies
cargo install --path .

# Run tests
cargo test

# Format code
cargo fmt

# Lint
cargo clippy
```

## 📄 License

This project is licensed under the MIT License - see the [LICENSE](LICENSE) file for details.

## 🙏 Acknowledgments

- [Gemini AI](https://ai.google.dev/) for intelligent video analysis
- [FFmpeg](https://ffmpeg.org/) for video processing
- [yt-dlp](https://github.com/yt-dlp/yt-dlp) for YouTube integration
- [Rust Community](https://www.rust-lang.org/community) for the amazing ecosystem

## 📊 Stats

![GitHub repo size](https://img.shields.io/github/repo-size/Hans02-Neo/clipper-rust)
![GitHub code size in bytes](https://img.shields.io/github/languages/code-size/Hans02-Neo/clipper-rust)
![Lines of code](https://img.shields.io/tokei/lines/github/Hans02-Neo/clipper-rust)

---

<div align="center">
  <strong>Made with ❤️ by the community</strong>
  <br>
  <a href="https://github.com/Hans02-Neo/clipper-rust/issues">Report Bug</a>
  ·
  <a href="https://github.com/Hans02-Neo/clipper-rust/issues">Request Feature</a>
  ·
  <a href="https://github.com/Hans02-Neo/clipper-rust/discussions">Discussions</a>
</div>
