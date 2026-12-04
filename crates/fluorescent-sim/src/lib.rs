//! Campus Simulation Registry, Build-Mode Catalog, Sims-Style Agent Needs,
//! and 2-of-3 Executive Quorum Governance for Fluorescent V2.

use fluorescent_geodesy::{LocationDisclosurePolicy, Wgs84GeoCoord};
use fluorescent_sky::CampusSkySnapshot;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fs::{self, OpenOptions};
use std::io::{self, BufRead, Write};
use std::path::{Path, PathBuf};

/// Local tangent frame spatial bound around a campus ECEF anchor (meters).
pub const LOCAL_GAME_FIELD_RADIUS_M: f64 = 500.0;

/// Catalog of buildable campus structures and workstations.
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum BuildableKind {
    CommandDesk,
    RevolverRack,
    RadioBooth,
    GpuForge,
    Watchtower,
    HolodeckArch,
    BreakSofa,
    QuorumTable,
}

impl BuildableKind {
    pub const ALL: [BuildableKind; 8] = [
        Self::CommandDesk,
        Self::RevolverRack,
        Self::RadioBooth,
        Self::GpuForge,
        Self::Watchtower,
        Self::HolodeckArch,
        Self::BreakSofa,
        Self::QuorumTable,
    ];

    pub const fn slug(&self) -> &'static str {
        match self {
            Self::CommandDesk => "command_desk",
            Self::RevolverRack => "revolver_rack",
            Self::RadioBooth => "radio_booth",
            Self::GpuForge => "gpu_forge",
            Self::Watchtower => "watchtower",
            Self::HolodeckArch => "holodeck_arch",
            Self::BreakSofa => "break_sofa",
            Self::QuorumTable => "quorum_table",
        }
    }

    pub const fn default_label(&self) -> &'static str {
        match self {
            Self::CommandDesk => "Command Desk",
            Self::RevolverRack => "AI Revolver Rack",
            Self::RadioBooth => "Siren Radio Booth",
            Self::GpuForge => "GPU Bake Forge",
            Self::Watchtower => "Watchtower Node",
            Self::HolodeckArch => "Holodeck Archway",
            Self::BreakSofa => "Break Room Sofa",
            Self::QuorumTable => "2-of-3 Quorum Table",
        }
    }

    pub const fn icon(&self) -> &'static str {
        match self {
            Self::CommandDesk => "🖥️",
            Self::RevolverRack => "⚡",
            Self::RadioBooth => "📻",
            Self::GpuForge => "🔥",
            Self::Watchtower => "🛡️",
            Self::HolodeckArch => "🌀",
            Self::BreakSofa => "☕",
            Self::QuorumTable => "🏛️",
        }
    }

    pub const fn footprint_m(&self) -> [f64; 2] {
        match self {
            Self::CommandDesk => [2.4, 1.2],
            Self::RevolverRack => [1.4, 1.4],
            Self::RadioBooth => [3.2, 2.8],
            Self::GpuForge => [2.6, 2.0],
            Self::Watchtower => [2.2, 2.2],
            Self::HolodeckArch => [4.0, 2.0],
            Self::BreakSofa => [2.8, 1.4],
            Self::QuorumTable => [3.6, 2.4],
        }
    }

    pub fn from_slug(slug: &str) -> Option<Self> {
        Self::ALL.iter().copied().find(|k| k.slug() == slug)
    }
}

/// Sims-style need meters (0–100) for campus agents.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct AgentNeeds {
    pub energy: u8,
    pub focus: u8,
    pub social: u8,
    pub morale: u8,
}

impl Default for AgentNeeds {
    fn default() -> Self {
        Self {
            energy: 80,
            focus: 75,
            social: 70,
            morale: 82,
        }
    }
}

fn clamp_need(val: i16) -> u8 {
    val.clamp(0, 100) as u8
}

