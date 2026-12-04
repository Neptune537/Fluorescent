//! Pure-Rust Responsive Command Center & Mobile-First Sims Campus UI (`fluorescent-ui`).
//!
//! Renders HTML5 + SVG + CSS directly in Rust with **zero JavaScript** (`§1.14` compliant),
//! supporting:
//! - Mobile `CompactPortrait`, `StandardTablet`, and `WidescreenHud` breakpoints
//! - Start Menu navigation tiles & platform links
//! - 3D WGS84 Orthographic Tactical Globe with Solar Terminator, Cloud Drift & 7 Celestial Bodies
//! - Top-Down & Isometric 2.5D ("Sims View") Campus Floor Plan + Build Mode Forms
//! - Sims-Style Agent Needs (Energy, Focus, Social, Morale), Moods & Task Dispatch
//! - Per-Campus Celestial Sky Polar Radar & Atmospheric Lighting Presets
//! - Cluster Telemetry, Guild Bounties & Interactive 2-of-3 Quorum Voting

use fluorescent_geodesy::OrthographicGlobeProjector;
use fluorescent_sim::{BuildableKind, Campus, CampusSimRegistry};
use fluorescent_sky::CampusSkySnapshot;
use std::fmt::Write;

/// Parameters controlling the rendered Command Center view.
#[derive(Clone, Debug)]
pub struct ViewParams<'a> {
    pub selected_campus: String,
    pub active_tab: String,
    pub floor_mode: String,
    pub globe_lon_offset: f64,
    pub walls: &'a [[f32; 4]],
    pub cluster_summary: &'a str,
    pub token_summary: &'a str,
    pub public_mode: bool,
}

impl Default for ViewParams<'static> {
    fn default() -> Self {
        Self {
            selected_campus: "kuroshio-fortress".into(),
            active_tab: "all".into(),
            floor_mode: "top".into(),
            globe_lon_offset: 0.0,
            walls: &[],
            cluster_summary: "3 campuses online • Zero-JS Fluorescent V2",
            token_summary: "33% Scuttle Reserve Active",
            public_mode: false,
        }
    }
}

/// Escapes untrusted strings before embedding in HTML/SVG attributes or text nodes.
pub fn html_escape(input: &str) -> String {
    let mut out = String::with_capacity(input.len() + 8);
    for ch in input.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            _ => out.push(ch),
        }
    }
    out
}

fn nav_href(campus: &str, tab: &str, floor: &str, lon_offset: f64) -> String {
    format!(
        "/app?campus={}&tab={}&floor={}&lon={:.1}",
        html_escape(campus),
        html_escape(tab),
        html_escape(floor),
        lon_offset
    )
}

fn continent_polylines() -> &'static [&'static [(f64, f64)]] {
    &[
        // North America
        &[
            (70.0, -162.0),
            (60.0, -140.0),
            (49.0, -125.0),
            (32.0, -117.0),
            (18.0, -103.0),
            (9.0, -79.0),
            (21.0, -87.0),
            (29.0, -95.0),
            (25.0, -80.0),
            (41.0, -70.0),
            (47.0, -53.0),
            (60.0, -65.0),
            (68.0, -82.0),
            (70.0, -162.0),
        ],
        // South America
        &[
            (10.0, -75.0),
            (10.0, -62.0),
            (-5.0, -35.0),
            (-23.0, -42.0),
            (-35.0, -56.0),
            (-54.0, -68.0),
            (-42.0, -74.0),
            (-18.0, -71.0),
            (-2.0, -81.0),
            (10.0, -75.0),
        ],
        // Europe + Africa
        &[
            (70.0, 28.0),
            (60.0, 5.0),
            (51.0, 1.0),
            (37.0, -9.0),
            (36.0, -5.0),
            (21.0, -17.0),
            (5.0, -8.0),
            (4.0, 9.0),
            (-18.0, 12.0),
            (-34.0, 18.0),
            (-26.0, 33.0),
            (-2.0, 41.0),
            (12.0, 51.0),
            (30.0, 32.0),
            (36.0, 28.0),
            (42.0, 29.0),
            (55.0, 21.0),
            (70.0, 28.0),
        ],
        // Asia
        &[
            (36.0, 28.0),
            (42.0, 42.0),
            (55.0, 60.0),
            (73.0, 80.0),
            (68.0, 175.0),
            (52.0, 141.0),
            (35.0, 140.0),
            (22.0, 114.0),
            (10.0, 106.0),
            (1.0, 104.0),
            (16.0, 96.0),
            (8.0, 77.0),
            (25.0, 62.0),
            (13.0, 44.0),
            (30.0, 32.0),
            (36.0, 28.0),
        ],
        // Australia
        &[
            (-12.0, 130.0),
            (-12.0, 142.0),
            (-28.0, 153.0),
            (-38.0, 145.0),
            (-32.0, 116.0),
            (-21.0, 114.0),
            (-12.0, 130.0),
        ],
    ]
}

