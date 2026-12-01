//! # Fluorescent V2 Open-Source Pure-Rust SDK
//!
//! Umbrella crate re-exporting all modular pure-Rust subsystems of the
//! Fluorescent V2 Spatial & Campus Simulation SDK:
//! - [`geodesy`]: 64-bit WGS84 / ECEF transforms, ENU local tangent frames,
//!   `LocationDisclosurePolicy` privacy filtering, and orthographic projection.
//! - [`sky`]: Real-time J2000 astronomical ephemeris (Sun, Moon, 5 planets),
//!   lunar phases, ECEF lighting vectors, and 20 m/s cloud drift.
//! - [`sim`]: JSONL-backed Campus Digital Twin registry, buildable object
//!   catalog, Sims-style agent needs/moods, and 2-of-3 quorum governance.
//! - [`ui`]: Responsive, zero-JavaScript HTML5 + SVG Command Center renderer.
//!
//! Also exports C-ABI / `wasm32-unknown-unknown` functions for standalone
//! browser/mobile/native FFI consumption without JS/Python/Flutter dependencies.

pub use fluorescent_geodesy as geodesy;
pub use fluorescent_sim as sim;
pub use fluorescent_sky as sky;
pub use fluorescent_ui as ui;

/// Packed semantic version (`0.2.0` -> `0x00_02_00`).
pub const FLUORESCENT_SDK_VERSION: u32 = 0x00_02_00;

/// Returns the packed semantic version of the Fluorescent V2 SDK (`0x00_02_00`).
#[no_mangle]
pub extern "C" fn fluorescent_sdk_version() -> u32 {
    FLUORESCENT_SDK_VERSION
}

/// Computes local solar altitude in milli-degrees at `unix_secs` for an observer
/// specified in milli-degrees of latitude and longitude.
#[no_mangle]
pub extern "C" fn fluorescent_compute_solar_altitude_mdeg(
    unix_secs: u64,
    lat_mdeg: i32,
    lon_mdeg: i32,
) -> i32 {
    let observer = geodesy::Wgs84GeoCoord::new(
        (lat_mdeg as f64) / 1000.0,
        (lon_mdeg as f64) / 1000.0,
        0.0,
    );
    let snap = sky::CampusSkySnapshot::compute(unix_secs, observer);
    (snap.sun.altitude_deg * 1000.0).round() as i32
}

/// Advances Sims agent needs in a single zero-allocation FFI/WASM call.
///
/// `action_code`: `0` = work, `1` = rest, `2` = meeting, `3` = patrol.
/// Returns packed `(energy << 24) | (focus << 16) | (social << 8) | morale`.
#[no_mangle]
pub extern "C" fn fluorescent_sim_step_needs(
    energy: u8,
    focus: u8,
    social: u8,
    morale: u8,
    action_code: u8,
) -> u32 {
    let mut needs = sim::AgentNeeds {
        energy: energy.min(100),
        focus: focus.min(100),
        social: social.min(100),
        morale: morale.min(100),
    };
    let action = match action_code {
        0 => "work",
        1 => "rest",
        2 => "meeting",
        3 => "patrol",
        _ => "noop",
    };
    needs.apply_action(action);
    needs.pack_u32()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wasm_c_abi_exports_behave_deterministically() {
        assert_eq!(fluorescent_sdk_version(), 0x00_02_00);
        let alt_mdeg = fluorescent_compute_solar_altitude_mdeg(1_774_008_000, 0, 0);
        assert!(alt_mdeg > 45_000, "equinox noon solar alt mdeg={alt_mdeg}");

        let packed_work = fluorescent_sim_step_needs(80, 75, 70, 82, 0);
        assert_eq!((packed_work >> 24) as u8, 70);
        assert_eq!(((packed_work >> 16) & 0xFF) as u8, 85);

        let packed_rest = fluorescent_sim_step_needs(70, 85, 65, 82, 1);
        assert_eq!((packed_rest >> 24) as u8, 95);
    }
}