impl AgentNeeds {
    /// Derives the overall agent mood state from the four need bars.
    pub fn mood(&self) -> &'static str {
        let min_need = self.energy.min(self.focus).min(self.social).min(self.morale);
        let avg = (self.energy as u16 + self.focus as u16 + self.social as u16 + self.morale as u16) / 4;
        if self.energy < 25 || min_need < 20 {
            "Burnout Risk"
        } else if self.energy < 45 {
            "Tired"
        } else if avg >= 82 && min_need >= 65 {
            "Thriving"
        } else if self.focus >= 75 {
            "Focused"
        } else {
            "Steady"
        }
    }

    /// Updates needs when an agent executes a campus action (`work`, `rest`, `meeting`, `patrol`).
    pub fn apply_action(&mut self, action: &str) {
        match action {
            "work" => {
                self.energy = clamp_need(self.energy as i16 - 10);
                self.social = clamp_need(self.social as i16 - 5);
                self.focus = clamp_need(self.focus as i16 + 10);
            }
            "rest" => {
                self.energy = clamp_need(self.energy as i16 + 25);
                self.social = clamp_need(self.social as i16 + 15);
                self.morale = clamp_need(self.morale as i16 + 10);
            }
            "meeting" => {
                self.focus = clamp_need(self.focus as i16 + 15);
                self.social = clamp_need(self.social as i16 + 20);
                self.morale = clamp_need(self.morale as i16 + 10);
            }
            "patrol" => {
                self.energy = clamp_need(self.energy as i16 - 8);
                self.morale = clamp_need(self.morale as i16 + 15);
                self.focus = clamp_need(self.focus as i16 + 10);
            }
            _ => {}
        }
    }

    /// Packs the four 0..=100 meters into a compact 32-bit word (`E<<24 | F<<16 | S<<8 | M`) for FFI/WASM.
    pub fn pack_u32(&self) -> u32 {
        ((self.energy as u32) << 24)
            | ((self.focus as u32) << 16)
            | ((self.social as u32) << 8)
            | (self.morale as u32)
    }
}

/// Physical object placed in a campus's East/North/Up local tangent frame.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct CampusObject {
    pub id: String,
    pub kind: String,
    #[serde(default)]
    pub label: String,
    /// East/North/Up meters in the campus local tangent frame.
    pub enu: [f64; 3],
    pub yaw_degrees: f64,
}

/// Agent stationed inside a campus with local coordinates, assigned job, and Sims needs.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct AgentPlacement {
    pub agent: String,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub role: String,
    #[serde(default)]
    pub room: String,
    pub enu: [f64; 3],
    pub job: Option<String>,
    #[serde(default)]
    pub needs: AgentNeeds,
}

/// Executive 2-of-3 quorum proposal across Triton, Ursula, and Sebastian.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct QuorumProposal {
    pub id: String,
    pub title: String,
    pub category: String,
    pub amount_cyan: u64,
    #[serde(default)]
    pub votes: BTreeMap<String, bool>,
}

impl QuorumProposal {
    pub fn approvals(&self) -> usize {
        self.votes.values().filter(|&&v| v).count()
    }

    pub fn rejections(&self) -> usize {
        self.votes.values().filter(|&&v| !v).count()
    }

    pub fn status(&self) -> &'static str {
        if self.approvals() >= 2 {
            "APPROVED (2-of-3 Quorum)"
        } else if self.rejections() >= 2 {
            "REJECTED"
        } else {
            "PENDING QUORUM"
        }
    }
}

/// Active Coral Escrow Guild Bounty tied to a campus or sector.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct GuildBounty {
    pub id: String,
    pub title: String,
    pub reward_cyan: u64,
    pub campus_id: String,
    pub assignee: Option<String>,
    pub status: String,
}

/// A real-world WGS84/ECEF anchored campus container.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Campus {
    pub id: String,
    pub name: String,
    pub anchor: Wgs84GeoCoord,
    #[serde(default)]
    pub disclosure: LocationDisclosurePolicy,
    #[serde(default)]
    pub objects: BTreeMap<String, CampusObject>,
    #[serde(default)]
    pub agents: BTreeMap<String, AgentPlacement>,
}

/// Write-ahead log mutations supported by `CampusSimRegistry`.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(tag = "op", rename_all = "snake_case")]
pub enum CampusEvent {
    Upsert {
        id: String,
        name: String,
        anchor: Wgs84GeoCoord,
        disclosure: LocationDisclosurePolicy,
    },
    PlaceObject {
        campus: String,
        object: CampusObject,
    },
    RemoveObject {
        campus: String,
        id: String,
    },
    PlaceAgent {
        campus: String,
        placement: AgentPlacement,
    },
    AgentAction {
        campus: String,
        agent: String,
        action: String,
        job: Option<String>,
    },
    QuorumVote {
        proposal_id: String,
        #[serde(default)]
        title: Option<String>,
        #[serde(default)]
        amount_cyan: Option<u64>,
        voter: String,
        approve: bool,
    },
}

fn valid_id(id: &str) -> bool {
    !id.is_empty()
        && id.len() <= 64
        && id
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
}

fn valid_enu(enu: &[f64; 3]) -> bool {
    enu.iter()
        .all(|v| v.is_finite() && v.abs() <= LOCAL_GAME_FIELD_RADIUS_M)
}

/// Durable JSONL-backed registry managing campuses, objects, Sims agent needs,
/// active guild bounties, and 2-of-3 quorum proposals.
#[derive(Default)]
pub struct CampusSimRegistry {
    campuses: BTreeMap<String, Campus>,
    quorum_proposals: BTreeMap<String, QuorumProposal>,
    bounties: Vec<GuildBounty>,
    wal: Option<PathBuf>,
}

