//! Authoritative 64-bit WGS84 / ECEF geodesy, Local Tangent Frame (ENU) conversions,
//! selective location disclosure privacy filtering, and orthographic globe projection.
//!
//! Designed for cross-platform Pure-Rust execution across native desktops, ARM64 edge
//! nodes, Android, and WebAssembly (`wasm32-unknown-unknown`).

use serde::{Deserialize, Serialize};

/// WGS84 semi-major axis in meters.
pub const WGS84_A: f64 = 6_378_137.0;
/// WGS84 flattening factor.
pub const WGS84_F: f64 = 1.0 / 298.257_223_563;
/// Mean Earth radius in kilometers for Haversine great-circle approximations.
pub const EARTH_MEAN_RADIUS_KM: f64 = 6_371.0088;

/// Geodetic coordinate anchored on the WGS84 reference ellipsoid.
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq)]
pub struct Wgs84GeoCoord {
    pub latitude: f64,
    pub longitude: f64,
    pub altitude_meters: f64,
}

impl Wgs84GeoCoord {
    /// Constructs a new WGS84 geodetic coordinate.
    pub const fn new(latitude: f64, longitude: f64, altitude_meters: f64) -> Self {
        Self {
            latitude,
            longitude,
            altitude_meters,
        }
    }

    /// Validates that latitude, longitude, and altitude are finite and within bounds.
    pub fn is_valid(&self) -> bool {
        self.latitude.is_finite()
            && self.longitude.is_finite()
            && self.altitude_meters.is_finite()
            && (-90.0..=90.0).contains(&self.latitude)
            && (-180.0..=180.0).contains(&self.longitude)
            && (-500.0..=50_000.0).contains(&self.altitude_meters)
    }

    /// Converts WGS84 geodetic coordinates to 64-bit Earth-Centered, Earth-Fixed (ECEF) meters.
    pub fn to_ecef(&self) -> [f64; 3] {
        let e2 = WGS84_F * (2.0 - WGS84_F);
        let (lat, lon) = (self.latitude.to_radians(), self.longitude.to_radians());
        let sin_lat = lat.sin();
        let cos_lat = lat.cos();
        let n = WGS84_A / (1.0 - e2 * sin_lat * sin_lat).sqrt();
        let h = self.altitude_meters;
        [
            (n + h) * cos_lat * lon.cos(),
            (n + h) * cos_lat * lon.sin(),
            (n * (1.0 - e2) + h) * sin_lat,
        ]
    }

    /// Computes camera-relative 32-bit coordinates (`ecef - camera_ecef`) to eliminate vertex jitter.
    pub fn ecef_to_camera_relative_f32(&self, camera_ecef: [f64; 3]) -> [f32; 3] {
        let p = self.to_ecef();
        [
            (p[0] - camera_ecef[0]) as f32,
            (p[1] - camera_ecef[1]) as f32,
            (p[2] - camera_ecef[2]) as f32,
        ]
    }

    /// Converts local East/North/Up (ENU) meters anchored at `self` to global `f64` ECEF meters.
    pub fn enu_to_ecef(&self, enu_meters: [f64; 3]) -> [f64; 3] {
        let origin = self.to_ecef();
        let (sin_lat, cos_lat) = self.latitude.to_radians().sin_cos();
        let (sin_lon, cos_lon) = self.longitude.to_radians().sin_cos();
        let [e, n, u] = enu_meters;

        let dx = -sin_lon * e - sin_lat * cos_lon * n + cos_lat * cos_lon * u;
        let dy = cos_lon * e - sin_lat * sin_lon * n + cos_lat * sin_lon * u;
        let dz = cos_lat * n + sin_lat * u;

        [origin[0] + dx, origin[1] + dy, origin[2] + dz]
    }

