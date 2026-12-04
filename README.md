# 🔬 Fluorescent V2 SDK — Pure-Rust Spatial Digital Twin & Mobile/Edge Command SDK

[![License: MIT OR Apache-2.0](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue.svg)](LICENSE-MIT)
[![Rust: 100% Pure Rust](https://img.shields.io/badge/rust-pure%20std%20%2B%20wasm32-orange.svg)](Cargo.toml)
[![Zero-JS / Zero-Flutter](https://img.shields.io/badge/runtime-zero--js%20%2F%20zero--flutter-emerald.svg)](Cargo.toml)

**Fluorescent V2** (`v0.2.0`) is an open-source, modular **Pure-Rust Spatial Application & Digital Twin SDK** designed for mission-critical edge hardware, mobile web applications (PWA / WebAssembly), Android, and Linux desktops — **with zero JavaScript, zero Python, and zero Flutter/Dart dependencies**.

It powers the **Kuroshio Office Command Center** (`carousel_rust_office` in `Kuroshio Gyre`, port `8899`; `herdr_rust_office` is the older alias) as a reference mobile-first Start Menu, Tactical WGS84 Globe, Top-Down / Isometric Campus Builder, Real-Time Astronomical Sky Simulator, and Sims-Style Agent Orchestrator.

> Fluorescent is a live SDK, not the game. The current game is `/home/zero/projects/reincarnated-in-a-different-world`; the engine is `/home/zero/projects/kuroshio-sdk`.

---

## 🧱 Architecture & Crate Matrix

```mermaid
flowchart TD
    SDK["fluorescent-sdk (cdylib / rlib + wasm32 C-ABI)"]
    SDK --> Geo["fluorescent-geodesy (64-bit WGS84 ECEF, ENU, LocationDisclosurePolicy, Globe)"]
    SDK --> Sky["fluorescent-sky (Real-time Sun, Moon, 5 Planets, 20 m/s Clouds, Lighting)"]
    SDK --> Sim["fluorescent-sim (JSONL WAL Campus Twin, Sims Agent Needs, 2-of-3 Quorum)"]
    SDK --> UI["fluorescent-ui (Responsive Zero-JS HTML5 + SVG Mobile/Desktop Command Center)"]
    Geo --> Sky
    Geo --> Sim
    Sky --> Sim
    Sim --> UI
```

| Crate | Purpose | Key Primitives | Targets |
|---|---|---|---|
| [`fluorescent-geodesy`](crates/fluorescent-geodesy) | Authoritative planetary geodesy & privacy fog | `Wgs84GeoCoord`, `to_ecef`, `enu_to_ecef`, `ecef_to_camera_relative_f32`, `LocationDisclosurePolicy`, `OrthographicGlobeProjector` | Native, ARM64, Android, `wasm32` |
| [`fluorescent-sky`](crates/fluorescent-sky) | Real-time celestial mechanics & atmosphere | `CampusSkySnapshot::compute`, Sun/Moon/Mercury/Venus/Mars/Jupiter/Saturn ephemeris, `LightingPreset`, `CLOUD_WIND_SPEED_MPS` | Native, ARM64, Android, `wasm32` |
| [`fluorescent-sim`](crates/fluorescent-sim) | Durable campus digital twin & agent life sim | `CampusSimRegistry` (JSONL WAL), `BuildableKind`, `AgentNeeds`, `AgentPlacement`, `QuorumProposal`, `GuildBounty` | Native, ARM64, Android, `wasm32` |
| [`fluorescent-ui`](crates/fluorescent-ui) | Mobile-first responsive zero-JS UI renderer | `render_command_center_html`, Orthographic Globe SVG, Top-Down/Iso 2.5D ENU Floor Plan SVG, Sky Radar | Native SSR, `wasm32`, Mobile PWA |
| [`fluorescent-sdk`](crates/fluorescent-sdk) | Unified umbrella & C-ABI / WASM binary exports | `fluorescent_sdk_version`, `fluorescent_compute_solar_altitude_mdeg`, `fluorescent_sim_step_needs` | `cdylib`, `rlib`, `wasm32-unknown-unknown` |

---

## ✨ What Changed in V2 (Retiring Legacy Flutter/tithX Debt)

Fluorescent V1 coupled `fluorite_core` and `fluoderpod_render` to Flutter/Dart (`flutter_rust_bridge`) and archived `tithX` monorepo paths. **Fluorescent V2** modernizes the repository around clean, standalone Rust crates:
1. **Zero JavaScript / Zero Flutter / Zero Python:** Renders interactive mobile & desktop interfaces using Pure Rust + SVG + HTTP HTML5 forms, plus a compact `wasm32-unknown-unknown` shared binary (`fluorescent_sdk.wasm`).
2. **64-Bit WGS84 ECEF Continuity:** Every campus and floor-plan structure is anchored in Earth-Centered, Earth-Fixed coordinates (`f64`) paired with local East/North/Up tangent meters (`±500 m LocalGameField`). No disconnected virtual silos.
3. **Privacy-by-Design (`LocationDisclosurePolicy`):** Public endpoints quantize anchors to coarse sectors (`~11 km` or `~5.5 km`) or withhold them completely (`Hidden`), preventing raw home-node telemetry leaks.
4. **Zero-Allocation Hot Paths & Pure Rust Dependencies:** Core crates rely exclusively on Rust `std` + `serde`, compiling cleanly for `x86_64`, `aarch64`, and `wasm32-unknown-unknown` without OpenSSL or C++ toolchains.

---

## 🚀 Quickstart

### Build & Run Unit Tests
```bash
cargo test
```

### Compile standalone WebAssembly Binary (`wasm32-unknown-unknown`)
```bash
rustup target add wasm32-unknown-unknown
cargo build --target wasm32-unknown-unknown --release -p fluorescent-sdk
# Artifact: target/wasm32-unknown-unknown/release/fluorescent_sdk.wasm
```

### Embed as a Rust Dependency
```toml
[dependencies]
fluorescent-sdk = { git = "https://github.com/Neptune537/Fluorescent.git", package = "fluorescent-sdk" }
```

### Flagship Consumer: Kuroshio Office Command Center (`herdr_rust_office`)
The `herdr_rust_office` daemon (`:8899`) embeds Fluorescent V2 directly to serve `/app` (Mobile PWA & Start Menu), `/app/fluorescent_sdk.wasm`, `/api/campus`, `/api/campus/public`, `/api/campus/sky`, `/api/campus/needs`, and `POST /app/action`.

---

## 🏆 Grants & Public Funding Kit

See [`docs/GRANTS_AND_FUNDING_PROPOSAL.md`](docs/GRANTS_AND_FUNDING_PROPOSAL.md) for the complete multi-track grant submission kit covering:
1. **Federal & Dual-Use R&D Grants** (AFWERX / NavalX SBIR Phase I/II, NSF Geoinformatics)
2. **Open-Source & Graphics Ecosystem Grants** (NLnet NGI Zero, Sovereign Tech Fund, Rust Foundation, Khronos)
3. **Web3 & Decentralized Infrastructure Grants** (Solana Foundation, DePIN / Coral Escrow Mesh)

---

## 📜 License

Dual-licensed under either of:
- [Apache License, Version 2.0](LICENSE-APACHE)
- [MIT License](LICENSE-MIT)

at your option.
