<picture>
    <source srcset="https://raw.githubusercontent.com/leptos-rs/leptos/main/docs/logos/Leptos_logo_Solid_White.svg" media="(prefers-color-scheme: dark)">
    <img src="https://raw.githubusercontent.com/leptos-rs/leptos/main/docs/logos/Leptos_logo_RGB.svg" alt="Leptos Logo">
</picture>

# POC Chat Web

A proof-of-concept chat web application built with [Leptos](https://github.com/leptos-rs/leptos) and [Actix Web](https://actix.rs/), featuring real-time communication via WebSockets and AI-powered responses using OpenAI's API.

## Features

- 🚀 Built with Leptos (Rust full-stack framework)
- 🔌 WebSocket-based real-time chat
- 🤖 OpenAI GPT-3.5-turbo integration
- 🎨 Tailwind CSS for styling
- ⚡ Server-side rendering (SSR) with hydration

## Prerequisites

Before you begin, ensure you have the following installed:

- Rust (nightly toolchain)
- Node.js and npm
- `cargo-leptos` tool

## Setup

### 1. Install cargo-leptos

If you don't have `cargo-leptos` installed:

```bash
cargo install cargo-leptos --locked
```

### 2. Install Additional Tools

```bash
# Install Rust nightly
rustup toolchain install nightly --allow-downgrade

# Add WebAssembly target
rustup target add wasm32-unknown-unknown

# Install Node dependencies (Tailwind CSS)
npm install
```

### 3. Configure OpenAI API

Create a `.env` file in the root directory (copy from `.env.example`):

```bash
cp .env.example .env
```

Edit `.env` and add your OpenAI API key:

```env
OPENAI_API_KEY=your_openai_api_key_here
```

## Running the Project

Start the development server:

```bash
cargo leptos watch
```

By default, you can access your local project at `http://localhost:3000`

## WebSocket API

The application provides a WebSocket endpoint for real-time chat:

- **Endpoint**: `ws://localhost:3000/api/ws`
- **Protocol**: Send text messages, receive AI responses
- **Model**: OpenAI GPT-3.5-turbo

## Project Structure

```
src/
├── api.rs           # WebSocket handler and OpenAI integration
├── app.rs           # Main application component
├── components/      # Reusable UI components
├── pages/           # Page components (Home, NotFound)
├── model/           # Data models
└── main.rs          # Server entry point
```

## Building for Production

Build the optimized release version:

```bash
cargo leptos build --release
```

The compiled files will be in:
- Server binary: `target/server/release/poc-chat-web`
- Static assets: `target/site/`

## Technology Stack

- **Frontend**: Leptos (Rust → WebAssembly)
- **Backend**: Actix Web
- **WebSocket**: actix-ws
- **AI**: OpenAI API (GPT-3.5-turbo)
- **Styling**: Tailwind CSS
- **Build Tool**: cargo-leptos

## Environment Variables

- `OPENAI_API_KEY`: Your OpenAI API key (required)

## Environment Variables

- `OPENAI_API_KEY`: Your OpenAI API key (required)

## Deployment

### Server Deployment

After running `cargo leptos build --release`, deploy these files:

1. Server binary: `target/server/release/poc-chat-web`
2. Site directory: `target/site/`

Directory structure on server:
```
poc-chat-web         # Server binary
site/                # Static assets
  pkg/               # WASM and JS files
  favicon.ico
```

Set environment variables:
```sh
export LEPTOS_OUTPUT_NAME="poc-chat-web"
export LEPTOS_SITE_ROOT="site"
export LEPTOS_SITE_PKG_DIR="pkg"
export LEPTOS_SITE_ADDR="0.0.0.0:3000"
export OPENAI_API_KEY="your_key_here"
```

Run the server:
```bash
./poc-chat-web
```

## Development Notes

### Client-Side Rendering (CSR)

For development with CSR only (not recommended for production):

```bash
trunk serve --open --features csr
```

This is useful for integrating with tools that require a static site.

## License

This project is released under the MIT License. See LICENSE file for details.
