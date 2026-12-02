//! Native Android Office shell sharing the Fluorescent campus model.
use eframe::egui;
use fluorescent_sdk::{
    sim::{CampusEvent, CampusSimRegistry},
    sky::CampusSkySnapshot,
};
use std::{
    path::Path,
    time::{SystemTime, UNIX_EPOCH},
};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Screen {
    Campuses,
    Agents,
    Sky,
    Governance,
    Services,
}

pub struct OfficeApp {
    registry: CampusSimRegistry,
    campus_id: String,
    screen: Screen,
    status: String,
}

impl OfficeApp {
    pub fn open(path: &Path) -> std::io::Result<Self> {
        let registry = CampusSimRegistry::open(path)?;
        let campus_id = registry
            .campuses()
            .keys()
            .next()
            .cloned()
            .unwrap_or_default();
        Ok(Self {
            registry,
            campus_id,
            screen: Screen::Campuses,
            status: String::new(),
        })
    }

    fn campus(&self) -> Option<&fluorescent_sdk::sim::Campus> {
        self.registry.campuses().get(&self.campus_id)
    }

    fn dispatch_agent(&mut self, agent: &str, action: &str) -> std::io::Result<()> {
        self.registry.apply(CampusEvent::AgentAction {
            campus: self.campus_id.clone(),
            agent: agent.to_owned(),
            action: action.to_owned(),
            job: None,
        })
    }

    fn show_content(&mut self, ui: &mut egui::Ui) {
        let Some(campus) = self.campus().cloned() else {
            ui.label("No campus is available.");
            return;
        };
        match self.screen {
            Screen::Campuses => {
                ui.heading(&campus.name);
                ui.label("Fluorescent local campus data");
                ui.label(format!(
                    "{} objects · {} agents",
                    campus.objects.len(),
                    campus.agents.len()
                ));
                ui.separator();
                for object in campus.objects.values() {
                    ui.label(format!("{} · {}", object.kind, object.label));
                }
            }
            Screen::Agents => {
                ui.heading("Team and agents");
                ui.label("Local simulation actions are saved on this device.");
                let mut pending_action = None;
                for agent in campus.agents.values() {
                    ui.group(|ui| {
                        ui.strong(if agent.name.is_empty() {
                            &agent.agent
                        } else {
                            &agent.name
                        });
                        ui.label(format!("{} · {}", agent.role, agent.room));
                        ui.label(format!(
                            "Energy {} · Focus {} · Social {} · Morale {}",
                            agent.needs.energy,
                            agent.needs.focus,
                            agent.needs.social,
                            agent.needs.morale
                        ));
                        ui.label(format!("Mood: {}", agent.needs.mood()));
                        ui.horizontal_wrapped(|ui| {
                            for action in ["work", "rest", "meeting", "patrol"] {
                                if ui.button(action).clicked() {
                                    pending_action = Some((agent.agent.clone(), action));
                                }
                            }
                        });
                    });
                }
                if let Some((agent, action)) = pending_action {
                    self.status = match self.dispatch_agent(&agent, action) {
                        Ok(()) => format!("Saved {action} for {agent} on this device"),
                        Err(error) => format!("Could not save action: {error}"),
                    };
                }
            }
            Screen::Sky => {
                let now = SystemTime::now()
                    .duration_since(UNIX_EPOCH)
                    .map(|d| d.as_secs())
                    .unwrap_or(0);
                let sky = CampusSkySnapshot::compute(now, campus.anchor);
                ui.heading("Campus sky");
                ui.label(format!("Sun altitude: {:.1}°", sky.sun.altitude_deg));
                ui.label(format!("Moon altitude: {:.1}°", sky.moon.altitude_deg));
                ui.label("Computed locally at the campus WGS84 anchor.");
            }
            Screen::Governance => {
                ui.heading("Governance");
                ui.label(
                    "Local proposal snapshot. Voting requires an authenticated Office session.",
                );
                for proposal in self.registry.quorum_proposals().values() {
                    ui.group(|ui| {
                        ui.strong(&proposal.title);
                        ui.label(proposal.status());
                    });
                }
            }
            Screen::Services => {
                ui.heading("Office services");
                ui.label("Sign in on the Office service to use Blackboard, Boardroom, Studio and approvals.");
                ui.hyperlink_to("Open Office", "https://office.tr7n7t7.com/office");
            }
        }
    }
}