fn render_globe_svg(
    reg: &CampusSimRegistry,
    selected: &Campus,
    sky: &CampusSkySnapshot,
    params: &ViewParams<'_>,
) -> String {
    let cx = 180.0_f64;
    let cy = 175.0_f64;
    let r = 136.0_f64;
    let center_lat = (selected.anchor.latitude * 0.45).clamp(-45.0, 45.0);
    let center_lon =
        (selected.anchor.longitude + params.globe_lon_offset + 180.0).rem_euclid(360.0) - 180.0;
    let proj = OrthographicGlobeProjector::new(center_lat, center_lon);

    let mut svg = String::with_capacity(6144);
    write!(
        svg,
        r##"<svg viewBox="0 0 360 350" class="globe-svg" role="img" aria-label="Nautilus WGS84 Orthographic Globe">
<defs>
  <radialGradient id="oceanGrad" cx="38%" cy="32%" r="68%">
    <stop offset="0%" stop-color="#0ea5e9" stop-opacity="0.35"/>
    <stop offset="55%" stop-color="#0f2942"/>
    <stop offset="100%" stop-color="#050b16"/>
  </radialGradient>
  <clipPath id="globeClip"><circle cx="{cx}" cy="{cy}" r="{r}"/></clipPath>
</defs>
<rect width="360" height="350" rx="16" fill="#030712"/>
"##
    )
    .unwrap();

    // Crisp background stars
    for i in 0..24 {
        let sx = ((i * 53 + 19) % 344 + 8) as f64;
        let sy = ((i * 89 + 11) % 334 + 8) as f64;
        let dx = sx - cx;
        let dy = sy - cy;
        if dx * dx + dy * dy > (r + 12.0) * (r + 12.0) {
            let sr = if i % 3 == 0 { 1.4 } else { 0.9 };
            write!(
                svg,
                r##"<circle cx="{sx:.1}" cy="{sy:.1}" r="{sr}" fill="#cbd5e1" opacity="0.65"/>"##
            )
            .unwrap();
        }
    }

    // Atmosphere halo + Earth sphere
    write!(
        svg,
        r##"<circle cx="{cx}" cy="{cy}" r="{:.1}" fill="none" stroke="#38bdf8" stroke-opacity="0.3" stroke-width="5"/>
<circle cx="{cx}" cy="{cy}" r="{r}" fill="url(#oceanGrad)" stroke="#38bdf8" stroke-opacity="0.55" stroke-width="1.5"/>
<g clip-path="url(#globeClip)">"##,
        r + 2.5
    )
    .unwrap();

    // Graticule lines every 30 degrees
    for lat in [-60, -30, 0, 30, 60] {
        let mut pts = String::new();
        for lon_step in (-180..=180).step_by(10) {
            let p = proj.project(lat as f64, lon_step as f64);
            if p.visible {
                let sx = cx + p.x * r;
                let sy = cy - p.y * r;
                let _ = write!(pts, "{sx:.1},{sy:.1} ");
            } else if !pts.is_empty() {
                let _ = write!(
                    svg,
                    r##"<polyline points="{pts}" fill="none" stroke="#38bdf8" stroke-opacity="0.16" stroke-width="0.8"/>"##
                );
                pts.clear();
            }
        }
        if !pts.is_empty() {
            let _ = write!(
                svg,
                r##"<polyline points="{pts}" fill="none" stroke="#38bdf8" stroke-opacity="0.16" stroke-width="0.8"/>"##
            );
        }
    }
    for lon in (-180..180).step_by(30) {
        let mut pts = String::new();
        for lat_step in (-85..=85).step_by(10) {
            let p = proj.project(lat_step as f64, lon as f64);
            if p.visible {
                let sx = cx + p.x * r;
                let sy = cy - p.y * r;
                let _ = write!(pts, "{sx:.1},{sy:.1} ");
            } else if !pts.is_empty() {
                let _ = write!(
                    svg,
                    r##"<polyline points="{pts}" fill="none" stroke="#38bdf8" stroke-opacity="0.16" stroke-width="0.8"/>"##
                );
                pts.clear();
            }
        }
        if !pts.is_empty() {
            let _ = write!(
                svg,
                r##"<polyline points="{pts}" fill="none" stroke="#38bdf8" stroke-opacity="0.16" stroke-width="0.8"/>"##
            );
        }
    }

    // Continental outlines
    for poly in continent_polylines() {
        let mut d = String::new();
        let mut drawing = false;
        for &(lat, lon) in *poly {
            let p = proj.project(lat, lon);
            if p.visible {
                let sx = cx + p.x * r;
                let sy = cy - p.y * r;
                if drawing {
                    let _ = write!(d, " L{sx:.1},{sy:.1}");
                } else {
                    let _ = write!(d, "M{sx:.1},{sy:.1}");
                    drawing = true;
                }
            } else {
                drawing = false;
            }
        }
        if !d.is_empty() {
            let _ = write!(
                svg,
                r##"<path d="{d}" fill="#14532d" fill-opacity="0.48" stroke="#34d399" stroke-opacity="0.65" stroke-width="1.2"/>"##
            );
        }
    }

    // Night-side solar terminator sampling + physical cloud advection layer
    let [sx_sun, sy_sun, sz_sun] = sky.sun_ecef_dir;
    let cloud_lon_shift = sky.cloud_drift_phase * 360.0;
    for lat_idx in -6_i32..=6_i32 {
        let lat = (lat_idx * 12) as f64;
        let (slat, clat) = lat.to_radians().sin_cos();
        for lon_idx in -12_i32..12_i32 {
            let lon = (lon_idx * 15) as f64;
            let p = proj.project(lat, lon);
            if !p.visible {
                continue;
            }
            let px = cx + p.x * r;
            let py = cy - p.y * r;
            let (slon, clon) = lon.to_radians().sin_cos();
            let dot = clat * clon * sx_sun + clat * slon * sy_sun + slat * sz_sun;
            if dot < 0.0 {
                let alpha = ((-dot).min(0.6) * 0.85).clamp(0.12, 0.52);
                let _ = write!(
                    svg,
                    r##"<circle cx="{px:.1}" cy="{py:.1}" r="14" fill="#020617" fill-opacity="{alpha:.2}"/>"##
                );
                if (lat_idx + lon_idx).abs() % 3 == 0 {
                    let _ = write!(
                        svg,
                        r##"<circle cx="{px:.1}" cy="{py:.1}" r="1.3" fill="#fbbf24" opacity="0.7"/>"##
                    );
                }
            }
            // Real-time cloud wisps drifting at 20 m/s
            let cloud_lon = ((lon + cloud_lon_shift + 180.0).rem_euclid(360.0)) - 180.0;
            let cp = proj.project(lat + 4.0, cloud_lon);
            if cp.visible && (lat_idx.abs() + lon_idx.abs()) % 2 == 0 {
                let cpx = cx + cp.x * r;
                let cpy = cy - cp.y * r;
                let _ = write!(
                    svg,
                    r##"<ellipse cx="{cpx:.1}" cy="{cpy:.1}" rx="12" ry="4.5" fill="#f8fafc" fill-opacity="0.16"/>"##
                );
            }
        }
    }

    // Plot Campuses (privacy-filtered in public_mode)
    for campus in reg.campuses().values() {
        let (lat, lon) = if params.public_mode {
            match campus.disclosure.filter(&campus.anchor) {
                Some([la, lo]) => (la, lo),
                None => continue,
            }
        } else {
            (campus.anchor.latitude, campus.anchor.longitude)
        };
        let p = proj.project(lat, lon);
        if p.visible {
            let px = cx + p.x * r;
            let py = cy - p.y * r;
            let is_sel = campus.id == selected.id;
            let color = if is_sel { "#22d3ee" } else { "#fbbf24" };
            let pr = if is_sel { 6.5 } else { 4.5 };
            let _ = write!(
                svg,
                r##"<circle cx="{px:.1}" cy="{py:.1}" r="{:.1}" fill="none" stroke="{color}" stroke-width="1.5" opacity="0.6"/>
<circle cx="{px:.1}" cy="{py:.1}" r="{pr}" fill="{color}" stroke="#020617" stroke-width="1.5"/>
<text x="{:.1}" y="{:.1}" fill="#f8fafc" font-size="9.5" font-weight="600">{}</text>"##,
                pr + 4.0,
                px + 9.0,
                py + 3.0,
                html_escape(&campus.name)
            );
        }
    }

    // Plot subsolar and sublunar markers on Earth surface
    let sub_sun = proj.project(sky.sun.subpoint_lat_deg, sky.sun.subpoint_lon_deg);
    if sub_sun.visible {
        let sx = cx + sub_sun.x * r;
        let sy = cy - sub_sun.y * r;
        let _ = write!(
            svg,
            r##"<circle cx="{sx:.1}" cy="{sy:.1}" r="10" fill="#fde047" fill-opacity="0.28"/><text x="{sx:.1}" y="{:.1}" text-anchor="middle" fill="#fde047" font-size="13">☀</text>"##,
            sy + 4.0
        );
    }
    let sub_moon = proj.project(sky.moon.subpoint_lat_deg, sky.moon.subpoint_lon_deg);
    if sub_moon.visible {
        let mx = cx + sub_moon.x * r;
        let my = cy - sub_moon.y * r;
        let _ = write!(
            svg,
            r##"<circle cx="{mx:.1}" cy="{my:.1}" r="8" fill="#e2e8f0" fill-opacity="0.22"/><text x="{mx:.1}" y="{:.1}" text-anchor="middle" fill="#f1f5f9" font-size="12">☾</text>"##,
            my + 4.0
        );
    }

    svg.push_str("</g>");

    // Outer orbital ring showing Sun, Moon & 5 planets relative to globe center longitude
    let orbit_r = r + 24.0;
    let _ = write!(
        svg,
        r##"<circle cx="{cx}" cy="{cy}" r="{orbit_r:.1}" fill="none" stroke="#1e293b" stroke-dasharray="3,4" stroke-width="1"/>"##
    );
    for body in &sky.bodies {
        let ang = (body.subpoint_lon_deg - center_lon).to_radians() - std::f64::consts::FRAC_PI_2;
        let bx = cx + orbit_r * ang.cos();
        let by = cy + orbit_r * ang.sin();
        let _ = write!(
            svg,
            r##"<circle cx="{bx:.1}" cy="{by:.1}" r="7.5" fill="#0f172a" stroke="{}" stroke-width="1.2"/>
<text x="{bx:.1}" y="{:.1}" text-anchor="middle" fill="{}" font-size="10">{}</text>"##,
            body.color_hex,
            by + 3.5,
            body.color_hex,
            body.symbol
        );
    }

    svg.push_str("</svg>");
    svg
}