    /// Converts global `f64` ECEF meters into local East/North/Up (ENU) meters relative to `self`.
    pub fn ecef_to_enu(&self, target_ecef: [f64; 3]) -> [f64; 3] {
        let origin = self.to_ecef();
        let dx = target_ecef[0] - origin[0];
        let dy = target_ecef[1] - origin[1];
        let dz = target_ecef[2] - origin[2];

        let (sin_lat, cos_lat) = self.latitude.to_radians().sin_cos();
        let (sin_lon, cos_lon) = self.longitude.to_radians().sin_cos();

        let east = -sin_lon * dx + cos_lon * dy;
        let north = -sin_lat * cos_lon * dx - sin_lat * sin_lon * dy + cos_lat * dz;
        let up = cos_lat * cos_lon * dx + cos_lat * sin_lon * dy + sin_lat * dz;
        [east, north, up]
    }

    /// Computes great-circle distance in kilometers using the Haversine formula.
    pub fn haversine_km(&self, other: &Self) -> f64 {
        let lat1 = self.latitude.to_radians();
        let lat2 = other.latitude.to_radians();
        let dlat = (other.latitude - self.latitude).to_radians();
        let dlon = (other.longitude - self.longitude).to_radians();

        let a = (dlat * 0.5).sin().powi(2) + lat1.cos() * lat2.cos() * (dlon * 0.5).sin().powi(2);
        let c = 2.0 * a.sqrt().clamp(-1.0, 1.0).asin();
        EARTH_MEAN_RADIUS_KM * c
    }
}

/// Network Fog location disclosure policy protecting raw private home-node anchors.
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "snake_case")]
pub enum LocationDisclosurePolicy {
    /// Only a ~11 km sector (one decimal degree) leaves the vault.
    #[default]
    Sector,
    /// Coarse ~5 km grid cell (0.05 degree quantization).
    CoarseGeohash,
    /// Location is entirely withheld from public views.
    Hidden,
}

impl LocationDisclosurePolicy {
    /// Quantizes or withholds an anchor according to the policy.
    pub fn filter(&self, anchor: &Wgs84GeoCoord) -> Option<[f64; 2]> {
        match self {
            Self::Sector => Some([
                (anchor.latitude * 10.0).floor() / 10.0,
                (anchor.longitude * 10.0).floor() / 10.0,
            ]),
            Self::CoarseGeohash => Some([
                (anchor.latitude * 20.0).floor() / 20.0,
                (anchor.longitude * 20.0).floor() / 20.0,
            ]),
            Self::Hidden => None,
        }
    }

    /// Human-readable sector summary safe for public broadcast.
    pub fn sector_label(&self, anchor: &Wgs84GeoCoord) -> String {
        match self.filter(anchor) {
            Some([lat, lon]) => {
                let ns = if lat >= 0.0 { 'N' } else { 'S' };
                let ew = if lon >= 0.0 { 'E' } else { 'W' };
                let step = match self {
                    Self::Sector => "Sector (~11 km)",
                    Self::CoarseGeohash => "Grid (~5.5 km)",
                    Self::Hidden => "Hidden",
                };
                format!("{:.2}°{}, {:.2}°{} · {}", lat.abs(), ns, lon.abs(), ew, step)
            }
            None => "Undisclosed (Vault Locked)".to_string(),
        }
    }
}

/// Result of projecting a spherical point onto an orthographic globe disk.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ProjectedGlobePoint {
    /// Normalized East coordinate in `[-1.0, 1.0]`.
    pub x: f64,
    /// Normalized North coordinate in `[-1.0, 1.0]`.
    pub y: f64,
    /// Cosine of central angular distance (`>= 0.0` means on the visible front hemisphere).
    pub cos_c: f64,
    /// True when the point is on the camera-facing hemisphere.
    pub visible: bool,
}

/// Spherical orthographic globe projector with front-hemisphere culling.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct OrthographicGlobeProjector {
    pub center_lat_deg: f64,
    pub center_lon_deg: f64,
}

impl OrthographicGlobeProjector {
    /// Creates a globe projector centered at `(center_lat_deg, center_lon_deg)`.
    pub fn new(center_lat_deg: f64, center_lon_deg: f64) -> Self {
        Self {
            center_lat_deg: center_lat_deg.clamp(-89.9, 89.9),
            center_lon_deg,
        }
    }