impl eframe::App for OfficeApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        egui::Panel::top("office_header").show(ui, |ui| {
            ui.heading("Kuroshio Office");
            egui::ScrollArea::horizontal().show(ui, |ui| {
                ui.horizontal(|ui| {
                    for (screen, label) in [
                        (Screen::Campuses, "Campus"),
                        (Screen::Agents, "Agents"),
                        (Screen::Sky, "Sky"),
                        (Screen::Governance, "Governance"),
                        (Screen::Services, "Services"),
                    ] {
                        if ui.selectable_label(self.screen == screen, label).clicked() {
                            self.screen = screen;
                        }
                    }
                })
            });
        });
        egui::CentralPanel::default().show(ui, |ui| {
            egui::ScrollArea::vertical().show(ui, |ui| {
                ui.horizontal_wrapped(|ui| {
                    for (id, campus) in self.registry.campuses() {
                        if ui
                            .selectable_label(*id == self.campus_id, &campus.name)
                            .clicked()
                        {
                            self.campus_id = id.clone();
                        }
                    }
                });
                ui.separator();
                if !self.status.is_empty() {
                    ui.label(&self.status);
                }
                self.show_content(ui);
            });
        });
    }
}

#[cfg(target_os = "android")]
#[no_mangle]
fn android_main(app: android_activity::AndroidApp) {
    android_logger::init_once(
        android_logger::Config::default().with_max_level(log::LevelFilter::Info),
    );
    let path = std::path::PathBuf::from("/data/data/com.kuroshio.office/files/campus.jsonl");
    if let Some(parent) = path.parent() {
        if let Err(error) = std::fs::create_dir_all(parent) {
            log::error!("Office data directory failed: {error}");
            return;
        }
    }
    let office = match OfficeApp::open(&path) {
        Ok(office) => office,
        Err(error) => {
            log::error!("Office data initialization failed: {error}");
            return;
        }
    };
    let options = eframe::NativeOptions {
        android_app: Some(app),
        renderer: eframe::Renderer::Wgpu,
        ..Default::default()
    };
    if let Err(error) = eframe::run_native(
        "Kuroshio Office",
        options,
        Box::new(move |_| Ok(Box::new(office))),
    ) {
        log::error!("Office graphics failed: {error}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn office_opens_fluorescent_campuses() {
        let path =
            std::env::temp_dir().join(format!("fluorescent-office-{}.jsonl", std::process::id()));
        let _ = std::fs::remove_file(&path);
        let app = OfficeApp::open(&path).unwrap();
        assert!(!app.registry.campuses().is_empty());
        assert!(app.campus().is_some());
        let _ = std::fs::remove_file(path);
    }

    #[test]
    fn agent_action_persists_after_reopen() {
        let path = std::env::temp_dir().join(format!(
            "fluorescent-office-agent-{}.jsonl",
            std::process::id()
        ));
        let _ = std::fs::remove_file(&path);
        let mut app = OfficeApp::open(&path).unwrap();
        let agent = app.campus().unwrap().agents.keys().next().unwrap().clone();
        let before = app.campus().unwrap().agents[&agent].needs.clone();
        app.dispatch_agent(&agent, "rest").unwrap();
        let after = app.campus().unwrap().agents[&agent].needs.clone();
        assert_ne!(before, after);
        drop(app);
        let reopened = OfficeApp::open(&path).unwrap();
        assert_eq!(reopened.campus().unwrap().agents[&agent].needs, after);
        let _ = std::fs::remove_file(path);
    }
}