impl CampusSimRegistry {
    /// Opens or initializes the JSONL WAL at `path`. When empty, seeds the three core
    /// Kuroshio campuses, starter buildings/furniture, Sims agents, bounties, and quorum items.
    pub fn open(path: &Path) -> io::Result<Self> {
        let mut reg = Self {
            campuses: BTreeMap::new(),
            quorum_proposals: BTreeMap::new(),
            bounties: Self::default_bounties(),
            wal: None,
        };
        if let Ok(file) = fs::File::open(path) {
            for line in io::BufReader::new(file).lines() {
                let line = line?;
                if let Ok(event) = serde_json::from_str::<CampusEvent>(&line) {
                    let _ = reg.apply_event(event);
                }
            }
        }
        reg.wal = Some(path.to_path_buf());
        if reg.campuses.is_empty() {
            reg.seed_defaults()?;
        }
        reg.ensure_levi_main_agent()?;
        if reg.quorum_proposals.is_empty() {
            reg.seed_default_quorum()?;
        }
        Ok(reg)
    }

    fn ensure_levi_main_agent(&mut self) -> io::Result<()> {
        for (campus_id, legacy_names, canonical_name) in [
            (
                "kuroshio-fortress",
                ["Kuroshio Fortress • 77034", "Kuroshio Fortress"],
                "Kuroshio",
            ),
            (
                "olympus-sky-castle",
                ["Olympus Sky Castle • Main Campus", "Olympus Sky Castle"],
                "37rogue",
            ),
        ] {
            let rename_target = self.campuses.get(campus_id).and_then(|c| {
                legacy_names
                    .contains(&c.name.as_str())
                    .then_some((c.anchor, c.disclosure))
            });
            if let Some((anchor, disclosure)) = rename_target {
                self.apply(CampusEvent::Upsert {
                    id: campus_id.into(),
                    name: canonical_name.into(),
                    anchor,
                    disclosure,
                })?;
            }
        }
        for (campus_id, room, enu) in [
            (
                "kuroshio-fortress",
                "Command Bridge & Southeast Garage",
                [-2.5, 3.5, 0.0],
            ),
            ("olympus-sky-castle", "Olympus Bridge", [0.0, 4.2, 0.0]),
        ] {
            let needs_levi = self
                .campuses
                .get(campus_id)
                .map(|c| !c.agents.contains_key("levi"))
                .unwrap_or(false);
            if needs_levi {
                self.apply(CampusEvent::PlaceAgent {
                    campus: campus_id.into(),
                    placement: AgentPlacement {
                        agent: "levi".into(),
                        name: "Levi ★".into(),
                        role: "Main Agent • Sovereign Lead Orchestrator & Carousel Head".into(),
                        room: room.into(),
                        enu,
                        job: Some(
                            "Lead Main Agent: orchestrating One-Goal splits, 5 LoRA Heads & AI Brain"
                                .to_string(),
                        ),
                        needs: AgentNeeds {
                            energy: 96,
                            focus: 98,
                            social: 90,
                            morale: 96,
                        },
                    },
                })?;
            }
        }
        if let Some(fortress) = self.campuses.get("kuroshio-fortress") {
            if !fortress.objects.contains_key("obj_levi_command") {
                self.apply(CampusEvent::PlaceObject {
                    campus: "kuroshio-fortress".into(),
                    object: CampusObject {
                        id: "obj_levi_command".into(),
                        kind: "command_desk".into(),
                        label: "Levi ★ Main Agent Command Nexus".into(),
                        enu: [-2.5, 4.2, 0.0],
                        yaw_degrees: 180.0,
                    },
                })?;
            }
        }
        Ok(())
    }

    fn default_bounties() -> Vec<GuildBounty> {
        vec![
            GuildBounty {
                id: "bounty_sky_ephemeris".into(),
                title: "Verify real-time solar/planetary sky shader telemetry".into(),
                reward_cyan: 250,
                campus_id: "kuroshio-fortress".into(),
                assignee: Some("triton".into()),
                status: "Active".into(),
            },
            GuildBounty {
                id: "bounty_siren_failover".into(),
                title: "Sustained 24/7 Seven Daughters radio handover drill".into(),
                reward_cyan: 180,
                campus_id: "kuroshio-fortress".into(),
                assignee: Some("sebastian".into()),
                status: "Active".into(),
            },
            GuildBounty {
                id: "bounty_sbir_evidence".into(),
                title: "Package NIST SP 800-171 CMMC L2 airgap evidence bundle".into(),
                reward_cyan: 420,
                campus_id: "olympus-sky-castle".into(),
                assignee: Some("ursula".into()),
                status: "In Review".into(),
            },
        ]
    }

