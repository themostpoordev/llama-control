//! Llama Control — Rust std-only control panel for the tuned llama.cpp engine.
//! Modules:
//! - `paths`   filesystem layout / constants
//! - `json`    minimal JSON parser + escaping
//! - `config`  config model, per-model profiles, sampling presets
//! - `models`  GGUF discovery, metadata, mmproj and draft candidates
//! - `engine`  llama-server lifecycle, command builder, hardware info
//! - `update`  update checker, GitHub changelog, update process
//! - `logs`    log tailing
//! - `web`     HTTP/SSE server and API routes

mod config;
mod engine;
mod json;
mod logs;
mod models;
mod paths;
mod update;
mod web;

fn main() {
    web::run();
}
