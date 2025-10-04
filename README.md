# HF CLI Chatbot

A simple command-line chatbot built in Rust that connects to Hugging Face's inference API using the OpenAI-compatible endpoint.

## Features

- Interactive CLI conversation interface
- Maintains conversation history throughout the session
- Uses Qwen/Qwen3-235B-A22B-Instruct-2507:cerebras model via Hugging Face

## Prerequisites

- Rust (2024 edition)
- Hugging Face API token

## Setup

1. Set your Hugging Face token as an environment variable:
   ```bash
   export HF_TOKEN="your_token_here"
   ```

2. (Optional) Set a custom base URL:
   ```bash
   export HF_BASE_URL="https://router.huggingface.co/v1"
   ```

## Usage

Run the chatbot:
```bash
cargo run
```

Type your messages at the `>` prompt and press Enter to chat with the AI.

## Dependencies

- `openai-api-rs` - OpenAI API client library
- `tokio` - Async runtime