    fn seed_defaults(&mut self) -> io::Result<()> {
        // 1. Kuroshio Fortress HQ (ZIP 77034 sector; refined inside owner vault)
        self.apply(CampusEvent::Upsert {
            id: "kuroshio-fortress".into(),
            name: "Kuroshio".into(),
            anchor: Wgs84GeoCoord::new(29.6197, -95.2066, 10.0),
            disclosure: LocationDisclosurePolicy::Sector,
        })?;
        // 2. 37rogue Main Campus (Downtown Houston apex)
        self.apply(CampusEvent::Upsert {
            id: "olympus-sky-castle".into(),
            name: "37rogue".into(),
            anchor: Wgs84GeoCoord::new(29.7604, -95.3698, 1200.0),
            disclosure: LocationDisclosurePolicy::Sector,
        })?;

        let starter_objects = [
            ("obj_levi_command", "command_desk", "Levi ★ Main Agent Command Nexus", [-2.5, 4.2, 0.0], 180.0),
            ("obj_triton_desk", "command_desk", "Triton War Desk", [0.0, 4.0, 0.0], 180.0),
            ("obj_revolver_rack", "revolver_rack", "AI Revolver Rack :8084", [-6.0, 2.0, 0.0], 90.0),
            ("obj_siren_booth", "radio_booth", "Siren Broadcast Booth :8082", [-8.0, -5.0, 0.0], 0.0),
            ("obj_ursula_forge", "gpu_forge", "Ursula Xeon/Xe Forge", [7.5, 3.0, 0.0], 270.0),
            ("obj_quorum_table", "quorum_table", "Executive 2-of-3 Table", [0.0, -3.5, 0.0], 0.0),
            ("obj_break_sofa", "break_sofa", "Lounge & Recovery Pod", [6.0, -7.0, 0.0], 180.0),
        ];
        for (id, kind, label, enu, yaw) in starter_objects {
            self.apply(CampusEvent::PlaceObject {
                campus: "kuroshio-fortress".into(),
                object: CampusObject {
                    id: id.into(),
                    kind: kind.into(),
                    label: label.into(),
                    enu,
                    yaw_degrees: yaw,
                },
            })?;
        }

        let sky_castle_objects = [
            ("obj_sky_throne", "command_desk", "Olympus Throne Command Desk", [0.0, 5.0, 0.0], 180.0),
            ("obj_sky_quorum", "quorum_table", "Olympus 2-of-3 Quorum Table", [0.0, -2.0, 0.0], 0.0),
            ("obj_sky_watchtower", "watchtower", "Sky Castle Watchtower Node", [-7.0, 4.0, 0.0], 45.0),
            ("obj_sky_holodeck", "holodeck_arch", "Celestial Holodeck Archway", [7.0, 4.0, 0.0], 270.0),
        ];
        for (id, kind, label, enu, yaw) in sky_castle_objects {
            self.apply(CampusEvent::PlaceObject {
                campus: "olympus-sky-castle".into(),
                object: CampusObject {
                    id: id.into(),
                    kind: kind.into(),
                    label: label.into(),
                    enu,
                    yaw_degrees: yaw,
                },
            })?;
        }

        let starter_agents = [
            (
                "levi",
                "Levi ★",
                "Main Agent • Sovereign Lead Orchestrator & Carousel Head",
                "Command Bridge & Southeast Garage",
                [-2.5, 3.5, 0.0],
                Some("Lead Main Agent: orchestrating One-Goal splits, 5 LoRA Heads & AI Brain".to_string()),
                AgentNeeds { energy: 96, focus: 98, social: 90, morale: 96 },
            ),
            (
                "triton",
                "Triton",
                "Chief Strategist & Risk",
                "War Room",
                [0.0, 2.2, 0.0],
                Some("Monitoring OpenRaft quorum & treasury".to_string()),
                AgentNeeds { energy: 86, focus: 92, social: 74, morale: 88 },
            ),
            (
                "ursula",
                "Ursula",
                "COO & Ecosystem Lead",
                "East Wing",
                [7.5, 1.2, 0.0],
                Some("Packaging Fluorescent V2 SDK grant kit".to_string()),
                AgentNeeds { energy: 80, focus: 88, social: 84, morale: 86 },
            ),
            (
                "sebastian",
                "Sebastian",
                "CTO & Edge Sentinel",
                "West Wing",
                [-7.8, -3.2, 0.0],
                Some("Broadcast stream health & Pi telemetry".to_string()),
                AgentNeeds { energy: 72, focus: 85, social: 78, morale: 81 },
            ),
            (
                "scuttle",
                "Scuttle",
                "Head Overseer & Tyler Gate",
                "Watchtower",
                [-3.5, -8.0, 0.0],
                Some("Guarding 33% token reserve & watchdog".to_string()),
                AgentNeeds { energy: 90, focus: 94, social: 66, morale: 84 },
            ),
            (
                "siren",
                "Maia (Seven Daughters)",
                "24/7 Radio Broadcaster",
                "Siren Stage",
                [-8.0, -6.4, 0.0],
                Some("Streaming 432 Hz Dawn Oceanic mix".to_string()),
                AgentNeeds { energy: 84, focus: 79, social: 95, morale: 92 },
            ),
            (
                "kael",
                "Kael",
                "Tactical Pathfinder",
                "Holodeck Bay",
                [4.0, -5.5, 0.0],
                Some("Validating WGS84 ENU terrain colliders".to_string()),
                AgentNeeds { energy: 68, focus: 76, social: 72, morale: 79 },
            ),
        ];
        for (agent, name, role, room, enu, job, needs) in starter_agents {
            self.apply(CampusEvent::PlaceAgent {
                campus: "kuroshio-fortress".into(),
                placement: AgentPlacement {
                    agent: agent.into(),
                    name: name.into(),
                    role: role.into(),
                    room: room.into(),
                    enu,
                    job,
                    needs,
                },
            })?;
        }

        let olympus_supervisors = [
            (
                "levi",
                "Levi ★",
                "Main Agent • Sovereign Lead Orchestrator",
                "Olympus Bridge",
                [0.0, 4.2, 0.0],
                Some("Coordinating Kuroshio (77034) & 37rogue Main Campus".to_string()),
                AgentNeeds { energy: 96, focus: 98, social: 90, morale: 96 },
            ),
            (
                "scuttle",
                "Scuttle ⚜️",
                "Olympus Root Overseer & Tyler Gate",
                "Sky Castle Throne",
                [0.0, 3.0, 0.0],
                Some("Orchestrating 37rogue & Kuroshio link".to_string()),
                AgentNeeds { energy: 92, focus: 95, social: 72, morale: 89 },
            ),
            (
                "triton",
                "Triton",
                "Apex Treasury & Quorum",
                "Olympus Council",
                [-2.5, -1.5, 0.0],
                Some("Auditing Token-2022 treasury & 2-of-3 quorum".to_string()),
                AgentNeeds { energy: 88, focus: 91, social: 76, morale: 87 },
            ),
            (
                "ursula",
                "Ursula",
                "COO & Grant Programs",
                "East Sky Gallery",
                [5.5, 1.5, 0.0],
                Some("Managing corporate & SBIR campus agreements".to_string()),
                AgentNeeds { energy: 82, focus: 89, social: 85, morale: 86 },
            ),
            (
                "sebastian",
                "Sebastian",
                "CTO & Orbital Uplink",
                "West Sky Tower",
                [-5.5, 1.5, 0.0],
                Some("Sustaining Siren Radio & orbital radar relay".to_string()),
                AgentNeeds { energy: 77, focus: 86, social: 82, morale: 84 },
            ),
        ];
        for (agent, name, role, room, enu, job, needs) in olympus_supervisors {
            self.apply(CampusEvent::PlaceAgent {
                campus: "olympus-sky-castle".into(),
                placement: AgentPlacement {
                    agent: agent.into(),
                    name: name.into(),
                    role: role.into(),
                    room: room.into(),
                    enu,
                    job,
                    needs,
                },
            })?;
        }

        Ok(())
    }

