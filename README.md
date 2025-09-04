# Notes App

A Notion-like note-taking application built with extracted GPUI framework and custom markdown rendering.

## Features

- **Live Markdown Preview**: Split-pane editor with real-time rendering
- **GPU-Accelerated UI**: Built on GPUI framework for smooth performance  
- **Block-based Editing**: Notion-style document structure
- **File Management**: Simple folder-based organization
- **Themes**: Light and dark mode support
- **Cross-platform**: Linux, macOS, and Windows support

## Architecture

### Extracted Components
- **GPUI Framework**: Core UI framework (Apache-2.0)
- **Custom Markdown Renderer**: Built with pulldown-cmark
- **Text Buffer**: Using ropey for efficient text handling
- **Theme System**: Simple color and typography management

### License-Safe Dependencies
All dependencies use Apache-2.0 or MIT licenses, avoiding GPL contamination from Zed's codebase.

## Building

```bash
# Clone the Zed repository first
git clone https://github.com/zed-industries/zed.git
cd zed

# Copy the notes_app directory to the Zed root
# Then build the notes app
cd notes_app
cargo build --release
```

## Running

```bash
cargo run
```

## Development Status

This is a proof-of-concept implementation showing how to extract GPUI and markdown rendering from Zed to create a standalone note-taking application.

### Implemented
- ✅ Basic project structure
- ✅ GPUI integration
- ✅ Markdown rendering foundation
- ✅ Theme system
- ✅ Settings management
- ✅ Document management structure

### TODO
- ⏳ Text editor implementation
- ⏳ Live preview synchronization  
- ⏳ File tree sidebar
- ⏳ Keyboard shortcuts
- ⏳ Search functionality
- ⏳ Export features

## License

Apache-2.0 - This project uses only permissively licensed dependencies to avoid GPL contamination.