    /// Projects `(lat_deg, lon_deg)` to normalized 2D disk coordinates `(x, y, visible)`.
    pub fn project(&self, lat_deg: f64, lon_deg: f64) -> ProjectedGlobePoint {
        let phi = lat_deg.to_radians();
        let lam = lon_deg.to_radians();
        let phi0 = self.center_lat_deg.to_radians();
        let lam0 = self.center_lon_deg.to_radians();
        let dlam = lam - lam0;

        let (sin_phi, cos_phi) = phi.sin_cos();
        let (sin_phi0, cos_phi0) = phi0.sin_cos();
        let (sin_dlam, cos_dlam) = dlam.sin_cos();

        let cos_c = sin_phi0 * sin_phi + cos_phi0 * cos_phi * cos_dlam;
        let x = cos_phi * sin_dlam;
        let y = cos_phi0 * sin_phi - sin_phi0 * cos_phi * cos_dlam;

        ProjectedGlobePoint {
            x,
            y,
            cos_c,
            visible: cos_c >= 0.0,
        }
    }

    /// Convenience tuple returning `(x, y, visible)` in normalized `[-1.0, 1.0]` coordinates.
    pub fn project_xy(&self, lat_deg: f64, lon_deg: f64) -> (f64, f64, bool) {
        let p = self.project(lat_deg, lon_deg);
        (p.x, p.y, p.visible)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ecef_origin_equator_prime_meridian() {
        let origin = Wgs84GeoCoord::new(0.0, 0.0, 0.0);
        let ecef = origin.to_ecef();
        assert!((ecef[0] - WGS84_A).abs() < 1e-6);
        assert!(ecef[1].abs() < 1e-6);
        assert!(ecef[2].abs() < 1e-6);
    }

    #[test]
    fn enu_ecef_round_trip() {
        let anchor = Wgs84GeoCoord::new(29.6197, -95.2066, 10.0);
        let enu = [12.5, -34.25, 4.75];
        let world = anchor.enu_to_ecef(enu);
        let recovered = anchor.ecef_to_enu(world);
        for (a, b) in enu.iter().zip(recovered.iter()) {
            assert!((a - b).abs() < 1e-8, "expected {a}, got {b}");
        }
    }

    #[test]
    fn camera_relative_eliminates_large_magnitude() {
        let anchor = Wgs84GeoCoord::new(29.6197, -95.2066, 10.0);
        let camera = anchor.to_ecef();
        let rel = anchor.ecef_to_camera_relative_f32(camera);
        assert_eq!(rel, [0.0, 0.0, 0.0]);
    }

    #[test]
    fn disclosure_policies_hide_precision() {
        let anchor = Wgs84GeoCoord::new(29.6197, -95.2066, 10.0);
        let sector = LocationDisclosurePolicy::Sector.filter(&anchor).unwrap();
        assert!((sector[0] - 29.6).abs() < 1e-9);
        assert!((sector[1] - (-95.3)).abs() < 1e-9);
        assert!(LocationDisclosurePolicy::CoarseGeohash.filter(&anchor).is_some());
        assert_eq!(LocationDisclosurePolicy::Hidden.filter(&anchor), None);
        assert!(LocationDisclosurePolicy::Hidden
            .sector_label(&anchor)
            .contains("Vault Locked"));
    }

    #[test]
    fn orthographic_projector_culls_far_hemisphere() {
        let proj = OrthographicGlobeProjector::new(30.0, -95.0);
        let (x, y, visible) = proj.project_xy(30.0, -95.0);
        assert!(visible);
        assert!(x.abs() < 1e-12 && y.abs() < 1e-12);

        let (_, _, antipode_visible) = proj.project_xy(-30.0, 85.0);
        assert!(!antipode_visible);
    }

    #[test]
    fn haversine_reasonable() {
        let a = Wgs84GeoCoord::new(29.6197, -95.2066, 10.0);
        let b = Wgs84GeoCoord::new(35.6586, 139.7454, 42.0);
        let dist = a.haversine_km(&b);
        assert!(dist > 10_000.0 && dist < 11_500.0, "dist={dist}");
    }
}