    fn seed_default_quorum(&mut self) -> io::Result<()> {
        self.apply(CampusEvent::QuorumVote {
            proposal_id: "prop_fluorescent_grants".into(),
            title: Some("Publish Fluorescent V2 Open-Source SDK & Grant Kit".into()),
            amount_cyan: Some(500),
            voter: "triton".into(),
            approve: true,
        })?;
        self.apply(CampusEvent::QuorumVote {
            proposal_id: "prop_revolver_failover".into(),
            title: Some("Allocate 33% Emergency Reserve for Nightly Audit".into()),
            amount_cyan: Some(250),
            voter: "ursula".into(),
            approve: true,
        })?;
        Ok(())
    }

    /// Validates, applies, and durably appends `event` to the JSONL WAL.
    pub fn apply(&mut self, event: CampusEvent) -> io::Result<()> {
        self.apply_event(event.clone())
            .map_err(|e| io::Error::new(io::ErrorKind::InvalidInput, e))?;
        if let Some(path) = &self.wal {
            if let Some(dir) = path.parent() {
                fs::create_dir_all(dir)?;
            }
            let mut f = OpenOptions::new().create(true).append(true).open(path)?;
            writeln!(f, "{}", serde_json::to_string(&event)?)?;
            f.sync_data()?;
        }
        Ok(())
    }