fn project_floor_pt(east: f64, north: f64, up: f64, iso: bool) -> (f64, f64) {
    if iso {
        // Isometric 2.5D ("Sims view") around 400x330 viewport
        let sx = 200.0 + (east - north) * 8.2;
        let sy = 165.0 + (east + north) * 4.4 - up * 9.0;
        (sx, sy)
    } else {
        // Flat Top-Down 2D in meters (-18..+18)
        let sx = 200.0 + east * 9.8;
        let sy = 165.0 - north * 8.6;
        (sx, sy)
    }
}

fn mood_color(mood: &str) -> &'static str {
    match mood {
        "Thriving" => "#22c55e",
        "Focused" => "#38bdf8",
        "Steady" => "#a3e635",
        "Tired" => "#f59e0b",
        _ => "#ef4444",
    }
}

fn render_floorplan_svg(selected: &Campus, sky: &CampusSkySnapshot, params: &ViewParams<'_>) -> String {
    let iso = params.floor_mode == "iso";
    let tint = sky.lighting_preset.accent_hex();
    let mut svg = String::with_capacity(4096);

    write!(
        svg,
        r##"<svg viewBox="0 0 400 330" class="floor-svg" role="img" aria-label="Campus Floor Plan">
<rect width="400" height="330" rx="14" fill="#070b14" stroke="{tint}" stroke-opacity="0.35"/>
"##
    )
    .unwrap();

    // Perimeter floor slab (-16..+16 m East/North)
    let c0 = project_floor_pt(-16.0, -16.0, 0.0, iso);
    let c1 = project_floor_pt(16.0, -16.0, 0.0, iso);
    let c2 = project_floor_pt(16.0, 16.0, 0.0, iso);
    let c3 = project_floor_pt(-16.0, 16.0, 0.0, iso);
    let _ = write!(
        svg,
        r##"<polygon points="{:.1},{:.1} {:.1},{:.1} {:.1},{:.1} {:.1},{:.1}" fill="#0f172a" stroke="#1e293b" stroke-width="1.5"/>"##,
        c0.0, c0.1, c1.0, c1.1, c2.0, c2.1, c3.0, c3.1
    );

    // 4m ENU grid lines
    for step in (-16..=16).step_by(4) {
        let s = step as f64;
        let (a0, a1) = (project_floor_pt(s, -16.0, 0.0, iso), project_floor_pt(s, 16.0, 0.0, iso));
        let (b0, b1) = (project_floor_pt(-16.0, s, 0.0, iso), project_floor_pt(16.0, s, 0.0, iso));
        let _ = write!(
            svg,
            r##"<line x1="{:.1}" y1="{:.1}" x2="{:.1}" y2="{:.1}" stroke="#1e293b" stroke-width="0.7"/>
<line x1="{:.1}" y1="{:.1}" x2="{:.1}" y2="{:.1}" stroke="#1e293b" stroke-width="0.7"/>"##,
            a0.0, a0.1, a1.0, a1.1, b0.0, b0.1, b1.0, b1.1
        );
    }

    // Fortress walls mapped into ENU (-z becomes +north centered at z=-28)
    for [wx, wz, ww, wd] in params.walls {
        let east = *wx as f64;
        let north = -(*wz as f64 + 28.0);
        let hw = (*ww as f64) * 0.5;
        let hd = (*wd as f64) * 0.5;
        if east.abs() > 17.5 || north.abs() > 17.5 {
            continue;
        }
        let p0 = project_floor_pt(east - hw, north - hd, 0.0, iso);
        let p1 = project_floor_pt(east + hw, north - hd, 0.0, iso);
        let p2 = project_floor_pt(east + hw, north + hd, 0.0, iso);
        let p3 = project_floor_pt(east - hw, north + hd, 0.0, iso);
        let _ = write!(
            svg,
            r##"<polygon points="{:.1},{:.1} {:.1},{:.1} {:.1},{:.1} {:.1},{:.1}" fill="#334155" fill-opacity="0.82" stroke="#64748b" stroke-width="1"/>"##,
            p0.0, p0.1, p1.0, p1.1, p2.0, p2.1, p3.0, p3.1
        );
        if iso {
            let t0 = project_floor_pt(east - hw, north - hd, 1.4, true);
            let t1 = project_floor_pt(east + hw, north - hd, 1.4, true);
            let t2 = project_floor_pt(east + hw, north + hd, 1.4, true);
            let t3 = project_floor_pt(east - hw, north + hd, 1.4, true);
            let _ = write!(
                svg,
                r##"<polygon points="{:.1},{:.1} {:.1},{:.1} {:.1},{:.1} {:.1},{:.1}" fill="#475569" fill-opacity="0.65" stroke="#94a3b8" stroke-width="0.8"/>"##,
                t0.0, t0.1, t1.0, t1.1, t2.0, t2.1, t3.0, t3.1
            );
        }
    }

    // Placed campus objects
    for obj in selected.objects.values() {
        let (ox, oy) = project_floor_pt(obj.enu[0], obj.enu[1], obj.enu[2], iso);
        let kind_meta = BuildableKind::from_slug(&obj.kind);
        let icon = kind_meta.map(|k| k.icon()).unwrap_or("📦");
        let yaw_rad = obj.yaw_degrees.to_radians();
        let dir_x = ox + yaw_rad.sin() * 14.0;
        let dir_y = oy - yaw_rad.cos() * 14.0;
        let _ = write!(
            svg,
            r##"<line x1="{ox:.1}" y1="{oy:.1}" x2="{dir_x:.1}" y2="{dir_y:.1}" stroke="#38bdf8" stroke-width="1.4" opacity="0.75"/>
<rect x="{:.1}" y="{:.1}" width="20" height="20" rx="5" fill="#0f172a" stroke="#38bdf8" stroke-width="1.3"/>
<text x="{ox:.1}" y="{:.1}" text-anchor="middle" font-size="11">{icon}</text>
<text x="{ox:.1}" y="{:.1}" text-anchor="middle" fill="#cbd5e1" font-size="8">{}</text>"##,
            ox - 10.0,
            oy - 10.0,
            oy + 4.0,
            oy + 19.0,
            html_escape(&obj.label)
        );
    }

    // Agents stationed on floor plan with mood rings
    for a in selected.agents.values() {
        let (ax, ay) = project_floor_pt(a.enu[0], a.enu[1], a.enu[2] + if iso { 0.4 } else { 0.0 }, iso);
        let mcolor = mood_color(a.needs.mood());
        let label = if a.name.is_empty() { &a.agent } else { &a.name };
        let short = label.split_whitespace().next().unwrap_or(label);
        let _ = write!(
            svg,
            r##"<circle cx="{ax:.1}" cy="{ay:.1}" r="11" fill="{mcolor}" fill-opacity="0.22" stroke="{mcolor}" stroke-width="2"/>
<circle cx="{ax:.1}" cy="{ay:.1}" r="5.5" fill="#f8fafc"/>
<text x="{ax:.1}" y="{:.1}" text-anchor="middle" fill="{mcolor}" font-size="8.5" font-weight="700">{}</text>"##,
            ay - 14.0,
            html_escape(short)
        );
    }

    let _ = write!(
        svg,
        r##"<text x="14" y="20" fill="#94a3b8" font-size="10">ENU Tangent Frame (±16m) • Mode: {}</text>
</svg>"##,
        if iso { "Isometric 2.5D Sims" } else { "Top-Down 2D" }
    );
    svg
}

