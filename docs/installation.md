# Installation Guide 🛠️

This guide will help you install Auto Clipper on your system.

## 📋 Prerequisites

Before installing Auto Clipper, ensure you have the following dependencies installed:

### System Dependencies

#### Ubuntu/Debian
```bash
# Update package list
sudo apt update

# Install core dependencies
sudo apt install -y rustc cargo ffmpeg yt-dlp curl git

# Verify installations
rustc --version
cargo --version
ffmpeg -version
yt-dlp --version
curl --version
```

#### macOS
```bash
# Install Homebrew if not already installed
/bin/bash -c "$(curl -fsSL https://raw.githubusercontent.com/Homebrew/install/HEAD/install.sh)"

# Install dependencies
brew install rust ffmpeg yt-dlp curl git

# Verify installations
rustc --version
cargo --version
ffmpeg -version
yt-dlp --version
curl --version
```

#### Windows
```powershell
# Install Chocolatey if not already installed
Set-ExecutionPolicy Bypass -Scope Process -Force; [System.Net.ServicePointManager]::SecurityProtocol = [System.Net.ServicePointManager]::SecurityProtocol -bor 3072; iex ((New-Object System.Net.WebClient).DownloadString('https://community.chocolatey.org/install.ps1'))

# Install dependencies
choco install rust ffmpeg yt-dlp curl git

# Verify installations
rustc --version
cargo --version
ffmpeg -version
yt-dlp --version
curl --version
```

## 🚀 Installation Methods

### Method 1: From Source (Recommended)

1. **Clone the repository**
```bash
git clone https://github.com/Hans02-Neo/clipper-rust.git
cd clipper-rust
```

2. **Set up environment**
```bash
# Copy environment template
cp .env.example .env

# Edit .env file and add your Gemini API key
nano .env  # or use your preferred editor
```

3. **Build the project**
```bash
# Build in release mode for optimal performance
cargo build --release

# The binary will be available at ./target/release/auto-clipper
```

4. **Verify installation**
```bash
./target/release/auto-clipper --help
```

### Method 2: Using Cargo Install (Future)

```bash
# This will be available once published to crates.io
cargo install auto-clipper
```

## 🔑 API Key Setup

### Getting Gemini API Key

1. Visit [Google AI Studio](https://makersuite.google.com/app/apikey)
2. Sign in with your Google account
3. Click "Create API Key"
4. Copy the generated API key

### Configuring API Key

Edit the `.env` file in your project directory:

```bash
# .env file
GEMINI_API_KEY=your_actual_api_key_here
```

**Security Note**: Never commit your `.env` file to version control. The `.gitignore` file already excludes it.

## 🧪 Testing Installation

### Basic Test
```bash
# Test with help command
./target/release/auto-clipper --help
```

### Full Test with Sample Video
```bash
# Test AI analysis with a short YouTube video
./target/release/auto-clipper "https://www.youtube.com/watch?v=dQw4w9WgXcQ"
```

Expected output:
```
🔍 Analyzing YouTube video...
📥 Downloading video...
⏱️  Video duration: 213.0s
🤖 Getting AI analysis...
📝 AI suggested clips:
{...}
🎬 Processing 4 clips from video.mp4
✓ Created: viral_clip_1.mp4
✓ Created: viral_clip_2.mp4
✓ Created: viral_clip_3.mp4
✓ Created: viral_clip_4.mp4
🎉 Done!
```

## 🔧 Optional: System-wide Installation

To use `auto-clipper` from anywhere:

### Linux/macOS
```bash
# Copy binary to system path
sudo cp ./target/release/auto-clipper /usr/local/bin/

# Now you can use it from anywhere
auto-clipper "https://www.youtube.com/watch?v=VIDEO_ID"
```

### Windows
```powershell
# Copy to a directory in your PATH
copy .\target\release\auto-clipper.exe C:\Windows\System32\

# Or add the target\release directory to your PATH
```

## 🐛 Troubleshooting

### Common Issues

#### Rust Version Too Old
```bash
# Update Rust
rustup update stable
```

#### FFmpeg Not Found
```bash
# Ubuntu/Debian
sudo apt install ffmpeg

# macOS
brew install ffmpeg

# Windows
choco install ffmpeg
```

#### yt-dlp Not Found
```bash
# Ubuntu/Debian
sudo apt install yt-dlp

# macOS
brew install yt-dlp

# Windows
choco install yt-dlp
```

#### Permission Denied
```bash
# Make binary executable
chmod +x ./target/release/auto-clipper
```

#### API Key Issues
- Ensure your Gemini API key is valid
- Check that the `.env` file is in the same directory as the binary
- Verify the API key has proper permissions

### Getting Help

If you encounter issues:

1. Check the [Troubleshooting section](troubleshooting.md)
2. Search [existing issues](https://github.com/Hans02-Neo/clipper-rust/issues)
3. Create a [new issue](https://github.com/Hans02-Neo/clipper-rust/issues/new) with:
   - Your operating system
   - Rust version (`rustc --version`)
   - Error messages
   - Steps to reproduce

## ✅ Verification Checklist

- [ ] Rust and Cargo installed
- [ ] FFmpeg installed and working
- [ ] yt-dlp installed and working
- [ ] curl installed and working
- [ ] Repository cloned
- [ ] Project built successfully
- [ ] `.env` file configured with API key
- [ ] Test run completed successfully

## 🎯 Next Steps

Once installation is complete:

1. Read the [Usage Examples](usage.md) to learn how to use Auto Clipper
2. Check [Configuration](configuration.md) for advanced settings
3. Explore the [API Reference](api.md) for technical details

---

**Congratulations!** 🎉 Auto Clipper is now installed and ready to create viral clips!
