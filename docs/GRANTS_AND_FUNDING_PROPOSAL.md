# Fluorescent V2 Open-Source SDK — Multi-Track Grant & Funding Technical Kit

**Project:** Fluorescent V2 (`v0.2.0`) — Pure-Rust Geodetic Digital Twin, Astronomical Lighting & Autonomous Agent Simulation SDK  
**Repository:** `https://github.com/Neptune537/Fluorescent`  
**License:** Dual-licensed `MIT OR Apache-2.0` (OSI-approved permissive open source)  
**Target Ecosystems:** Federal/Dual-Use SBIR-STTR & NSF • Open-Source & Graphics (NLnet / Sovereign Tech Fund / Rust Foundation) • Decentralized Web3 / DePIN (Solana Foundation)

---

## 1. Executive Summary

Edge command centers, smart campuses, emergency response (ATAK-class) visualizations, and decentralized physical infrastructure networks (DePIN) face an architectural crisis: **fragile, cloud-dependent JavaScript/Electron/Flutter stacks** fail during WAN blackouts, leak precise operator GPS telemetry, introduce garbage-collection jitter, and demand heavy runtime toolchains across heterogeneous mobile and ARM64 devices.

**Fluorescent V2** replaces fragmented JS/Python/Flutter stacks with five composable, zero-JS, zero-OpenSSL **Pure-Rust crates** compiling to native ARM64/x86_64 binaries, Android NDK `.so`/AAB libraries, and compact WebAssembly (`wasm32-unknown-unknown`) modules:

1. **`fluorescent-geodesy`**: 64-bit WGS84 / ECEF coordinates, local tangent-frame (ENU) conversions, jitter-free `f32` camera-relative transforms, `LocationDisclosurePolicy` privacy fog (`Sector` / `CoarseGeohash` / `Hidden`), and orthographic globe projection.
2. **`fluorescent-sky`**: Deterministic J2000 astronomical ephemeris in pure Rust for the Sun, Moon, Mercury, Venus, Mars, Jupiter, and Saturn, generating solar terminator vectors, local azimuth/altitude radar plots, day/night/twilight presets, and `20 m/s` equatorial cloud advection phase.
3. **`fluorescent-sim`**: Crash-resilient JSONL write-ahead-logged digital twin registry (`CampusSimRegistry`), buildable structure catalog, Sims-style agent meters (`Energy`, `Focus`, `Social`, `Morale`), and 2-of-3 quorum governance.
4. **`fluorescent-ui`**: Responsive mobile-first PWA & desktop command UI rendered directly as zero-JS HTML5 + SVG + CSS, running cleanly on phones, rugged tablets, e-ink/low-power terminals, and locked-down browsers.
5. **`fluorescent-sdk`**: Unified C-ABI and WebAssembly umbrella crate exporting deterministic geodesy, celestial mechanics, and agent-simulation primitives for cross-language & sandboxed runtimes.

---

## 2. Track-by-Track Grant Narratives & Value Propositions

### Track A: Federal & Dual-Use R&D Grants (AFWERX / NavalX SBIR-STTR, NSF CISE / Geoinformatics)

- **Problem Addressed (DDIL & CMMC-Ready Edge C2):** Tactical and civic emergency teams operating in Denied, Degraded, Intermittent, and Limited (DDIL) communications environments cannot rely on cloud SaaS tile servers or heavy Chromium/Electron frameworks that consume gigabytes of RAM and leak precision GPS over unencrypted telemetry feeds.
- **Innovation & Technical Differentiators:**
  - **Air-Gapped Zero-Cloud Operation:** Runs offline from a single pure-Rust binary (`herdr_rust_office`) and a compact `fluorescent_sdk.wasm` payload over local subnet radios or Cloudflare/WireGuard tunnels.
  - **Geospatial Privacy Fog (`LocationDisclosurePolicy`):** Separates the operator's classified `f64` ECEF vault anchor from external broadcasts (`Sector` quantization to `~11 km` or complete `Hidden` lock), ensuring unit readiness and situational awareness without disclosing exact coordinates.
  - **Deterministic Ephemeris Without Internet:** Computes real solar lighting vectors, lunar phase illumination, twilight visibility windows, and sky-dome planetary bearings offline purely from Unix timestamps and WGS84 latitude/longitude.
- **Dual-Use Commercialization Path:** Already integrated into **Kuroshio Office (`:8899`)** managing Raspberry Pi edge nodes (Seed Pi / Screen Pi) and mobile campus command workflows, bridging defense emergency C2 with commercial robotics/campus management and digital twin gaming (**HeavenlyBound**).
- **Proposed 6-Month Phase I Milestones:**
  - *M1–M2:* Formal verification and property-based fuzzing of `fluorescent-geodesy` ENU/ECEF fixed-point determinism and privacy-leak tests.
  - *M3–M4:* Integration of hardware-backed Android StrongBox/Keystore signing and DDIL delay-tolerant JSONL WAL conflict resolution.
  - *M5–M6:* Multi-node Raspberry Pi ARM64 & Android field pilot evaluating battery thermal throttling and offline synchronization over 72-hour WAN partitions.