fn render_sky_radar_svg(sky: &CampusSkySnapshot) -> String {
    let cx = 140.0_f64;
    let cy = 140.0_f64;
    let r = 110.0_f64;
    let mut svg = String::with_capacity(2048);

    write!(
        svg,
        r##"<svg viewBox="0 0 280 280" class="sky-svg" role="img" aria-label="Polar Sky Dome Radar">
<rect width="280" height="280" rx="14" fill="#040814"/>
<circle cx="{cx}" cy="{cy}" r="{r}" fill="#0b1222" stroke="#38bdf8" stroke-opacity="0.5" stroke-width="1.5"/>
<circle cx="{cx}" cy="{cy}" r="{:.1}" fill="none" stroke="#1e293b" stroke-dasharray="3,3"/>
<circle cx="{cx}" cy="{cy}" r="{:.1}" fill="none" stroke="#1e293b" stroke-dasharray="3,3"/>
<line x1="{cx}" y1="{:.1}" x2="{cx}" y2="{:.1}" stroke="#1e293b"/>
<line x1="{:.1}" y1="{cy}" x2="{:.1}" y2="{cy}" stroke="#1e293b"/>
<text x="{cx}" y="22" text-anchor="middle" fill="#94a3b8" font-size="10" font-weight="700">N</text>
<text x="262" y="{:.1}" text-anchor="middle" fill="#94a3b8" font-size="10" font-weight="700">E</text>
<text x="{cx}" y="268" text-anchor="middle" fill="#94a3b8" font-size="10" font-weight="700">S</text>
<text x="18" y="{:.1}" text-anchor="middle" fill="#94a3b8" font-size="10" font-weight="700">W</text>
"##,
        r * 0.667,
        r * 0.333,
        cy - r,
        cy + r,
        cx - r,
        cx + r,
        cy + 4.0,
        cy + 4.0
    )
    .unwrap();

    for b in &sky.bodies {
        let clamped_alt = b.altitude_deg.clamp(-10.0, 90.0);
        let radial = if clamped_alt >= 0.0 {
            (90.0 - clamped_alt) / 90.0 * r
        } else {
            r + 12.0
        };
        let az_rad = b.azimuth_deg.to_radians();
        let bx = cx + radial * az_rad.sin();
        let by = cy - radial * az_rad.cos();
        let op = if b.above_horizon { "1.0" } else { "0.35" };
        let _ = write!(
            svg,
            r##"<g opacity="{op}">
<circle cx="{bx:.1}" cy="{by:.1}" r="9" fill="#0f172a" stroke="{}" stroke-width="1.4"/>
<text x="{bx:.1}" y="{:.1}" text-anchor="middle" fill="{}" font-size="11">{}</text>
<text x="{:.1}" y="{:.1}" fill="#e2e8f0" font-size="8.5">{}</text>
</g>"##,
            b.color_hex,
            by + 3.8,
            b.color_hex,
            b.symbol,
            bx + 11.0,
            by + 3.0,
            b.name
        );
    }
    svg.push_str("</svg>");
    svg
}

