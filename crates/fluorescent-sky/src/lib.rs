//! Pure-Rust real-time astronomical ephemeris and campus atmospheric lighting.
//!
//! Computes J2000.0 Keplerian/Brown orbital positions for the Sun, Moon, Mercury,
//! Venus, Mars, Jupiter, and Saturn, projecting sub-stellar geographic points,
//! ECEF lighting vectors, lunar phase, local azimuth/altitude above any WGS84
//! campus horizon, and real-time equatorial cloud drift phase.

use fluorescent_geodesy::Wgs84GeoCoord;
use serde::{Deserialize, Serialize};
use std::f64::consts::PI;

/// Physical cloud wind speed reflected in atmospheric drift calculations (m/s).
pub const CLOUD_WIND_SPEED_MPS: f64 = 20.0;
/// Cloud texture wrap turns per second corresponding to ~20 m/s planetary advection.
pub const CLOUD_DRIFT_TURNS_PER_SEC: f64 = 1.8e-6;

/// Celestial body identifiers tracked by `fluorescent-sky`.
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq, PartialOrd, Ord)]
#[serde(rename_all = "snake_case")]
pub enum CelestialBody {
    Sun,
    Moon,
    Mercury,
    Venus,
    Mars,
    Jupiter,
    Saturn,
}

/// Alias matching `BodyId` API terminology.
pub type BodyId = CelestialBody;

impl CelestialBody {
    pub const fn name(&self) -> &'static str {
        match self {
            Self::Sun => "Sun",
            Self::Moon => "Moon",
            Self::Mercury => "Mercury",
            Self::Venus => "Venus",
            Self::Mars => "Mars",
            Self::Jupiter => "Jupiter",
            Self::Saturn => "Saturn",
        }
    }

    pub const fn symbol(&self) -> &'static str {
        match self {
            Self::Sun => "☀",
            Self::Moon => "☾",
            Self::Mercury => "☿",
            Self::Venus => "♀",
            Self::Mars => "♂",
            Self::Jupiter => "♃",
            Self::Saturn => "♄",
        }
    }

    pub const fn color_hex(&self) -> &'static str {
        match self {
            Self::Sun => "#fde047",
            Self::Moon => "#e2e8f0",
            Self::Mercury => "#94a3b8",
            Self::Venus => "#fef08a",
            Self::Mars => "#f97316",
            Self::Jupiter => "#fdba74",
            Self::Saturn => "#eab308",
        }
    }
}

/// Lighting preset derived from local solar elevation at the campus observer.
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum LightingPreset {
    Daylight,
    GoldenHour,
    Twilight,
    Night,
}

impl LightingPreset {
    pub const fn label(&self) -> &'static str {
        match self {
            Self::Daylight => "Daylight (Clear Sky)",
            Self::GoldenHour => "Golden Hour (Low Sun)",
            Self::Twilight => "Civil/Nautical Twilight",
            Self::Night => "Nocturnal (City Lights + Stars)",
        }
    }

    pub const fn accent_hex(&self) -> &'static str {
        match self {
            Self::Daylight => "#38bdf8",
            Self::GoldenHour => "#f59e0b",
            Self::Twilight => "#818cf8",
            Self::Night => "#a855f7",
        }
    }
}

/// Instantaneous celestial ephemeris and local horizon coordinates for a celestial body.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct BodyEphemeris {
    pub id: CelestialBody,
    pub name: String,
    pub symbol: String,
    pub color_hex: String,
    pub ra_deg: f64,
    pub dec_deg: f64,
    pub subpoint_lat_deg: f64,
    pub subpoint_lon_deg: f64,
    pub azimuth_deg: f64,
    pub altitude_deg: f64,
    pub above_horizon: bool,
    pub elongation_deg: f64,
    pub phase_fraction: f64,
}

/// Full sky, celestial, and cloud advection snapshot for a given campus at `unix_secs`.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct CampusSkySnapshot {
    pub unix_secs: u64,
    pub gmst_deg: f64,
    /// Unit vector pointing toward the Sun in standard WGS84 ECEF axes.
    pub sun_ecef_dir: [f64; 3],
    pub sun: BodyEphemeris,
    pub moon: BodyEphemeris,
    pub lunar_phase_name: String,
    /// All 7 tracked celestial bodies: Sun, Moon, Mercury, Venus, Mars, Jupiter, Saturn.
    pub bodies: Vec<BodyEphemeris>,
    pub cloud_wind_speed_mps: f64,
    pub cloud_drift_phase: f64,
    pub lighting_preset: LightingPreset,
}