    fn apply_event(&mut self, event: CampusEvent) -> Result<(), &'static str> {
        match event {
            CampusEvent::Upsert {
                id,
                name,
                anchor,
                disclosure,
            } => {
                if !valid_id(&id) || name.trim().is_empty() || name.len() > 120 {
                    return Err("invalid_campus");
                }
                if !anchor.is_valid() {
                    return Err("invalid_anchor");
                }
                let entry = self.campuses.entry(id.clone()).or_insert_with(|| Campus {
                    id,
                    name: name.clone(),
                    anchor,
                    disclosure,
                    objects: BTreeMap::new(),
                    agents: BTreeMap::new(),
                });
                entry.name = name;
                entry.anchor = anchor;
                entry.disclosure = disclosure;
            }
            CampusEvent::PlaceObject { campus, mut object } => {
                if !valid_id(&object.id)
                    || !valid_id(&object.kind)
                    || !valid_enu(&object.enu)
                    || !object.yaw_degrees.is_finite()
                {
                    return Err("invalid_object");
                }
                if object.label.trim().is_empty() {
                    object.label = BuildableKind::from_slug(&object.kind)
                        .map(|k| k.default_label().to_string())
                        .unwrap_or_else(|| object.kind.clone());
                }
                self.campuses
                    .get_mut(&campus)
                    .ok_or("unknown_campus")?
                    .objects
                    .insert(object.id.clone(), object);
            }
            CampusEvent::RemoveObject { campus, id } => {
                self.campuses
                    .get_mut(&campus)
                    .ok_or("unknown_campus")?
                    .objects
                    .remove(&id)
                    .ok_or("unknown_object")?;
            }
            CampusEvent::PlaceAgent {
                campus,
                mut placement,
            } => {
                if !valid_id(&placement.agent) || !valid_enu(&placement.enu) {
                    return Err("invalid_agent");
                }
                if placement.job.as_ref().is_some_and(|j| j.len() > 200) {
                    return Err("invalid_job");
                }
                if placement.name.trim().is_empty() {
                    placement.name = placement.agent.clone();
                }
                if placement.role.trim().is_empty() {
                    placement.role = "Campus Operator".into();
                }
                if placement.room.trim().is_empty() {
                    placement.room = "Command Floor".into();
                }
                self.campuses
                    .get_mut(&campus)
                    .ok_or("unknown_campus")?
                    .agents
                    .insert(placement.agent.clone(), placement);
            }
            CampusEvent::AgentAction {
                campus,
                agent,
                action,
                job,
            } => {
                if !valid_id(&agent) || !matches!(action.as_str(), "work" | "rest" | "meeting" | "patrol") {
                    return Err("invalid_agent_action");
                }
                if job.as_ref().is_some_and(|j| j.len() > 200) {
                    return Err("invalid_job");
                }
                let entry = self
                    .campuses
                    .get_mut(&campus)
                    .ok_or("unknown_campus")?
                    .agents
                    .get_mut(&agent)
                    .ok_or("unknown_agent")?;
                entry.needs.apply_action(&action);
                match action.as_str() {
                    "rest" => {
                        entry.enu = [6.0, -6.5, 0.0];
                        entry.room = "Break Room".into();
                        if job.is_none() {
                            entry.job = Some("Recovering in Break Room".into());
                        }
                    }
                    "meeting" => {
                        entry.enu = [0.0, -3.0, 0.0];
                        entry.room = "Executive Quorum".into();
                        if job.is_none() {
                            entry.job = Some("Boardroom quorum sync".into());
                        }
                    }
                    "patrol" => {
                        entry.enu = [-2.0, -9.0, 0.0];
                        entry.room = "Perimeter Sector".into();
                        if job.is_none() {
                            entry.job = Some("Patrolling fortress sector".into());
                        }
                    }
                    "work" => {
                        if let Some(j) = job {
                            if !j.trim().is_empty() {
                                entry.job = Some(j);
                            }
                        }
                    }
                    _ => {}
                }
            }
            CampusEvent::QuorumVote {
                proposal_id,
                title,
                amount_cyan,
                voter,
                approve,
            } => {
                if !valid_id(&proposal_id) || !matches!(voter.as_str(), "triton" | "ursula" | "sebastian") {
                    return Err("invalid_quorum_vote");
                }
                let prop = self
                    .quorum_proposals
                    .entry(proposal_id.clone())
                    .or_insert_with(|| QuorumProposal {
                        id: proposal_id,
                        title: title
                            .clone()
                            .filter(|t| !t.trim().is_empty())
                            .unwrap_or_else(|| "Executive Directive Proposal".into()),
                        category: "2-of-3 Quorum".into(),
                        amount_cyan: amount_cyan.unwrap_or(100),
                        votes: BTreeMap::new(),
                    });
                if let Some(t) = title {
                    if !t.trim().is_empty() && t.len() <= 140 {
                        prop.title = t;
                    }
                }
                if let Some(amt) = amount_cyan {
                    prop.amount_cyan = amt;
                }
                prop.votes.insert(voter, approve);
            }
        }
        Ok(())
    }

    pub fn campuses(&self) -> &BTreeMap<String, Campus> {
        &self.campuses
    }

    pub fn quorum_proposals(&self) -> &BTreeMap<String, QuorumProposal> {
        &self.quorum_proposals
    }

    pub fn bounties(&self) -> &[GuildBounty] {
        &self.bounties
    }

    /// Returns visible agents for `campus_id` under node ownership policy.
    /// Verified node owners (`is_node_owner == true`) receive the full campus roster with
    /// `primary_agent_id` (Levi ★) ordered first; non-owners start with only 1 agent.
    pub fn visible_agents_for_tier<'a>(
        &'a self,
        campus_id: &str,
        is_node_owner: bool,
        primary_agent_id: &str,
    ) -> Vec<&'a AgentPlacement> {
        let Some(campus) = self.campuses.get(campus_id) else {
            return Vec::new();
        };
        let mut ordered = Vec::with_capacity(campus.agents.len());
        if let Some(primary) = campus.agents.get(primary_agent_id) {
            ordered.push(primary);
        }
        for (id, placement) in &campus.agents {
            if id != primary_agent_id {
                ordered.push(placement);
            }
        }
        if !is_node_owner {
            ordered.truncate(1);
        }
        ordered
    }

    /// Owner view: array of all campuses with full `f64` ECEF origin, Sims needs, and real-time sky ephemeris.
    pub fn owner_view(&self, unix_secs: u64) -> serde_json::Value {
        serde_json::Value::Array(
            self.campuses
                .values()
                .map(|c| {
                    let mut v = serde_json::to_value(c).unwrap_or_default();
                    v["anchor_ecef"] = serde_json::json!(c.anchor.to_ecef());
                    v["sky"] = serde_json::json!(CampusSkySnapshot::compute(unix_secs, c.anchor));
                    v
                })
                .collect(),
        )
    }

    /// Aggregated Sims agent needs, moods, guild bounties, and 2-of-3 quorum proposals.
    pub fn needs_and_governance_view(&self, unix_secs: u64) -> serde_json::Value {
        let mut agent_rows = Vec::new();
        for c in self.campuses.values() {
            for a in c.agents.values() {
                agent_rows.push(serde_json::json!({
                    "campus_id": c.id,
                    "campus_name": c.name,
                    "agent": a.agent,
                    "name": a.name,
                    "role": a.role,
                    "room": a.room,
                    "enu": a.enu,
                    "job": a.job,
                    "needs": a.needs,
                    "mood": a.needs.mood(),
                }));
            }
        }
        let quorum: Vec<_> = self
            .quorum_proposals
            .values()
            .map(|p| {
                serde_json::json!({
                    "id": p.id,
                    "title": p.title,
                    "category": p.category,
                    "amount_cyan": p.amount_cyan,
                    "votes": p.votes,
                    "approvals": p.approvals(),
                    "rejections": p.rejections(),
                    "status": p.status(),
                })
            })
            .collect();
        serde_json::json!({
            "timestamp": unix_secs,
            "agents": agent_rows,
            "bounties": self.bounties,
            "quorum_proposals": quorum,
        })
    }

    /// Public view: strictly filters campus coordinates via `LocationDisclosurePolicy`.
    pub fn public_view(&self, unix_secs: u64) -> serde_json::Value {
        serde_json::Value::Array(
            self.campuses
                .values()
                .map(|c| {
                    let sector_coord = c.disclosure.filter(&c.anchor).map(|[lat, lon]| {
                        Wgs84GeoCoord::new(lat, lon, 0.0)
                    });
                    let sky_summary = sector_coord.map(|sec| {
                        let s = CampusSkySnapshot::compute(unix_secs, sec);
                        serde_json::json!({
                            "lighting": s.lighting_preset.label(),
                            "solar_altitude_deg": s.sun.altitude_deg,
                            "lunar_phase": s.lunar_phase_name,
                            "cloud_wind_speed_mps": s.cloud_wind_speed_mps,
                        })
                    });
                    serde_json::json!({
                        "id": c.id,
                        "name": c.name,
                        "sector": c.disclosure.filter(&c.anchor),
                        "sector_label": c.disclosure.sector_label(&c.anchor),
                        "agents": c.agents.len(),
                        "objects": c.objects.len(),
                        "sky_summary": sky_summary,
                    })
                })
                .collect(),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tmp(name: &str) -> PathBuf {
        let p = std::env::temp_dir().join(format!("fluo-sim-{name}-{}.jsonl", std::process::id()));
        let _ = fs::remove_file(&p);
        p
    }

    #[test]
    fn seeds_campuses_and_replays_wal() {
        let path = tmp("replay");
        {
            let mut reg = CampusSimRegistry::open(&path).unwrap();
            assert_eq!(reg.campuses().len(), 2);
            assert!(reg.campuses().contains_key("olympus-sky-castle"));
            reg.apply(CampusEvent::PlaceObject {
                campus: "kuroshio-fortress".into(),
                object: CampusObject {
                    id: "desk-test-1".into(),
                    kind: "command_desk".into(),
                    label: "Forward Command Desk".into(),
                    enu: [1.0, 2.0, 0.0],
                    yaw_degrees: 90.0,
                },
            })
            .unwrap();
        }
        let reg = CampusSimRegistry::open(&path).unwrap();
        assert!(reg.campuses()["kuroshio-fortress"]
            .objects
            .contains_key("desk-test-1"));
        let _ = fs::remove_file(path);
    }

    #[test]
    fn enforces_500m_local_game_field_cap() {
        let path = tmp("bounds");
        let mut reg = CampusSimRegistry::open(&path).unwrap();
        let out_of_bounds = CampusEvent::PlaceObject {
            campus: "kuroshio-fortress".into(),
            object: CampusObject {
                id: "too-far".into(),
                kind: "watchtower".into(),
                label: "Too Far".into(),
                enu: [9999.0, 0.0, 0.0],
                yaw_degrees: 0.0,
            },
        };
        assert!(reg.apply(out_of_bounds).is_err());
        assert!(reg
            .apply(CampusEvent::RemoveObject {
                campus: "unknown".into(),
                id: "x".into()
            })
            .is_err());
        let _ = fs::remove_file(path);
    }

    #[test]
    fn public_view_hides_precise_anchor() {
        let path = tmp("public");
        let reg = CampusSimRegistry::open(&path).unwrap();
        let text = reg.public_view(1_764_540_000).to_string();
        assert!(!text.contains("29.6197"));
        assert!(!text.contains("anchor"));
        assert!(text.contains("29.6"));
        let _ = fs::remove_file(path);
    }

    #[test]
    fn sims_needs_and_two_of_three_quorum_work() {
        let path = tmp("sims-quorum");
        let mut reg = CampusSimRegistry::open(&path).unwrap();
        let before = reg.campuses()["kuroshio-fortress"].agents["triton"]
            .needs
            .clone();

        reg.apply(CampusEvent::AgentAction {
            campus: "kuroshio-fortress".into(),
            agent: "triton".into(),
            action: "work".into(),
            job: Some("Run NIST audit".into()),
        })
        .unwrap();
        let after_work_energy = {
            let after_work = &reg.campuses()["kuroshio-fortress"].agents["triton"];
            assert_eq!(after_work.needs.energy, before.energy.saturating_sub(10));
            assert_eq!(after_work.job.as_deref(), Some("Run NIST audit"));
            after_work.needs.energy
        };

        reg.apply(CampusEvent::AgentAction {
            campus: "kuroshio-fortress".into(),
            agent: "triton".into(),
            action: "rest".into(),
            job: None,
        })
        .unwrap();
        let after_rest = &reg.campuses()["kuroshio-fortress"].agents["triton"];
        assert!(after_rest.needs.energy > after_work_energy);

        reg.apply(CampusEvent::QuorumVote {
            proposal_id: "prop_fluorescent_grants".into(),
            title: None,
            amount_cyan: None,
            voter: "ursula".into(),
            approve: true,
        })
        .unwrap();
        assert_eq!(
            reg.quorum_proposals()["prop_fluorescent_grants"].status(),
            "APPROVED (2-of-3 Quorum)"
        );
        let _ = fs::remove_file(path);
    }

    #[test]
    fn non_owner_starts_with_single_agent_while_node_owner_gets_full_roster() {
        let path = tmp("owner-tier");
        let reg = CampusSimRegistry::open(&path).unwrap();

        let owner_fortress = reg.visible_agents_for_tier("kuroshio-fortress", true, "levi");
        assert!(owner_fortress.len() > 1);
        assert_eq!(owner_fortress[0].agent, "levi");

        let owner_olympus = reg.visible_agents_for_tier("olympus-sky-castle", true, "levi");
        assert!(owner_olympus.len() > 1);
        assert_eq!(owner_olympus[0].agent, "levi");

        let starter_fortress = reg.visible_agents_for_tier("kuroshio-fortress", false, "levi");
        assert_eq!(starter_fortress.len(), 1);
        assert_eq!(starter_fortress[0].agent, "levi");

        let starter_olympus = reg.visible_agents_for_tier("olympus-sky-castle", false, "levi");
        assert_eq!(starter_olympus.len(), 1);
        assert_eq!(starter_olympus[0].agent, "levi");

        let _ = fs::remove_file(path);
    }
}