/// Renders the complete responsive, zero-JS Fluorescent V2 Command Center HTML document.
pub fn render_command_center_html(
    reg: &CampusSimRegistry,
    unix_secs: u64,
    params: &ViewParams<'_>,
) -> String {
    let selected = reg
        .campuses()
        .get(&params.selected_campus)
        .or_else(|| reg.campuses().values().next())
        .expect("registry must contain at least one campus");

    let sky = CampusSkySnapshot::compute(unix_secs, selected.anchor);
    let tab = params.active_tab.as_str();
    let show_all = tab == "all";
    let show_globe = show_all || tab == "globe";
    let show_floor = show_all || tab == "floor";
    let show_agents = show_all || tab == "agents";
    let show_sky = show_all || tab == "sky";
    let show_gov = show_all || tab == "gov";

    let mut out = String::with_capacity(24_576);
    out.push_str(
        r##"<!DOCTYPE html>
<html lang="en">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1, viewport-fit=cover">
<title>Kuroshio Office • Fluorescent V2 Command Center</title>
<link rel="manifest" href="/manifest.webmanifest">
<meta name="theme-color" content="#07090e">
<style>
:root{
  --bg:#060911;--panel:#0e1422;--card:#131b2e;--border:#1e293b;
  --accent:#38bdf8;--cyan:#22d3ee;--green:#22c55e;--amber:#f59e0b;--red:#ef4444;
  --text:#f1f5f9;--dim:#94a3b8;
}
*{box-sizing:border-box;margin:0;padding:0}
body{background:var(--bg);color:var(--text);font-family:system-ui,-apple-system,Segoe UI,Roboto,sans-serif;line-height:1.4;padding-bottom:76px}
a{color:var(--accent);text-decoration:none}
.topbar{background:#0b0f1a;border-bottom:1px solid var(--border);padding:12px 16px;display:flex;flex-wrap:wrap;justify-content:space-between;align-items:center;gap:10px;position:sticky;top:0;z-index:20}
.brand h1{font-size:1.1rem;letter-spacing:.03em;color:var(--cyan)}
.brand p{font-size:.78rem;color:var(--dim)}
.badges{display:flex;flex-wrap:wrap;gap:6px}
.badge{background:var(--card);border:1px solid var(--border);padding:4px 9px;border-radius:999px;font-size:.75rem;color:var(--text)}
.start-menu{display:grid;grid-template-columns:repeat(auto-fit,minmax(132px,1fr));gap:8px;padding:12px 16px;background:#090d16;border-bottom:1px solid var(--border)}
.tile{display:flex;align-items:center;gap:8px;background:var(--card);border:1px solid var(--border);border-radius:10px;padding:9px 11px;font-size:.83rem;font-weight:600;color:var(--text)}
.tile.active,.tile:hover{border-color:var(--cyan);background:#162338}
.campus-strip{display:flex;flex-wrap:wrap;align-items:center;gap:8px;padding:10px 16px;background:#070b13;border-bottom:1px solid var(--border)}
.pill{padding:5px 11px;border-radius:999px;border:1px solid var(--border);background:var(--panel);color:var(--dim);font-size:.8rem}
.pill.selected{border-color:var(--cyan);color:var(--cyan);font-weight:700}
.wrap{max-width:1440px;margin:0 auto;padding:14px 16px;display:grid;grid-template-columns:1fr;gap:14px}
@media(min-width:840px){.wrap{grid-template-columns:repeat(2,minmax(0,1fr))} .span2{grid-column:1/-1}}
@media(min-width:1240px){.wrap.all-view{grid-template-columns:repeat(3,minmax(0,1fr))}}
.panel{background:var(--panel);border:1px solid var(--border);border-radius:14px;padding:14px;display:flex;flex-direction:column;gap:12px}
.panel-head{display:flex;justify-content:space-between;align-items:center;flex-wrap:wrap;gap:8px;border-bottom:1px solid var(--border);padding-bottom:8px}
.panel-head h2{font-size:1rem;color:#e2e8f0}
.sub{font-size:.78rem;color:var(--dim)}
.globe-svg,.floor-svg,.sky-svg{width:100%;height:auto;display:block;border-radius:10px}
.controls-row{display:flex;flex-wrap:wrap;gap:6px;align-items:center}
.btn,button{background:#172554;color:#e0f2fe;border:1px solid #1d4ed8;border-radius:8px;padding:6px 10px;font-size:.78rem;font-weight:600;cursor:pointer}
.btn.sec,button.sec{background:var(--card);border-color:var(--border);color:var(--text)}
.btn.warn,button.warn{background:#451a03;border-color:#b45309;color:#fde68a}
.btn.danger,button.danger{background:#450a0a;border-color:#991b1b;color:#fecaca}
form.inline{display:flex;flex-wrap:wrap;gap:6px;align-items:center}
input,select{background:#090e1a;color:var(--text);border:1px solid var(--border);border-radius:7px;padding:6px 8px;font-size:.78rem}
.grid-cards{display:grid;grid-template-columns:repeat(auto-fit,minmax(230px,1fr));gap:10px}
.card{background:var(--card);border:1px solid var(--border);border-radius:10px;padding:10px;display:flex;flex-direction:column;gap:7px}
.card-top{display:flex;justify-content:space-between;align-items:center;gap:6px}
.mood{font-size:.7rem;font-weight:700;padding:2px 7px;border-radius:999px;border:1px solid currentColor}
.meter{display:flex;align-items:center;gap:6px;font-size:.73rem}
.meter span.lbl{width:46px;color:var(--dim)}
.bar-bg{flex:1;height:7px;background:#090e1a;border-radius:999px;overflow:hidden}
.bar-fill{height:100%;border-radius:999px}
table{width:100%;border-collapse:collapse;font-size:.78rem}
th,td{padding:6px 6px;border-bottom:1px solid var(--border);text-align:left}
th{color:var(--dim);font-weight:600}
.mobile-dock{display:none}
@media(max-width:720px){
  .mobile-dock{display:flex;justify-content:space-around;position:fixed;bottom:0;left:0;right:0;background:#090d16ee;border-top:1px solid var(--border);padding:8px 4px;z-index:30}
  .mobile-dock a{font-size:.72rem;color:var(--text);display:flex;flex-direction:column;align-items:center;gap:2px}
}
</style>
</head>
<body>
"##,
    );

    // Topbar
    let _ = write!(
        out,
        r##"<header class="topbar">
  <div class="brand">
    <h1>🔬 KUROSHIO OFFICE // FLUORESCENT V2 COMMAND CENTER</h1>
    <p>Pure-Rust Zero-JS App Shell • Open-Source SDK (<a href="/app/fluorescent_sdk.wasm">fluorescent_sdk.wasm</a>) • WGS84 ECEF Anchored</p>
  </div>
  <div class="badges">
    <span class="badge">📡 {}</span>
    <span class="badge">🛡️ {}</span>
    <span class="badge">☀ {}</span>
  </div>
</header>
"##,
        html_escape(params.cluster_summary),
        html_escape(params.token_summary),
        html_escape(sky.lighting_preset.label()),
    );

    // Start Menu Navigation Tiles
    out.push_str(r##"<nav class="start-menu" aria-label="Kuroshio Start Menu">"##);
    let tiles = [
        ("all", "🧭", "Start / All"),
        ("globe", "🌍", "Tactical Globe"),
        ("floor", "🏗️", "Floor & Build"),
        ("agents", "🧬", "Sims Agents"),
        ("sky", "☀️", "Sky & Weather"),
        ("gov", "🏛️", "Telemetry & Quorum"),
    ];
    for (t_id, icon, label) in tiles {
        let active_cls = if tab == t_id { " active" } else { "" };
        let href = nav_href(&selected.id, t_id, &params.floor_mode, params.globe_lon_offset);
        let _ = write!(
            out,
            r##"<a class="tile{active_cls}" href="{href}"><span>{icon}</span><span>{label}</span></a>"##
        );
    }
    out.push_str(
        r##"<a class="tile" href="/fortress-scan"><span>🗺️</span><span>Fortress Scan</span></a>
<a class="tile" href="/boardroom"><span>📊</span><span>Boardroom</span></a>
<a class="tile" href="/wiki"><span>📚</span><span>Obsidian Wiki</span></a>
<a class="tile" href="https://play.tr7n7t7.com" target="_blank" rel="noopener"><span>🎮</span><span>Play HeavenlyBound</span></a>
<a class="tile" href="https://radio.tr7n7t7.com" target="_blank" rel="noopener"><span>📻</span><span>Siren Radio 24/7</span></a>
</nav>
"##,
    );

    // Campus Selector Strip
    out.push_str(r##"<div class="campus-strip"><strong style="font-size:.8rem;color:var(--dim)">Active Campus:</strong>"##);
    for c in reg.campuses().values() {
        let cls = if c.id == selected.id {
            "pill selected"
        } else {
            "pill"
        };
        let href = nav_href(&c.id, tab, &params.floor_mode, 0.0);
        let _ = write!(
            out,
            r##"<a class="{cls}" href="{href}">{} ({} agents • {} objs)</a>"##,
            html_escape(&c.name),
            c.agents.len(),
            c.objects.len()
        );
    }
    let anchor_summary = if params.public_mode {
        selected.disclosure.sector_label(&selected.anchor)
    } else {
        let ecef = selected.anchor.to_ecef();
        format!(
            "{:.4}°, {:.4}° ({:.1}m) • ECEF [{:.0}, {:.0}, {:.0}]",
            selected.anchor.latitude,
            selected.anchor.longitude,
            selected.anchor.altitude_meters,
            ecef[0],
            ecef[1],
            ecef[2]
        )
    };
    let _ = write!(
        out,
        r##"<span class="sub" style="margin-left:auto">Locus: {anchor_summary}</span></div>"##
    );

    let wrap_cls = if show_all { "wrap all-view" } else { "wrap" };
    let _ = write!(out, r##"<main class="{wrap_cls}">"##);

    // 1. Tactical Globe Panel
    if show_globe {
        let globe_svg = render_globe_svg(reg, selected, &sky, params);
        let left_href = nav_href(
            &selected.id,
            tab,
            &params.floor_mode,
            params.globe_lon_offset - 30.0,
        );
        let center_href = nav_href(&selected.id, tab, &params.floor_mode, 0.0);
        let right_href = nav_href(
            &selected.id,
            tab,
            &params.floor_mode,
            params.globe_lon_offset + 30.0,
        );
        let _ = write!(
            out,
            r##"<section class="panel">
  <div class="panel-head">
    <h2>🌍 Nautilus WGS84 Tactical Globe</h2>
    <span class="sub">Real Sun, Moon, 5 Planets & {speed:.0} m/s Clouds</span>
  </div>
  {globe_svg}
  <div class="controls-row">
    <a class="btn sec" href="{left_href}">⟲ Rotate -30°</a>
    <a class="btn" href="{center_href}">🎯 Center Campus</a>
    <a class="btn sec" href="{right_href}">⟳ Rotate +30°</a>
  </div>
</section>
"##,
            speed = sky.cloud_wind_speed_mps
        );
    }

    // 2. Campus Floor Plan + Build Mode Panel
    if show_floor {
        let floor_svg = render_floorplan_svg(selected, &sky, params);
        let top_href = nav_href(&selected.id, tab, "top", params.globe_lon_offset);
        let iso_href = nav_href(&selected.id, tab, "iso", params.globe_lon_offset);
        let _ = write!(
            out,
            r##"<section class="panel">
  <div class="panel-head">
    <h2>🏗️ Campus Floor Plan & Build Mode</h2>
    <div class="controls-row">
      <a class="btn {top_cls}" href="{top_href}">📐 Top-Down</a>
      <a class="btn {iso_cls}" href="{iso_href}">🧊 Isometric Sims</a>
    </div>
  </div>
  {floor_svg}
  <form class="inline" method="POST" action="/app/action">
    <input type="hidden" name="op" value="place_object">
    <input type="hidden" name="campus" value="{campus_id}">
    <input type="hidden" name="tab" value="{tab_e}">
    <input type="hidden" name="floor" value="{floor_e}">
    <select name="kind" aria-label="Structure Type">"##,
            top_cls = if params.floor_mode == "top" { "" } else { "sec" },
            iso_cls = if params.floor_mode == "iso" { "" } else { "sec" },
            campus_id = html_escape(&selected.id),
            tab_e = html_escape(tab),
            floor_e = html_escape(&params.floor_mode),
        );
        for k in BuildableKind::ALL {
            let _ = write!(
                out,
                r##"<option value="{}">{} {}</option>"##,
                k.slug(),
                k.icon(),
                k.default_label()
            );
        }
        let next_obj_id = format!("obj_{}", selected.objects.len() + 1);
        let _ = write!(
            out,
            r##"</select>
    <input name="id" value="{next_obj_id}" placeholder="Object ID" size="10" required>
    <input name="east" type="number" step="0.5" value="2.0" style="width:64px" title="East (m)">
    <input name="north" type="number" step="0.5" value="2.0" style="width:64px" title="North (m)">
    <input name="yaw" type="number" step="15" value="0" style="width:58px" title="Yaw deg">
    <button type="submit">➕ Place Build Item</button>
  </form>
  <div class="controls-row">"##
        );
        for obj in selected.objects.values().take(6) {
            let _ = write!(
                out,
                r##"<form method="POST" action="/app/action" style="display:inline">
  <input type="hidden" name="op" value="remove_object">
  <input type="hidden" name="campus" value="{}">
  <input type="hidden" name="id" value="{}">
  <input type="hidden" name="tab" value="{}">
  <input type="hidden" name="floor" value="{}">
  <button type="submit" class="sec" title="Remove object">✖ {} ({:.0},{:.0})</button>
</form>"##,
                html_escape(&selected.id),
                html_escape(&obj.id),
                html_escape(tab),
                html_escape(&params.floor_mode),
                html_escape(&obj.label),
                obj.enu[0],
                obj.enu[1],
            );
        }
        out.push_str("</div></section>\n");
    }

    // 3. Celestial Sky & Weather Environment Panel
    if show_sky {
        let sky_svg = render_sky_radar_svg(&sky);
        let _ = write!(
            out,
            r##"<section class="panel">
  <div class="panel-head">
    <h2>☀️ Sky, Planets & Environment</h2>
    <span class="sub">Lunar Phase: {} ({:.0}%) • Cloud Drift: {:.1} m/s</span>
  </div>
  {sky_svg}
  <table>
    <thead><tr><th>Body</th><th>Alt</th><th>Azimuth</th><th>Subpoint (Lat/Lon)</th><th>State</th></tr></thead>
    <tbody>"##,
            sky.lunar_phase_name,
            sky.moon.phase_fraction * 100.0,
            sky.cloud_wind_speed_mps,
        );
        for b in &sky.bodies {
            let state = if b.above_horizon {
                "Visible"
            } else {
                "Below Horizon"
            };
            let _ = write!(
                out,
                r##"<tr><td>{} {}</td><td>{:.1}°</td><td>{:.0}°</td><td>{:.1}°, {:.1}°</td><td>{state}</td></tr>"##,
                b.symbol, b.name, b.altitude_deg, b.azimuth_deg, b.subpoint_lat_deg, b.subpoint_lon_deg
            );
        }
        out.push_str("</tbody></table></section>\n");
    }

    // 4. Sims-Style Agent Needs, Moods & Job Assignment Panel
    if show_agents {
        let _ = write!(
            out,
            r##"<section class="panel span2">
  <div class="panel-head">
    <h2>🧬 Sims-Style Agents & Job Dispatch ({})</h2>
    <span class="sub">Needs (0–100) • One Active Job per Agent (Herd Governance)</span>
  </div>
  <div class="grid-cards">"##,
            html_escape(&selected.name)
        );
        for a in selected.agents.values() {
            let mood = a.needs.mood();
            let mc = mood_color(mood);
            let disp = if a.name.is_empty() { &a.agent } else { &a.name };
            let job_str = a.job.as_deref().unwrap_or("Idle at station");
            let _ = write!(
                out,
                r##"<div class="card">
  <div class="card-top">
    <div><strong>{}</strong> <span class="sub">• {}</span></div>
    <span class="mood" style="color:{mc}">{mood}</span>
  </div>
  <div class="sub">📍 {} ({:.1}m E, {:.1}m N)</div>
  <div class="sub" style="color:#bae6fd">💼 {}</div>
  {}
  {}
  {}
  {}
  <form class="inline" method="POST" action="/app/action">
    <input type="hidden" name="op" value="agent_action">
    <input type="hidden" name="campus" value="{}">
    <input type="hidden" name="agent" value="{}">
    <input type="hidden" name="action" value="work">
    <input type="hidden" name="tab" value="{}">
    <input type="hidden" name="floor" value="{}">
    <input name="job" placeholder="Assign job..." style="flex:1;min-width:110px">
    <button type="submit">⚡ Work</button>
  </form>
  <div class="controls-row">
    <form method="POST" action="/app/action"><input type="hidden" name="op" value="agent_action"><input type="hidden" name="campus" value="{}"><input type="hidden" name="agent" value="{}"><input type="hidden" name="action" value="rest"><input type="hidden" name="tab" value="{}"><input type="hidden" name="floor" value="{}"><button type="submit" class="sec">☕ Break Room</button></form>
    <form method="POST" action="/app/action"><input type="hidden" name="op" value="agent_action"><input type="hidden" name="campus" value="{}"><input type="hidden" name="agent" value="{}"><input type="hidden" name="action" value="meeting"><input type="hidden" name="tab" value="{}"><input type="hidden" name="floor" value="{}"><button type="submit" class="sec">🤝 Meeting</button></form>
    <form method="POST" action="/app/action"><input type="hidden" name="op" value="agent_action"><input type="hidden" name="campus" value="{}"><input type="hidden" name="agent" value="{}"><input type="hidden" name="action" value="patrol"><input type="hidden" name="tab" value="{}"><input type="hidden" name="floor" value="{}"><button type="submit" class="sec">🛡️ Patrol</button></form>
  </div>
</div>"##,
                html_escape(disp),
                html_escape(&a.role),
                html_escape(&a.room),
                a.enu[0],
                a.enu[1],
                html_escape(job_str),
                meter_html("Energy", a.needs.energy, "#22c55e"),
                meter_html("Focus", a.needs.focus, "#38bdf8"),
                meter_html("Social", a.needs.social, "#a855f7"),
                meter_html("Morale", a.needs.morale, "#f59e0b"),
                html_escape(&selected.id),
                html_escape(&a.agent),
                html_escape(tab),
                html_escape(&params.floor_mode),
                html_escape(&selected.id),
                html_escape(&a.agent),
                html_escape(tab),
                html_escape(&params.floor_mode),
                html_escape(&selected.id),
                html_escape(&a.agent),
                html_escape(tab),
                html_escape(&params.floor_mode),
                html_escape(&selected.id),
                html_escape(&a.agent),
                html_escape(tab),
                html_escape(&params.floor_mode),
            );
        }
        out.push_str("</div></section>\n");
    }

    // 5. Telemetry, Guild Bounties & 2-of-3 Quorum Governance Panel
    if show_gov {
        out.push_str(
            r##"<section class="panel span2">
  <div class="panel-head">
    <h2>🏛️ Guild Bounties, Cluster Telemetry & 2-of-3 Executive Quorum</h2>
    <span class="sub">Triton • Ursula • Sebastian</span>
  </div>
  <div class="grid-cards">"##,
        );
        for prop in reg.quorum_proposals().values() {
            let status = prop.status();
            let st_color = if status.starts_with("APPROVED") {
                "#22c55e"
            } else if status == "REJECTED" {
                "#ef4444"
            } else {
                "#f59e0b"
            };
            let _ = write!(
                out,
                r##"<div class="card">
  <div class="card-top">
    <strong>{}</strong>
    <span class="mood" style="color:{st_color}">{status}</span>
  </div>
  <div class="sub">Reward / Allocation: {} CYAN • Approvals: {}/3</div>
  <div class="controls-row">"##,
                html_escape(&prop.title),
                prop.amount_cyan,
                prop.approvals()
            );
            for voter in ["triton", "ursula", "sebastian"] {
                let voted = prop.votes.get(voter).copied();
                let cls = match voted {
                    Some(true) => "",
                    Some(false) => "danger",
                    None => "sec",
                };
                let badge = match voted {
                    Some(true) => "✓",
                    Some(false) => "✕",
                    None => "○",
                };
                let _ = write!(
                    out,
                    r##"<form method="POST" action="/app/action">
  <input type="hidden" name="op" value="quorum_vote">
  <input type="hidden" name="proposal_id" value="{}">
  <input type="hidden" name="voter" value="{voter}">
  <input type="hidden" name="approve" value="true">
  <input type="hidden" name="campus" value="{}">
  <input type="hidden" name="tab" value="{}">
  <input type="hidden" name="floor" value="{}">
  <button type="submit" class="{cls}">{badge} Vote {voter}</button>
</form>"##,
                    html_escape(&prop.id),
                    html_escape(&selected.id),
                    html_escape(tab),
                    html_escape(&params.floor_mode),
                );
            }
            out.push_str("</div></div>\n");
        }
        out.push_str(r##"<div class="card"><strong>💎 Active Coral Escrow Guild Bounties</strong><table><thead><tr><th>Bounty</th><th>CYAN</th><th>Assignee</th></tr></thead><tbody>"##);
        for b in reg.bounties() {
            let _ = write!(
                out,
                r##"<tr><td>{}</td><td>{}</td><td>{} ({})</td></tr>"##,
                html_escape(&b.title),
                b.reward_cyan,
                html_escape(b.assignee.as_deref().unwrap_or("open")),
                html_escape(&b.status)
            );
        }
        out.push_str("</tbody></table></div></div></section>\n");
    }

    out.push_str("</main>\n");

    // Mobile Bottom Navigation Dock
    let _ = write!(
        out,
        r##"<nav class="mobile-dock" aria-label="Mobile Navigation">
  <a href="{}"><span>🧭</span><span>Home</span></a>
  <a href="{}"><span>🌍</span><span>Globe</span></a>
  <a href="{}"><span>🏗️</span><span>Build</span></a>
  <a href="{}"><span>🧬</span><span>Sims</span></a>
  <a href="{}"><span>☀️</span><span>Sky</span></a>
  <a href="{}"><span>🏛️</span><span>Quorum</span></a>
</nav>
</body>
</html>"##,
        nav_href(&selected.id, "all", &params.floor_mode, params.globe_lon_offset),
        nav_href(&selected.id, "globe", &params.floor_mode, params.globe_lon_offset),
        nav_href(&selected.id, "floor", &params.floor_mode, params.globe_lon_offset),
        nav_href(&selected.id, "agents", &params.floor_mode, params.globe_lon_offset),
        nav_href(&selected.id, "sky", &params.floor_mode, params.globe_lon_offset),
        nav_href(&selected.id, "gov", &params.floor_mode, params.globe_lon_offset),
    );

    out
}

fn meter_html(label: &str, value: u8, color: &str) -> String {
    format!(
        r##"<div class="meter"><span class="lbl">{label}</span><div class="bar-bg"><div class="bar-fill" style="width:{value}%;background:{color}"></div></div><span>{value}</span></div>"##
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn renders_zero_js_command_center_html() {
        let path = std::env::temp_dir().join(format!("fluo-ui-test-{}.jsonl", std::process::id()));
        let _ = std::fs::remove_file(&path);
        let reg = CampusSimRegistry::open(&path).unwrap();
        let html = render_command_center_html(&reg, 1_764_540_000, &ViewParams::default());
        assert!(html.contains("FLUORESCENT V2 COMMAND CENTER"));
        assert!(html.contains("Kuroshio"));
        assert!(html.contains("37rogue"));
        assert!(!html.contains("<script"));
        assert!(!html.contains("onclick="));
        let _ = std::fs::remove_file(path);
    }

    #[test]
    fn public_mode_never_leaks_exact_coordinates() {
        let path = std::env::temp_dir().join(format!("fluo-ui-priv-{}.jsonl", std::process::id()));
        let _ = std::fs::remove_file(&path);
        let reg = CampusSimRegistry::open(&path).unwrap();
        let params = ViewParams {
            public_mode: true,
            ..ViewParams::default()
        };
        let html = render_command_center_html(&reg, 1_764_540_000, &params);
        assert!(!html.contains("29.6197"));
        assert!(html.contains("Sector"));
        let _ = std::fs::remove_file(path);
    }
}