fn wrap_360(deg: f64) -> f64 {
    deg.rem_euclid(360.0)
}

fn wrap_signed_180(deg: f64) -> f64 {
    (deg + 180.0).rem_euclid(360.0) - 180.0
}

fn horizon_coords(
    ra_deg: f64,
    dec_deg: f64,
    gmst_deg: f64,
    observer: Wgs84GeoCoord,
) -> (f64, f64, bool) {
    let lst_rad = (gmst_deg + observer.longitude).to_radians();
    let ha = lst_rad - ra_deg.to_radians();
    let dec = dec_deg.to_radians();
    let lat = observer.latitude.to_radians();

    let (sin_dec, cos_dec) = dec.sin_cos();
    let (sin_lat, cos_lat) = lat.sin_cos();
    let (sin_ha, cos_ha) = ha.sin_cos();

    let sin_alt = (sin_dec * sin_lat + cos_dec * cos_lat * cos_ha).clamp(-1.0, 1.0);
    let alt_deg = sin_alt.asin().to_degrees();

    let y_az = -sin_ha * cos_dec;
    let x_az = sin_dec * cos_lat - cos_dec * sin_lat * cos_ha;
    let az_deg = wrap_360(y_az.atan2(x_az).to_degrees());

    (az_deg, alt_deg, alt_deg > 0.0)
}

fn angular_separation_deg(ra1_deg: f64, dec1_deg: f64, ra2_deg: f64, dec2_deg: f64) -> (f64, f64) {
    let d1 = dec1_deg.to_radians();
    let d2 = dec2_deg.to_radians();
    let dra = (ra2_deg - ra1_deg).to_radians();
    let cos_e = (d1.sin() * d2.sin() + d1.cos() * d2.cos() * dra.cos()).clamp(-1.0, 1.0);
    (cos_e.acos().to_degrees(), cos_e)
}

struct PlanetElements {
    id: CelestialBody,
    node_n_deg: f64,
    incl_deg: f64,
    peri_w_deg: f64,
    a_au: f64,
    ecc: f64,
    m0_deg: f64,
    dm_deg_per_day: f64,
}

const PLANETS: [PlanetElements; 5] = [
    PlanetElements {
        id: CelestialBody::Mercury,
        node_n_deg: 48.3313,
        incl_deg: 7.0047,
        peri_w_deg: 29.1241,
        a_au: 0.387098,
        ecc: 0.205635,
        m0_deg: 168.6562,
        dm_deg_per_day: 4.0923344368,
    },
    PlanetElements {
        id: CelestialBody::Venus,
        node_n_deg: 76.6799,
        incl_deg: 3.3946,
        peri_w_deg: 54.8910,
        a_au: 0.723330,
        ecc: 0.006773,
        m0_deg: 48.0052,
        dm_deg_per_day: 1.6021302244,
    },
    PlanetElements {
        id: CelestialBody::Mars,
        node_n_deg: 49.5574,
        incl_deg: 1.8497,
        peri_w_deg: 286.5016,
        a_au: 1.523688,
        ecc: 0.093405,
        m0_deg: 18.6021,
        dm_deg_per_day: 0.5240207766,
    },
    PlanetElements {
        id: CelestialBody::Jupiter,
        node_n_deg: 100.4542,
        incl_deg: 1.3030,
        peri_w_deg: 273.8777,
        a_au: 5.20256,
        ecc: 0.048498,
        m0_deg: 19.8950,
        dm_deg_per_day: 0.0830853001,
    },
    PlanetElements {
        id: CelestialBody::Saturn,
        node_n_deg: 113.6634,
        incl_deg: 2.4886,
        peri_w_deg: 339.3939,
        a_au: 9.55475,
        ecc: 0.055546,
        m0_deg: 316.9670,
        dm_deg_per_day: 0.0334442282,
    },
];

