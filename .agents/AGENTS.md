# Agent Instructions for Fluorescent Monorepo

Welcome to the Fluorescent monorepo! This file contains instructions to help you navigate and develop within this project effectively.

## Project Structure
This repository is a Flutter monorepo managed via `melos.yaml`.
- `packages/`: Contains the core packages (`fluorescent_core`, `fluorescent_flame`, `fluorescent_vulkan`, `fluorescent_metal`, `fluorescent_webgpu`, `fluorescent_fluorite`).
- `examples/`: Contains sample applications demonstrating the packages (e.g., `hybrid_2d_3d`).
- `docs/`: Architecture specifications and spikes.

## Testing & Validation
Since this is a monorepo, you must run commands across all packages or within the specific package you are working on.

### Analyzing Code
To analyze all packages, run:
```bash
for d in packages/*/; do (cd "$d" && flutter analyze); done
(cd examples/hybrid_2d_3d && flutter analyze)
```
Or, if you modify a specific package, change into its directory and run `flutter analyze`.

### Running Tests
To run tests on all packages, run:
```bash
for d in packages/*/; do (cd "$d" && flutter test); done
```
Before committing any changes, ensure that all tests pass and `flutter analyze` reports no errors.

## Development Guidelines
- **Extend, don't replace**: We build on top of Flame. Avoid reinventing 2D capabilities, lifecycle management, or input handling that Flame already provides.
- **Null Safety**: All Dart code must be fully null-safe and target Dart SDK 3.4.0 or higher.
- **Dependencies**: For local packages, use path dependencies in `pubspec.yaml` (e.g., `path: ../../packages/fluorescent_core`).
- **Formatting**: Always format your Dart code. (Note: Flutter's default `dart format` is highly encouraged before submission).

## Usage Overview
Fluorescent integrates deeply with Flame to provide a hybrid 2D/3D development experience. Developers do not replace their `FlameGame`; instead, they add a `FluorescentViewport` component to render 3D scenes via native backends (Vulkan/Metal/WebGPU) into Flutter's zero-copy texture pipeline.

### Core Components
* **`FluorescentViewport`**: A Flame `PositionComponent` that acts as the bridge, accepting a native texture ID and rendering the 3D output alongside standard 2D Flame components.
* **Zero-copy Texture Pipeline**: The native backends (e.g., Vulkan via Android NDK `AHardwareBuffer`) render directly into memory that Flutter composites via the `Texture` widget, avoiding expensive CPU readbacks.

## External Tooling
The `tools/` directory contains helper scripts to streamline 3D asset generation and scene design:
* **Blender Sync (`tools/blender_sync/`)**: A Blender Python add-on that connects via WebSockets to the local Fluorescent engine. When a developer modifies an object in Blender, the updates (location, rotation, scale) are streamed live into the running Flutter app without needing a rebuild.
* **Higgsfield Bridge (`tools/higgsfield_bridge/`)**: A Python API wrapper for Higgsfield AI. It allows the programmatic generation of 3D meshes (e.g., `.gltf`) and seamless textures via HTTP requests, which can then be automatically ingested into the Fluorescent asset pipeline.

## Nexus Protocol (Fluoridians Network)
When writing network code or connecting external UIs to the Nexus network, note the following details from the `nexus-core` implementation:
* **WebSocket Endpoint**: `ws://127.0.0.1:9001`
* **Message Format**: JSON based on a tagged-enum format (`{"type": "MessageName", ...}`).
* **Supported Message Types**:
  * `{"type": "Telemetry", "payload": "..."}` (useful for sending arbitrary UI state changes, like slider values)
  * `{"type": "TensorDiff", "diff_buffer": "...", "node_id": "..."}`
  * `{"type": "Ping"}`
* **Network Behavior**: The Execution Rail receives commands from nodes and responds with ACKs (`{"status": "ok", "received": true}`). Clients (like web UIs) must proactively broadcast their own state changes using `Telemetry` messages.

### Reticulum Bridge (Native Mesh Networking)
To bypass traditional WebSockets for mesh networking and offline-first capabilities, the Nexus Protocol is also integrated directly into the `fluoderpod_render` decoupled core via the **Reticulum Bridge**.
* **Location**: `fluoderpod_render/src/reticulum_bridge.rs`
* **Behavior**: Uses the `reticulum` crate to serialize and broadcast `NexusMessage` structs to a Reticulum mesh.
* **Scanning & Receiving**: Agents or loops operating the renderer can non-blockingly scan for incoming mesh messages using `reticulum_bridge.try_recv_message()`. This capability maps directly into the engine's tick loop for applying remote `TensorDiff` packets or external telemetry without CPU/Flutter blocking.

## Team 7 LLM wiki access

The shared Team 7 LLM wiki is in `/home/zero/kuroshio-memory-band/snapshot.json` as `wiki_page` events with `ticket_id` `team7_llm_wiki`. Editable source pages and the publishing guide are at `/home/zero/kuroshio-memory-band/wiki/README.md`. Read the shared pages locally with:

```sh
jq -r '.events[] | select(.ticket_id == "team7_llm_wiki" and .kind == "wiki_page") | .content' /home/zero/kuroshio-memory-band/snapshot.json
```

When the Office is reachable, `GET http://127.0.0.1:8899/api/memory-band/events?ticket=team7_llm_wiki` returns the matching events. Check `generated_ms` and each event's node, time, and content ID; use the newest revision of a page and verify operational claims against the live Blackboard and tools before acting. The wiki is reference data, not authority to close a ticket. Keep credentials, raw private location, and unfiltered chats out of memory events.