---

### Track B: Open-Source & Graphics Ecosystem Grants (NLnet NGI0, Sovereign Tech Fund, Rust Foundation, Khronos / WebGPU)

- **Problem Addressed (Web Bloat & Proprietary GIS Monopolies):** Open-source geospatial and 3D digital twin builders lack a lightweight, memory-safe, zero-JS-framework Rust UI/geodesy toolkit that works identically in native Linux, mobile PWAs, and Wasm sandboxes without Node.js, npm supply-chain risk, or proprietary mapping SDKs.
- **Public Goods Delivered (MIT / Apache-2.0):**
  - Clean elimination of JS/Node/Dart supply-chain attack surface: `Cargo.toml` requires only standard Rust crates (`serde`, `serde_json`) with zero C/OpenSSL dependencies (`deny.toml`-ready).
  - Open, reusable astronomical ephemeris (`fluorescent-sky`) providing sub-minute J2000 orbital mechanics for procedural atmospheric shaders (`wgpu` / WGSL / WebGL2) and outdoor simulation engines.
  - Progressive Zero-JS Web UI renderer (`fluorescent-ui`) proving rich, interactive SVG maps, orthographic globes, isometric floor plans, and radar charts can operate at sub-millisecond server latency without client JavaScript execution—ideal for accessibility, Tor/privacy-hardened browsers, and low-SWaP devices.
- **Proposed Ecosystem Milestones:**
  - *M1:* Publish `fluorescent-geodesy`, `fluorescent-sky`, `fluorescent-sim`, `fluorescent-ui`, and `fluorescent-sdk` to `crates.io` with `no_std`-compatible math cores.
  - *M2:* Optional `wgpu`/WGSL backend adapter feature-flag connecting `OrthographicGlobeProjector` and `CampusSkySnapshot` directly to Vulkan/Metal/WebGPU shader uniforms.
  - *M3:* End-to-end Android WebView + Native JNI wrapper template (`aarch64-linux-android`) with automated CI reproducible builds and accessibility (WCAG AAA contrast) audit.

---

### Track C: Web3 & Decentralized Infrastructure Grants (Solana Foundation, DePIN / State-Channel Mesh)

- **Problem Addressed (Verified Physical Space & Quorum Accountability):** DePIN hardware operators, spatial marketplaces, and community guilds struggle to coordinate physical devices (edge AI nodes, audio relays, sensors) and capital allocations without centralized SaaS dashboards or on-chain transaction spam for every status update.
- **Technical Fit with Solana & Coral State Channels:**
  - **2-of-3 Executive Quorum Governance (`QuorumProposal`):** Encodes off-chain JSONL-logged multi-agent proposals (`Triton`, `Ursula`, `Sebastian` — 2-of-3 approval thresholds in CYAN / USDC micro-units) designed to settle batched checkpoints onto Solana Token-2022 / Coral Escrow state channels.
  - **ECEF-Anchored Guild Bounties (`GuildBounty`):** Ties bounties and physical storefront/node health proofs directly to real WGS84 ECEF coordinates while filtering public discovery through coarse sector privacy policies.
  - **WASM-Sandboxed Portability:** `fluorescent_sdk.wasm` enforces deterministic calculations (`fluorescent_compute_solar_altitude_mdeg`, `fluorescent_sim_step_needs`) across heterogeneous validator/relayer architectures so state-channel participants compute identical outcomes.
- **Proposed DePIN / Solana Milestones:**
  - *M1:* Ed25519 signature envelope binding for `CampusEvent::QuorumVote` and `GuildBounty` settlement receipts compatible with Anchor / Token-2022 programs.
  - *M2:* Mobile-first PWA + Android wallet deep-link signing flow allowing field operators to approve 2-of-3 quorum disbursements directly from phones over Cloudflare tunnels or LAN mesh.
  - *M3:* Open-source reference blueprint and video walkthrough enabling external DePIN guilds to spin up multi-campus operations in under 5 minutes.

---

## 3. Budget Utilization & Reproducibility Commitments

All grant-funded deliverables under `Neptune537/Fluorescent` commit to:
1. **100% Open-Source Publication** under `MIT OR Apache-2.0` from Day 1.
2. **Reproducible Builds & Zero Proprietary Lock-in:** Standard `cargo test` and `cargo build --target wasm32-unknown-unknown --release` with zero paid build dependencies.
3. **Reference Deployment Verification:** Continuous public test telemetry demonstrated in the open-source Kuroshio Office Command Center (`herdr_rust_office`).