impl CampusSkySnapshot {
    /// Computes real-time sky ephemeris, ECEF solar vector, and cloud advection for `observer`.
    pub fn compute(unix_secs: u64, observer: Wgs84GeoCoord) -> Self {
        let jd = (unix_secs as f64) / 86_400.0 + 2_440_587.5;
        let d = jd - 2_451_545.0; // Days since J2000.0
        let _t = d / 36_525.0;

        let gmst_deg = wrap_360(280.46061837 + 360.98564736629 * d);
        let eps_rad = (23.4393 - 0.0000003563 * d).to_radians();
        let (sin_eps, cos_eps) = eps_rad.sin_cos();

        // 1. Sun
        let m_sun = wrap_360(357.5291 + 0.98560028 * d).to_radians();
        let c_sun_deg = 1.9148 * m_sun.sin()
            + 0.0200 * (2.0 * m_sun).sin()
            + 0.0003 * (3.0 * m_sun).sin();
        let l_sun_deg = wrap_360(280.4665 + 0.98560028 * d + c_sun_deg);
        let l_sun = l_sun_deg.to_radians();
        let r_earth_au = 1.00014 - 0.01671 * m_sun.cos() - 0.00014 * (2.0 * m_sun).cos();

        let dec_sun_rad = (sin_eps * l_sun.sin()).clamp(-1.0, 1.0).asin();
        let ra_sun_rad = (cos_eps * l_sun.sin()).atan2(l_sun.cos());
        let ra_sun_deg = wrap_360(ra_sun_rad.to_degrees());
        let dec_sun_deg = dec_sun_rad.to_degrees();

        let sub_lat_sun_deg = dec_sun_deg;
        let sub_lon_sun_deg = wrap_signed_180(ra_sun_deg - gmst_deg);
        let (sun_az, sun_alt, sun_up) = horizon_coords(ra_sun_deg, dec_sun_deg, gmst_deg, observer);

        let (sin_slat, cos_slat) = sub_lat_sun_deg.to_radians().sin_cos();
        let (sin_slon, cos_slon) = sub_lon_sun_deg.to_radians().sin_cos();
        let sun_ecef_dir = [cos_slat * cos_slon, cos_slat * sin_slon, sin_slat];

        let sun = BodyEphemeris {
            id: CelestialBody::Sun,
            name: CelestialBody::Sun.name().to_string(),
            symbol: CelestialBody::Sun.symbol().to_string(),
            color_hex: CelestialBody::Sun.color_hex().to_string(),
            ra_deg: ra_sun_deg,
            dec_deg: dec_sun_deg,
            subpoint_lat_deg: sub_lat_sun_deg,
            subpoint_lon_deg: sub_lon_sun_deg,
            azimuth_deg: sun_az,
            altitude_deg: sun_alt,
            above_horizon: sun_up,
            elongation_deg: 0.0,
            phase_fraction: 1.0,
        };

        // 2. Moon (Brown / Schlyter fundamental arguments)
        let l_moon = wrap_360(218.316 + 13.176396 * d).to_radians();
        let m_moon = wrap_360(134.963 + 13.064993 * d).to_radians();
        let f_moon = wrap_360(93.272 + 13.229350 * d).to_radians();
        let d_moon = wrap_360(297.850 + 12.190749 * d).to_radians();

        let lon_moon_deg = l_moon.to_degrees()
            + 6.289 * m_moon.sin()
            - 1.274 * (m_moon - 2.0 * d_moon).sin()
            + 0.658 * (2.0 * d_moon).sin()
            - 0.186 * m_sun.sin();
        let lat_moon_deg = 5.128 * f_moon.sin()
            + 0.280 * (m_moon + f_moon).sin()
            + 0.277 * (m_moon - f_moon).sin();

        let lon_moon = lon_moon_deg.to_radians();
        let lat_moon = lat_moon_deg.to_radians();

        let sin_dec_m =
            (lat_moon.sin() * cos_eps + lat_moon.cos() * sin_eps * lon_moon.sin()).clamp(-1.0, 1.0);
        let dec_m_deg = sin_dec_m.asin().to_degrees();
        let y_ra_m = lat_moon.cos() * lon_moon.sin() * cos_eps - lat_moon.sin() * sin_eps;
        let x_ra_m = lat_moon.cos() * lon_moon.cos();
        let ra_m_deg = wrap_360(y_ra_m.atan2(x_ra_m).to_degrees());

        let sub_lat_m_deg = dec_m_deg;
        let sub_lon_m_deg = wrap_signed_180(ra_m_deg - gmst_deg);
        let (m_az, m_alt, m_up) = horizon_coords(ra_m_deg, dec_m_deg, gmst_deg, observer);
        let (m_elong, cos_m_elong) =
            angular_separation_deg(ra_sun_deg, dec_sun_deg, ra_m_deg, dec_m_deg);
        let moon_phase_fraction = (0.5 * (1.0 - cos_m_elong)).clamp(0.0, 1.0);

        let age_deg = wrap_360(lon_moon_deg - l_sun_deg);
        let lunar_phase_name = match age_deg {
            x if !(22.5..337.5).contains(&x) => "New Moon",
            x if x < 67.5 => "Waxing Crescent",
            x if x < 112.5 => "First Quarter",
            x if x < 157.5 => "Waxing Gibbous",
            x if x < 202.5 => "Full Moon",
            x if x < 247.5 => "Waning Gibbous",
            x if x < 292.5 => "Last Quarter",
            _ => "Waning Crescent",
        }
        .to_string();

        let moon = BodyEphemeris {
            id: CelestialBody::Moon,
            name: CelestialBody::Moon.name().to_string(),
            symbol: CelestialBody::Moon.symbol().to_string(),
            color_hex: CelestialBody::Moon.color_hex().to_string(),
            ra_deg: ra_m_deg,
            dec_deg: dec_m_deg,
            subpoint_lat_deg: sub_lat_m_deg,
            subpoint_lon_deg: sub_lon_m_deg,
            azimuth_deg: m_az,
            altitude_deg: m_alt,
            above_horizon: m_up,
            elongation_deg: m_elong,
            phase_fraction: moon_phase_fraction,
        };

        // 3. Planets (Mercury, Venus, Mars, Jupiter, Saturn)
        let x_earth = -r_earth_au * l_sun.cos();
        let y_earth = -r_earth_au * l_sun.sin();
        let z_earth = 0.0;

        let mut bodies = Vec::with_capacity(7);
        bodies.push(sun.clone());
        bodies.push(moon.clone());

        for p in &PLANETS {
            let mp = wrap_360(p.m0_deg + p.dm_deg_per_day * d).to_radians();
            let mut ep = mp + p.ecc * mp.sin() * (1.0 + p.ecc * mp.cos());
            for _ in 0..3 {
                let f_val = ep - p.ecc * ep.sin() - mp;
                let fp_val = 1.0 - p.ecc * ep.cos();
                if fp_val.abs() > 1e-12 {
                    ep -= f_val / fp_val;
                }
            }

            let xv = p.a_au * (ep.cos() - p.ecc);
            let yv = p.a_au * (1.0 - p.ecc * p.ecc).sqrt() * ep.sin();
            let v = yv.atan2(xv);
            let r_helio = xv.hypot(yv);

            let n_rad = p.node_n_deg.to_radians();
            let i_rad = p.incl_deg.to_radians();
            let w_rad = p.peri_w_deg.to_radians();
            let vw = v + w_rad;

            let xh = r_helio
                * (n_rad.cos() * vw.cos() - n_rad.sin() * vw.sin() * i_rad.cos());
            let yh = r_helio
                * (n_rad.sin() * vw.cos() + n_rad.cos() * vw.sin() * i_rad.cos());
            let zh = r_helio * (vw.sin() * i_rad.sin());

            let xg = xh - x_earth;
            let yg = yh - y_earth;
            let zg = zh - z_earth;

            let xe = xg;
            let ye = yg * cos_eps - zg * sin_eps;
            let ze = yg * sin_eps + zg * cos_eps;

            let dist = xe.hypot(ye).hypot(ze).max(1e-9);
            let ra_p_deg = wrap_360(ye.atan2(xe).to_degrees());
            let dec_p_deg = (ze / dist).clamp(-1.0, 1.0).asin().to_degrees();

            let sub_lat = dec_p_deg;
            let sub_lon = wrap_signed_180(ra_p_deg - gmst_deg);
            let (az, alt, up) = horizon_coords(ra_p_deg, dec_p_deg, gmst_deg, observer);
            let (elong, cos_elong) =
                angular_separation_deg(ra_sun_deg, dec_sun_deg, ra_p_deg, dec_p_deg);

            // Approximate phase angle via Earth-Planet-Sun triangle
            let cos_phase = ((r_helio * r_helio + dist * dist - r_earth_au * r_earth_au)
                / (2.0 * r_helio * dist))
                .clamp(-1.0, 1.0);
            let phase = (0.5 * (1.0 + cos_phase)).clamp(0.0, 1.0);
            let _ = cos_elong;

            bodies.push(BodyEphemeris {
                id: p.id,
                name: p.id.name().to_string(),
                symbol: p.id.symbol().to_string(),
                color_hex: p.id.color_hex().to_string(),
                ra_deg: ra_p_deg,
                dec_deg: dec_p_deg,
                subpoint_lat_deg: sub_lat,
                subpoint_lon_deg: sub_lon,
                azimuth_deg: az,
                altitude_deg: alt,
                above_horizon: up,
                elongation_deg: elong,
                phase_fraction: phase,
            });
        }

        let lighting_preset = if sun_alt >= 10.0 {
            LightingPreset::Daylight
        } else if sun_alt >= 0.0 {
            LightingPreset::GoldenHour
        } else if sun_alt >= -12.0 {
            LightingPreset::Twilight
        } else {
            LightingPreset::Night
        };

        let raw_turns = (unix_secs as f64) * CLOUD_DRIFT_TURNS_PER_SEC;
        let cloud_drift_phase = raw_turns - raw_turns.floor();

        // Reference PI so clippy/unused warnings don't fire if constants adjusted
        let _ = PI;

        Self {
            unix_secs,
            gmst_deg,
            sun_ecef_dir,
            sun,
            moon,
            lunar_phase_name,
            bodies,
            cloud_wind_speed_mps: CLOUD_WIND_SPEED_MPS,
            cloud_drift_phase,
            lighting_preset,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn computes_all_seven_celestial_bodies() {
        let observer = Wgs84GeoCoord::new(29.6197, -95.2066, 10.0);
        let snap = CampusSkySnapshot::compute(1_764_540_000, observer);
        assert_eq!(snap.bodies.len(), 7);
        assert_eq!(snap.bodies[0].id, CelestialBody::Sun);
        assert_eq!(snap.bodies[1].id, CelestialBody::Moon);
        assert_eq!(snap.bodies[2].id, CelestialBody::Mercury);
        assert_eq!(snap.bodies[6].id, CelestialBody::Saturn);
    }

    #[test]
    fn solar_declination_and_unit_vector_are_physically_valid() {
        let observer = Wgs84GeoCoord::new(29.6197, -95.2066, 10.0);
        for offset in [0_u64, 7_776_000, 15_552_000, 23_328_000] {
            let snap = CampusSkySnapshot::compute(1_760_000_000 + offset, observer);
            assert!(
                snap.sun.dec_deg.abs() <= 23.5,
                "solar declination out of bounds: {}",
                snap.sun.dec_deg
            );
            let norm = (snap.sun_ecef_dir[0].powi(2)
                + snap.sun_ecef_dir[1].powi(2)
                + snap.sun_ecef_dir[2].powi(2))
            .sqrt();
            assert!((norm - 1.0).abs() < 1e-9, "unit vector norm={norm}");
            assert!((0.0..=1.0).contains(&snap.moon.phase_fraction));
            assert!((0.0..1.0).contains(&snap.cloud_drift_phase));
        }
    }

    #[test]
    fn day_vs_night_lighting_preset_tracks_solar_altitude() {
        let observer = Wgs84GeoCoord::new(0.0, 0.0, 0.0);
        // Vernal equinox ~ 2026-03-20 12:00:00 UTC -> Sun near zenith at (0,0)
        let noon = 1_774_008_000_u64;
        let snap_noon = CampusSkySnapshot::compute(noon, observer);
        assert_eq!(snap_noon.lighting_preset, LightingPreset::Daylight);

        let midnight = noon + 43_200;
        let snap_night = CampusSkySnapshot::compute(midnight, observer);
        assert_eq!(snap_night.lighting_preset, LightingPreset::Night);
    }
}
