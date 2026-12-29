//! Spielablauf: Menüs, Rennen, Kameras, Anzeigen.
use crate::audio::{Audio, Engine, Sfx};
use crate::craft::{self, CRAFTS, Craft};
use crate::render::{Renderer, Scene, ShipDraw, Spark, View};
use crate::save::{Save, MAX_GHOST_FRAMES};
use crate::sim::*;
use crate::track::{self, CUPS, Env, PadKind, Rng, TRACKS, Track};
use crate::ui::*;
use crate::world::{self, World};
use eframe::egui::{self, Align2, Color32, Key, Pos2, Rect, Stroke, pos2, vec2};
use eframe::egui_glow;
use glam::{Mat4, Vec3};
use std::path::PathBuf;
use std::sync::mpsc::{Receiver, channel};
use std::sync::{Arc, Mutex};

mod arcade;
mod course;
mod effects;
mod grid;
mod hangar;
mod hud;
mod online;
mod options;
mod pads;
mod pause;
mod sound;
mod spectator;
mod staging;

pub const STYLES: [&str; 4] = ["Klar", "Plakat", "Beton", "Glas"];
const LAPS: i32 = 3;
/// Bestwert des endlosen Abräumers. Der alte Wert unter "Abräumer" zählte in festen 150 Sekunden
/// und bleibt unberührt im Spielstand.
const HUNT_KEY: &str = "Abräumer endlos";
const LEVELS: [&str; 3] = ["Novize", "Profi", "Meister"];

#[derive(Clone, Copy, PartialEq)]
enum Screen {
    Title,
    Main,
    Craft,
    Tune,
    Course,
    Setup,
    Race,
    Results,
    Records,
    Options,
    Help,
    Online,
}

struct Particle {
    p: Vec3,
    v: Vec3,
    life: f32,
    max: f32,
    size: f32,
    col: Vec3,
    grav: f32,
    stretch: f32,
    contact: bool,
    base: Vec3,
}

struct Cup {
    id: usize,
    race: usize,
    points: [u32; 30],
    tries: u32,
    counted: bool,
    history: Vec<[u32; 30]>,
    grid: grid::Grid,
}

struct Cam {
    pos: Vec3,
    fwd: Vec3,
    up: Vec3,
    fov: f32,
    shake: f32,
    fresh: bool,
    watching: bool,
}

struct Note {
    text: String,
    sub: String,
    t: f32,
    col: Color32,
    priority: u8,
}

type WorldLoad = Receiver<(Arc<Track>, World)>;

struct Gpu {
    r: Renderer,
    pending: Option<World>,
}

#[derive(Default, Clone, Copy)]
struct Nav {
    dx: i32,
    dy: i32,
    ok: bool,
    back: bool,
    tab: bool,
    start: bool,
    menu: bool,
}

impl Nav {
    fn pad(&mut self, b: gilrs::Button) {
        use gilrs::Button;
        match b {
            Button::South => self.ok = true,
            Button::Start => {
                self.ok = true;
                self.start = true;
            }
            Button::East => self.back = true,
            Button::West => self.menu = true,
            Button::North => self.tab = true,
            Button::DPadUp => self.dy = -1,
            Button::DPadDown => self.dy = 1,
            Button::DPadLeft => self.dx = -1,
            Button::DPadRight => self.dx = 1,
            _ => {}
        }
    }
}

pub struct App {
    gpu: Arc<Mutex<Gpu>>,
    audio: Audio,
    pads: Option<gilrs::Gilrs>,
    save: Save,
    screen: Screen,
    sel: usize,
    options: options::Interaction,
    hangar: hangar::Hangar,
    main_sel: usize,
    course: course::Browser,
    mode: Mode,
    race: Option<Race>,
    arcade: arcade::Arcade,
    loading: Option<WorldLoad>,
    cup: Option<Cup>,
    online: online::Online,
    /// Seit dem letzten Rechnen wurde ein Bild gezeichnet, das Fenster ist also sichtbar
    drawn: bool,
    track_id: Option<usize>,
    random_seed: u32,
    paused: bool,
    acc: f32,
    time: f32,
    cams: Vec<Cam>,
    parts: Vec<Particle>,
    show: effects::show::Show,
    /// Fünf Lampen je Tafel, siehe `world::start_lamps`.
    lamps: Vec<world::LampBoard>,
    /// Halbe Breite jedes Gleiters.
    wide: Vec<f32>,
    motion: Vec<effects::Motion>,
    contacts: effects::Contacts,
    last_scene: Option<Arc<Scene>>,
    nozzles: Vec<Vec<(Vec3, f32)>>,
    notes: [Option<Note>; 2],
    dashboard: hud::Dashboard,
    pend: [Input; 2],
    lean_tap: [(f32, f32); 2],
    lean_was: [f32; 2],
    pad_actions: [[bool; 2]; 2],
    held: [pause::Held; 2],
    frame_poses: Vec<Pose>,
    load_error: bool,
    stick_was: (i32, i32),
    ghost_rec: Vec<[f32; 4]>,
    ghost: Option<(usize, Vec<[f32; 4]>)>,
    stage: staging::Stage,
    end_t: f32,
    new_best: bool,
    map: Vec<glam::Vec2>,
    flash: f32,
    /// Abstand zu jedem Gegner im letzten Bild
    gaps: [f32; 30],
    ear: sound::Ear,
    fade: f32,
    rng: Rng,
    shot: Option<PathBuf>,
    auto: bool,
    frames: u32,
    shot_done: Arc<Mutex<bool>>,
    jump: Option<f32>,
    /// Prüfläufe: Tastendrücke zu festen Bildnummern
    script: Vec<(u32, Key)>,
    tick: u32,
}

/// Bestzeiten gelten für die neu gebauten Strecken; ältere Einträge bleiben unberührt im Spielstand.
fn rec_key(name: &str) -> String {
    format!("{name} II")
}

/// Geistaufnahme mit 30 Hz, zwischen den Aufnahmepunkten weich interpolieren.
fn ghost_sample(ghost: &[[f32; 4]], time: f32) -> Option<[f32; 4]> {
    if !time.is_finite() || time < 0.0 {
        return None;
    }
    let f = time * 30.0;
    let i = f as usize;
    let a = *ghost.get(i)?;
    if let Some(b) = ghost.get(i + 1) {
        Some(std::array::from_fn(|k| a[k] + (b[k] - a[k]) * f.fract()))
    } else if f.fract() == 0.0 {
        Some(a)
    } else {
        None
    }
}

fn env_song(e: Env) -> usize {
    match e {
        Env::Amber => 1,
        Env::Coral => 2,
        Env::Ice => 3,
        Env::Rust => 4,
        Env::Night => 5,
        Env::Storm => 6,
        Env::Azure => 7,
    }
}

impl App {
    pub fn new(cc: &eframe::CreationContext<'_>, shot: Option<PathBuf>, show: Option<String>) -> App {
        fonts(&cc.egui_ctx);
        let gl = cc.gl.as_ref().expect("OpenGL").clone();
        let quiet = shot.is_some();
        let save = if quiet { Save::default() } else { Save::load() };
        let tracks: Vec<Track> = (0..TRACKS.len()).map(track::track).collect();
        let seed = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(5, |d| d.subsec_nanos() ^ d.as_secs() as u32);
        let mut hangar = hangar::Hangar::default();
        let nozzles = CRAFTS
            .iter()
            .map(|c| {
                let shape = craft::build(c);
                hangar.register(&shape.mesh);
                shape.nozzles
            })
            .collect();
        let mut app = App {
            hangar,
            gpu: Arc::new(Mutex::new(Gpu { r: Renderer::new(&gl), pending: None })),
            audio: Audio::new(!quiet),
            pads: if quiet { None } else { gilrs::Gilrs::new().ok() },
            save,
            screen: Screen::Title,
            sel: 0,
            options: Default::default(),
            main_sel: 0,
            course: course::Browser::new(tracks),
            mode: Mode::Cup,
            race: None,
            arcade: arcade::Arcade::new(if quiet { 1 } else { seed }),
            loading: None,
            cup: None,
            online: Default::default(),
            drawn: false,
            track_id: Some(0),
            random_seed: seed % 9973,
            paused: false,
            acc: 0.0,
            time: 0.0,
            cams: vec![],
            parts: Vec::with_capacity(effects::PARTICLES),
            show: Default::default(),
            lamps: vec![],
            wide: craft::outlines().iter().map(|c| c.iter().flat_map(|(_, p)| p).fold(0.0, |a: f32, v| a.max(v.x.abs()))).collect(),
            motion: Vec::with_capacity(30),
            contacts: Default::default(),
            last_scene: None,
            nozzles,
            notes: [None, None],
            dashboard: Default::default(),
            pend: [Input::default(); 2],
            lean_tap: [(0.0, -9.0); 2],
            lean_was: [0.0; 2],
            pad_actions: [[false; 2]; 2],
            held: Default::default(),
            frame_poses: Vec::new(),
            load_error: false,
            stick_was: (0, 0),
            ghost_rec: vec![],
            ghost: None,
            stage: Default::default(),
            end_t: 0.0,
            new_best: false,
            map: vec![],
            flash: 0.0,
            gaps: [0.0; 30],
            ear: Default::default(),
            fade: 0.0,
            rng: Rng(seed | 1),
            shot,
            auto: false,
            frames: 0,
            shot_done: Default::default(),
            jump: None,
            script: vec![],
            tick: 0,
        };
        app.audio.volumes(app.save.music, app.save.sfx);
        if app.save.fullscreen && !quiet {
            cc.egui_ctx.send_viewport_cmd(egui::ViewportCommand::Fullscreen(true));
        }
        if let Some(v) = show {
            app.debug_view(&v);
        }
        app
    }

    /// Prüfansicht, z. B. "rennen:3:12", "gleiter:5", "strecken", "duell:0:20"
    fn debug_view(&mut self, v: &str) {
        let p: Vec<&str> = v.split(':').collect();
        let n = |i: usize, d: f32| p.get(i).and_then(|x| x.parse::<f32>().ok()).unwrap_or(d);
        if let Some(s) = p.iter().find_map(|q| STYLES.iter().position(|n| n.eq_ignore_ascii_case(q))) {
            self.save.style = s;
        }
        match p[0] {
            "titel" | "hauptmenü" | "hauptmenue" | "demo" => {
                if self.shot.is_some() {
                    self.arcade.preview_view(&mut self.save, &p);
                    if p[0].starts_with("haupt") {
                        self.main_sel = (n(1, 0.) as usize).min(9);
                        self.go(Screen::Main);
                    }
                }
                return;
            }
            "gleiter" => {
                self.go(Screen::Craft);
                self.save.craft[0] = n(1, 0.0) as usize % 30;
                self.sel = self.save.craft[0];
            }
            "strecken" | "cups" | "zeitwahl" | "setup" | "cupsetup" | "duellsetup" | "rahmen" | "abrauemer" => {
                self.mode = match p[0] {
                    "cups" | "cupsetup" => Mode::Cup,
                    "zeitwahl" => Mode::Time,
                    "rahmen" | "duellsetup" => Mode::Duel,
                    "abrauemer" => Mode::Knockout,
                    _ => Mode::Single,
                };
                if self.mode == Mode::Duel {
                    self.save.craft = [2, 2];
                    self.save.tune = [0.25, 0.75];
                }
                if p[0] == "rahmen" {
                    self.go(Screen::Craft);
                } else {
                    self.course.select(n(1, 0.) as usize % TRACKS.len());
                    self.go(if p[0].ends_with("setup") { Screen::Setup } else { Screen::Course });
                    return;
                }
            }
            "optionen" => self.screen = Screen::Options,
            "hilfe" => self.screen = Screen::Help,
            "zeiten" => self.screen = Screen::Records,
            "mehrspieler" | "lobby" | "netzrennen" => self.online_preview(p[0]),
            "tasten" => self.go(Screen::Main),
            k => {
                self.mode = match k {
                    "duell" => Mode::Duel,
                    "zeit" => Mode::Time,
                    "ko" => Mode::Knockout,
                    "cup" | "ergebnis" => Mode::Cup,
                    _ => Mode::Single,
                };
                if self.mode == Mode::Cup {
                    self.cup = Some(Cup::new(0));
                }
                self.auto = true;
                self.screen = Screen::Race;
                self.jump = Some(n(2, 10.0));
                self.save.craft[0] = n(3, 0.0) as usize % 30;
                self.start_load(Some(n(1, 0.0) as usize % TRACKS.len()));
                return;
            }
        }
        if p[0] == "tasten" {
            for q in &p[1..] {
                if let Some((n, k)) = q.split_once('@') {
                    if let (Some(k), Ok(t)) = (Key::from_name(n), k.parse()) {
                        self.script.push((t, k));
                    }
                }
            }
        }
    }

    fn start_load(&mut self, id: Option<usize>) {
        let (tx, rx) = channel();
        let seed = self.random_seed;
        self.course.release();
        self.stage = Default::default();
        self.track_id = id;
        self.load_error = false;
        self.race = None;
        self.frame_poses.clear();
        std::thread::spawn(move || {
            let t = Arc::new(match id {
                Some(i) => track::track(i),
                None => Track::random(seed),
            });
            let w = world::build(&t);
            let _ = tx.send((t, w));
        });
        self.loading = Some(rx);
        self.fade = 0.0;
    }

    /// Strecke fertig aufgebaut?
    fn loaded(&mut self) {
        if let Some(rx) = &self.loading {
            match rx.try_recv() {
                Ok((t, w)) => {
                    self.gpu.lock().unwrap().pending = Some(w);
                    self.loading = None;
                    self.begin(t);
                }
                Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                    self.loading = None;
                    self.cup = None;
                    self.paused = false;
                    if self.online.on() {
                        self.leave_online(Some("Die Strecke konnte nicht geladen werden.".into()));
                    } else {
                        self.load_error = true;
                        self.go(Screen::Main);
                    }
                }
                Err(std::sync::mpsc::TryRecvError::Empty) => {}
            }
        }
    }

    fn record_key(&self) -> Option<String> {
        self.track_id.map(|i| rec_key(TRACKS[i].name))
    }

    fn begin(&mut self, tr: Arc<Track>) {
        self.map = tr.outline(200);
        self.parts.clear();
        self.show.reset(tr.env);
        self.lamps = world::start_lamps(&tr);
        self.contacts = Default::default();
        self.notes = [None, None];
        self.reset_input();
        self.gaps = [0.0; 30];
        self.ear = Default::default();
        self.paused = false;
        self.acc = 0.0;
        self.end_t = 0.0;
        self.new_best = false;
        self.ghost_rec.clear();
        self.ghost = None;
        let humans = if self.mode == Mode::Duel { 2 } else { 1 };
        let mut r = self.online_race(tr.clone()).unwrap_or_else(|| {
            let grid = grid::build(&mut self.rng, self.mode, false, &self.save, humans, self.cup.as_mut());
            Race::new(tr, self.mode, LAPS, self.save.level, &grid, (self.rng.next() * 1e6) as u32)
        });
        self.stage = staging::Stage::start(&r, self.save.presentation, self.jump.is_none() && !self.online.on());
        self.stage.capture_confirm(&self.pads);
        self.assign_pads();
        if let Some(t) = self.jump.take() {
            r.rolling(t);
            if t > 45.0 {
                self.end_t = 4.0;
                self.screen = Screen::Results;
            }
        }
        if self.mode == Mode::Time {
            if let Some(rec) = self.record_key().and_then(|k| self.save.records.get(&k)) {
                if rec.ghost.len() >= 2 {
                    self.ghost = Some((rec.ghost_craft.min(29), rec.ghost.clone()));
                }
            }
        }
        let record = self.record_key().and_then(|key| self.save.records.get(&key));
        self.dashboard = hud::Dashboard::new(self.ghost.as_ref().map(|(_, g)| g.as_slice()), record);
        let views = humans.max(1);
        self.cams = (0..views).map(|_| Cam::new()).collect();
        self.motion.clear();
        self.motion.extend(r.ships.iter().map(effects::Motion::new));
        self.race = Some(r);
    }

    fn me(&self, h: usize) -> usize {
        self.race.as_ref().and_then(|r| r.ships.iter().position(|s| s.human == Some(h))).unwrap_or(0)
    }

    fn go(&mut self, s: Screen) {
        if self.screen == Screen::Options {
            self.options.finish(&self.save);
            self.options.page = options::Page::Game;
        }
        if s.hangar() {
            self.hangar.enter(self.screen == Screen::Main);
        }
        if s.browser() {
            self.stage = Default::default();
            self.arcade.release();
            self.loading = None;
            self.race = None;
            if !self.screen.browser() {
                self.gpu.lock().unwrap().pending = None;
            }
            self.frame_poses.clear();
            self.course.enter();
        }
        if matches!(s, Screen::Title | Screen::Main) {
            self.arcade.enter(s, self.main_sel);
        }
        self.screen = s;
        self.sel = match s {
            Screen::Main => self.main_sel,
            _ => 0,
        };
    }

    fn to_menu(&mut self) {
        self.paused = false;
        self.cup = None;
        self.auto = false;
        self.race = None;
        self.loading = None;
        self.stage = Default::default();
        self.frame_poses.clear();
        self.parts.clear();
        self.motion.clear();
        self.cams.clear();
        self.ghost = None;
        self.ghost_rec.clear();
        self.flash = 0.;
        self.arcade.discard = true;
        self.reset_input();
        self.go(Screen::Main);
    }

    fn launch(&mut self, id: Option<usize>) {
        self.screen = Screen::Race;
        self.start_load(id);
    }

    // ------------------------------------------------------------ Eingaben

    fn nav(&mut self, ctx: &egui::Context) -> Nav {
        if self.screen.hangar() {
            self.hangar
                .poll(ctx, &mut self.pads, self.mode == Mode::Duel);
            return Nav::default();
        }
        self.arcade.pad_edge = false;
        self.arcade.pad_held = false;
        let typing = self.typing();
        let mut n = ctx.input(|i| {
            if typing {
                // Buchstaben gehören ins Textfeld, nur Pfeile, Enter und Escape steuern
                self.options.begin_frame(i);
                let p = |k| options::pressed(i, k);
                return Nav { dy: p(Key::ArrowDown) as i32 - p(Key::ArrowUp) as i32, ok: p(Key::Enter), back: p(Key::Escape), ..Default::default() };
            }
            self.options.begin_frame(i);
            let change = |key| {
                if matches!(self.screen, Screen::Options | Screen::Race | Screen::Results | Screen::Title | Screen::Main | Screen::Help | Screen::Records | Screen::Online)
                    || self.paused
                    || self.screen.browser()
                        && matches!(key, Key::Enter | Key::Space | Key::Escape | Key::Backspace)
                {
                    options::pressed(i, key)
                } else {
                    i.key_pressed(key)
                }
            };
            let p = |k| (if self.screen.front() { options::pressed(i, k) } else { i.key_pressed(k) }) as i32;
            Nav {
                dx: change(Key::ArrowRight) as i32 + change(Key::D) as i32
                    - change(Key::ArrowLeft) as i32
                    - change(Key::A) as i32,
                dy: p(Key::ArrowDown) + p(Key::S) - p(Key::ArrowUp) - p(Key::W),
                ok: change(Key::Enter) || change(Key::Space),
                back: change(Key::Escape) || change(Key::Backspace),
                tab: change(Key::Tab),
                start: options::pressed(i, Key::Escape),
                menu: false,
            }
        });
        if let Some(g) = &mut self.pads {
            use gilrs::{Axis, EventType};
            while let Some(e) = g.next_event() {
                if let EventType::ButtonPressed(b, _) = e.event {
                    self.arcade.pad_edge = true;
                    n.pad(b);
                }
            }
            let mut st = (0, 0);
            for (_, p) in g.gamepads() {
                let q = |v: f32| if v > 0.6 { 1 } else if v < -0.6 { -1 } else { 0 };
                let v = (q(p.value(Axis::LeftStickX)), -q(p.value(Axis::LeftStickY)));
                if v != (0, 0) {
                    st = v;
                }
            }
            if self.screen.front() {
                let right = g.gamepads().any(|(_, p)|
                    p.value(Axis::RightStickX).abs().max(p.value(Axis::RightStickY).abs()) > 0.6);
                self.arcade.pad_edge |= right && !self.arcade.right_held;
                self.arcade.right_held = right;
                self.arcade.pad_held = st != (0, 0) || right ||
                    g.gamepads().any(|(_, p)| p.state().buttons().any(|(_, b)| b.is_pressed()));
            }
            if st != self.stick_was {
                self.arcade.pad_edge |= st != (0, 0);
                if st.0 != 0 && st.0 != self.stick_was.0 {
                    n.dx = st.0;
                }
                if st.1 != 0 && st.1 != self.stick_was.1 {
                    n.dy = st.1;
                }
                self.stick_was = st;
            }
        }
        n
    }

    fn reset_input(&mut self) {
        self.pend = [Input::default(); 2];
        self.lean_was = [0.0; 2];
        self.lean_tap = [(0.0, -9.0); 2];
        self.pad_actions = [[false; 2]; 2];
        self.held = Default::default();
    }

    fn assign_pads(&mut self) {
        if self.mode == Mode::Duel && let Some(g) = &self.pads {
            let ids: Vec<_> = g.gamepads().map(|(id, _)| id).collect();
            pads::assign(&mut self.stage.pad_ids, ids.into_iter());
        }
    }

    fn drive_input(&mut self, ctx: &egui::Context) {
        self.assign_pads();
        let duel = self.mode == Mode::Duel;
        let now = self.time;
        for h in 0..if duel { 2 } else { 1 } {
            let mut o = ctx.input(|i| {
                let d = |k: &[Key]| k.iter().any(|&k| i.key_down(k));
                let p = |keys: &[Key]| i.events.iter().any(|e| matches!(e,
                    egui::Event::Key { key, pressed: true, repeat: false, .. } if keys.contains(key)));
                let ax = |a: bool, b: bool| b as i32 as f32 - a as i32 as f32;
                use Key::*;
                match (duel, h) {
                    (false, _) => Input {
                        steer: ax(d(&[ArrowLeft, A]), d(&[ArrowRight, D])),
                        gas: d(&[ArrowUp, W]) as i32 as f32,
                        brake: d(&[ArrowDown, S]),
                        boost: p(&[Space]),
                        lean: ax(d(&[Q]), d(&[E])),
                        ram: 0.0,
                        spin: p(&[F]),
                        pitch: d(&[ArrowDown, S]) as i32 as f32 - i.modifiers.shift as i32 as f32,
                    },
                    (true, 0) => Input {
                        steer: ax(d(&[A]), d(&[D])),
                        gas: d(&[W]) as i32 as f32,
                        brake: d(&[S]),
                        boost: p(&[Space]),
                        lean: ax(d(&[Q]), d(&[E])),
                        ram: 0.0,
                        spin: p(&[F]),
                        pitch: d(&[S]) as i32 as f32 - d(&[X]) as i32 as f32,
                    },
                    _ => Input {
                        steer: ax(d(&[ArrowLeft]), d(&[ArrowRight])),
                        gas: d(&[ArrowUp]) as i32 as f32,
                        brake: d(&[ArrowDown]),
                        boost: p(&[Enter]),
                        lean: ax(d(&[Comma]), d(&[Period])),
                        ram: 0.0,
                        spin: p(&[Minus]),
                        pitch: d(&[ArrowDown]) as i32 as f32 - d(&[M]) as i32 as f32,
                    },
                }
            });
            let mut actions = [false; 2];
            if let Some(g) = &self.pads {
                use gilrs::{Axis, Button};
                let pick = if duel {
                    self.stage.pad_ids[h].and_then(|id| g.connected_gamepad(id).map(|p| (id, p)))
                } else {
                    g.gamepads().next()
                };
                if let Some((id, p)) = pick {
                    let x = p.value(Axis::LeftStickX);
                    if x.abs() > 0.12 {
                        o.steer = x.signum() * ((x.abs() - 0.12) / 0.88).powf(1.25);
                    }
                    o.steer += p.is_pressed(Button::DPadRight) as i32 as f32 - p.is_pressed(Button::DPadLeft) as i32 as f32;
                    o.steer = o.steer.clamp(-1.0, 1.0);
                    let y = p.value(Axis::LeftStickY);
                    if y.abs() > 0.25 {
                        o.pitch = -y;
                    }
                    let rt = p.button_data(Button::RightTrigger2).map_or(0.0, |b| b.value());
                    if p.is_pressed(Button::South) && !self.stage.block_south.contains(&id) {
                        o.gas = 1.0;
                    } else {
                        // Analoger Trigger: 10 % Totzone, danach feine Gasdosierung.
                        o.gas = o.gas.max(((rt - 0.10) / 0.90).clamp(0.0, 1.0));
                    }
                    let lt = p.button_data(Button::LeftTrigger2).map_or(0.0, |b| b.value());
                    o.brake |= p.is_pressed(Button::West) || lt > 0.4;
                    actions = [p.is_pressed(Button::East), p.is_pressed(Button::North)];
                    o.lean += p.is_pressed(Button::RightTrigger) as i32 as f32 - p.is_pressed(Button::LeftTrigger) as i32 as f32;
                }
            }
            o.lean = o.lean.clamp(-1.0, 1.0);
            if self.paused {
                self.held[h] = pause::Held::capture(o);
                self.pad_actions[h] = actions;
                continue;
            }
            self.held[h].filter(&mut o);
            // Gamepad-Aktionen genau einmal pro Druck, wie auf der Tastatur.
            o.boost |= actions[0] && !self.pad_actions[h][0];
            o.spin |= actions[1] && !self.pad_actions[h][1];
            self.pad_actions[h] = actions;
            // Zweimal schnell neigen = Rammstoß
            if o.lean != 0.0 && self.lean_was[h] != o.lean {
                let (d, t) = self.lean_tap[h];
                if d == o.lean && now - t < 0.28 {
                    o.ram = o.lean;
                    self.lean_tap[h] = (0.0, -9.0);
                } else {
                    self.lean_tap[h] = (o.lean, now);
                }
            }
            self.lean_was[h] = o.lean;
            let q = &mut self.pend[h];
            o.boost |= q.boost;
            o.spin |= q.spin;
            if o.ram == 0.0 {
                o.ram = q.ram;
            }
            *q = o;
        }
    }

    // ------------------------------------------------------------ Rennen

    fn note(&mut self, h: usize, text: &str, sub: String, col: Color32) {
        self.notify(h, text, sub, col, 3);
    }

    fn run(&mut self, dt: f32) {
        if self.stage.intro() || self.screen == Screen::Results { return; }
        if self.online.on() {
            self.run_online();
            return;
        }
        let auto = self.auto;
        let Some(mut r) = self.race.take() else { return };
        self.acc += simulation_delta(dt);
        while self.acc >= DT {
            self.acc -= DT;
            let first = r.events.len();
            r.step(&self.pend, auto);
            if !self.stage.closed { self.stage.telemetry.observe(&r); }
            for e in &r.events[first..] {
                if let Event::Kick(i) = e {
                    self.motion[*i].kick();
                }
            }
            for (motion, ship) in self.motion.iter_mut().zip(&r.ships) {
                motion.step(ship, DT);
            }
            for p in &mut self.pend {
                p.boost = false;
                p.spin = false;
                p.ram = 0.0;
            }
            if self.mode == Mode::Time && r.time >= 0.0 {
                let i = r.ships.iter().position(|s| s.human == Some(0)).unwrap_or(0);
                let s = &r.ships[i];
                if s.finish.is_none() && self.ghost_rec.len() as f32 <= r.time * 30.0 && self.ghost_rec.len() < MAX_GHOST_FRAMES {
                    self.ghost_rec.push([s.progress(r.track.len), s.x, s.h, s.yaw]);
                }
            }
        }
        r.lag = self.acc;
        let mut ev = std::mem::take(&mut r.events);
        self.race = Some(r);
        self.update_hud();
        for e in ev.drain(..) {
            self.event(e);
        }
        self.race.as_mut().unwrap().events = ev;
        let r = self.race.as_ref().unwrap();
        // Die ursprüngliche Auslaufzeit bleibt Teil der Wertung. Auch nach
        // einem Skip dürfen KI-Plätze erst an dieser Grenze verbucht werden.
        if staging::complete(r) {
            self.end_t += dt;
            if !self.stage.closed { self.close_race(); }
            self.finalize();
        }
    }

    /// Persönliche Rekorde genau einmal am gemeinsamen Rennende festhalten.
    fn close_race(&mut self) {
        let Some(r) = &self.race else { return };
        if std::mem::replace(&mut self.stage.closed, true) { return; }
        let s = &r.ships[self.me(0)];
        let (finish, craft, kos, place) = (s.finish, s.craft, s.kos, s.place);
        let lap = s.laps.iter().copied().fold(f32::MAX, f32::min);
        let mut lap_record = false;
        if matches!(self.mode, Mode::Cup | Mode::Single | Mode::Time) && !self.auto && !self.online.on() {
            if let Some(k) = self.record_key() {
                let ghost = std::mem::take(&mut self.ghost_rec);
                let time_mode = self.mode == Mode::Time;
                let e = self.save.records.entry(k).or_default();
                if lap < e.lap.unwrap_or(f32::MAX) {
                    e.lap = Some(lap);
                    lap_record = true;
                }
                if let Some(t) = finish {
                    if time_mode {
                        self.new_best = e.record_time_trial(t, craft, ghost);
                    } else if t < e.race.unwrap_or(f32::MAX) {
                        e.race = Some(t);
                        self.new_best = true;
                    }
                }
                self.save.store();
            }
        }
        if self.mode == Mode::Knockout && !self.auto {
            let e = self.save.cups.entry(HUNT_KEY.into()).or_insert(0);
            if kos as usize > *e {
                *e = kos as usize;
                self.new_best = true;
                self.save.store();
            }
        }
        self.stage.lap_record = lap_record;
        if self.save.hud.style != crate::save::HudStyle::Classic && let Some(t) = finish {
            if self.new_best && self.mode != Mode::Knockout {
                self.notify(0, "Neue Bestzeit", time(t), MINT, 6);
            } else if lap_record {
                self.notify(0, "Neuer Rundenrekord", time(lap), MINT, 6);
            }
        }
        if finish.is_some() && place <= 3 {
            self.audio.play(Sfx::Win, 0.9, 0.0);
        }
    }

    fn event(&mut self, e: Event) {
        let Some(r) = &self.race else { return };
        let who = |i: usize| r.ships[i].human;
        let near = |i: usize| -> f32 {
            let mut v = 0.0f32;
            for h in r.ships.iter().filter(|s| s.human.is_some()) {
                v = v.max(1.0 - r.track.delta(h.s, r.ships[i].s).abs() / 110.0);
            }
            v.max(0.0)
        };
        let vel = |i: usize| {
            let s = &r.ships[i];
            r.track.at(s.s).t * s.vs
        };
        let spray = |i: usize, point: Vec3| {
            let s = &r.ships[i];
            let (origin, _, up, right) = surface(&r.track, s.s, s.x, s.h);
            let side = (point - origin).dot(right).signum();
            vel(i) * 0.88 + up * 4.0 - right * (6.0 * side)
        };
        let name = |i: usize| CRAFTS[r.ships[i].craft].name;
        match e {
            Event::Countdown(c) => {
                self.audio.play(if c == 0 { Sfx::Go } else { Sfx::Beep }, 1.0, 0.0);
                if c == 0 {
                    // Das ganze Feld zündet: Fontänen am Tor und an jeder Tafel am Startfeld
                    self.audio.play(Sfx::Boost, 0.55, 0.0);
                    let g = world::gate_feet(&r.track);
                    self.show.fountain(g.0, g.1, Vec3::new(0.7, 2.6, 1.7));
                    for q in self.lamps.iter().skip(1).step_by(2).zip(self.lamps.iter().skip(2).step_by(2)) {
                        self.show.fountain([q.0.at - q.0.up * 5., q.1.at - q.1.up * 5.], q.0.up, Vec3::new(0.7, 2.6, 1.7));
                    }
                    for c in &mut self.cams { c.shake = 0.55; }
                }
            }
            Event::Boost(i) => {
                if near(i) > 0. { self.show.boost(&self.frame_poses[i], vel(i), Vec3::from(CRAFTS[r.ships[i].craft].glow)); }
                if let Some(h) = who(i) {
                    self.audio.play(Sfx::Boost, 1.0, 0.0);
                    if let Some(c) = self.cams.get_mut(h) {
                        c.shake = 0.5;
                    }
                } else if near(i) > 0.4 {
                    self.audio.play(Sfx::Boost, near(i) * 0.3, 0.3);
                }
            }
            Event::Pad(i, PadKind::Boost) => {
                if near(i) > 0. { self.show.pad(&self.frame_poses[i], vel(i)); }
                if who(i).is_some() {
                    self.audio.play(Sfx::Pad, 1.0, 0.0);
                }
            }
            Event::Pad(..) => {}
            Event::Rail(i, f, p) => {
                let (v, w, n) = (spray(i, p), who(i), near(i));
                let first = self.contacts.admit(i, i, r.time);
                let emit = first && self.save.effects.collisions;
                if n > 0. { self.show.rail(p, v * 1.08, f, first); }
                effects::Burst::Rail.emit(&mut self.parts, &mut self.rng, p, v, emit);
                if let Some(h) = w {
                    // Das Schrammen danach läuft als Schleife, hier nur der Schlag auf der richtigen Seite
                    let (origin, _, _, right) = surface(&r.track, r.ships[i].s, r.ships[i].x, r.ships[i].h);
                    let pan = (p - origin).dot(right).signum() * 0.55;
                    if f > 13.0 && (first || f > 20.0) {
                        self.audio.play(Sfx::Crash, (f / 34.0).clamp(0.4, 1.0), pan);
                    } else if first {
                        self.audio.play(Sfx::Rail, (f / 13.0).clamp(0.4, 1.0), pan);
                    }
                    if let Some(c) = self.cams.get_mut(h) {
                        c.shake = (f / 30.0).min(1.0);
                    }
                } else if n > 0.7 {
                    self.audio.play(Sfx::Rail, 0.15, 0.4);
                }
            }
            Event::Bump(i, j, f, p) => {
                let (v, a, b, n) = (spray(i, p), who(i), who(j), near(i));
                let first = self.contacts.admit(i, j, r.time);
                let emit = first && self.save.effects.collisions;
                if n > 0. { self.show.bump(p, v * 1.08, f, first); }
                effects::Burst::Bump.emit(&mut self.parts, &mut self.rng, p, v, emit);
                for h in [a, b].into_iter().flatten() {
                    // von der Seite, auf der der andere fährt
                    let me = if r.ships[i].human == Some(h) { i } else { j };
                    let other = if me == i { j } else { i };
                    let pan = ((r.ships[other].x - r.ships[me].x) / 4.0).clamp(-1.0, 1.0) * 0.5;
                    self.audio.play(Sfx::Hit, (f / 30.0).clamp(0.35, 1.0), pan);
                    if let Some(c) = self.cams.get_mut(h) {
                        c.shake = (f / 35.0).clamp(0.2, 1.0);
                    }
                }
                if a.is_none() && b.is_none() && n > 0.6 {
                    self.audio.play(Sfx::Hit, 0.18 * n, 0.2);
                }
            }
            Event::Explode(i, p) => {
                let (v, w, n) = (vel(i), who(i), near(i));
                self.show.explode(p, v);
                // Wer nah dran ist, spürt die Druckwelle
                for (h, c) in self.cams.iter_mut().enumerate() {
                    let d = r.ships.iter().find(|s| s.human == Some(h)).map_or(1e3, |s| r.track.delta(s.s, r.ships[i].s).abs());
                    c.shake = c.shake.max(1. - d / 90.);
                }
                effects::Burst::Fire.emit(&mut self.parts, &mut self.rng, p, v * 0.35, true);
                effects::Burst::Debris.emit(&mut self.parts, &mut self.rng, p, v * 0.4, true);
                if w.is_some() || n > 0.1 {
                    self.audio.play(Sfx::Boom, if w.is_some() { 1.0 } else { n * 0.7 }, 0.0);
                }
                if let Some(h) = w {
                    if r.mode == Mode::Knockout {
                        self.notify(h, "Zerstört", "Gleich geht es weiter, die Uhr läuft".into(), RED, 6);
                    } else {
                        self.notify(h, "Ausgeschieden", "Dein Gleiter ist zerstört".into(), RED, 5);
                    }
                }
            }
            Event::Fall(i) => {
                if let Some(h) = who(i) {
                    self.audio.play(Sfx::Fall, 1.0, 0.0);
                    self.notify(h, "Abgestürzt", "Zu weit über die Kante".into(), RED, 5);
                }
            }
            Event::Lap(i, t, best) => {
                if let Some(h) = who(i) {
                    let lap = r.ships[i].lap;
                    let laps = r.laps;
                    let sub = format!("Runde {}{}", time(t), if best && lap > 2 { ", deine schnellste" } else { "" });
                    if lap <= laps || r.mode == Mode::Knockout {
                        let last = lap == laps && r.mode != Mode::Knockout;
                        self.audio.play(if last { Sfx::Final } else { Sfx::Lap }, 1.0, 0.0);
                        let head = if last { "Letzte Runde".into() } else if lap == 2 { "Boost ist frei".into() } else { format!("Runde {lap}") };
                        self.notify(h, &head, sub, if last { GOLD } else { MINT }, if last { 4 } else { 3 });
                    }
                }
            }
            Event::Ko(by, i) => {
                let n = name(i);
                if let Some(h) = who(by) {
                    self.audio.play(Sfx::Pick, 1.0, 0.0);
                    // Im Abräumer meldet das die Zeitgutschrift
                    if r.mode != Mode::Knockout { self.note(h, "Abgeräumt", format!("{n} ist raus, Energie plus 25"), GOLD); }
                }
            }
            Event::Bonus(by, secs, chain) => {
                if let Some(h) = who(by) {
                    self.audio.play(Sfx::Lap, 1.0, 0.0);
                    if chain > 1 { self.audio.play(Sfx::Win, 0.35, 0.0); }
                    if let Some(c) = self.cams.get_mut(h) { c.shake = c.shake.max(0.6); }
                    let kos = r.ships[by].kos;
                    let sub = if chain > 1 { format!("Serie x{chain}, doppelte Zeit") } else { format!("{kos} abgeräumt") };
                    self.notify(h, &format!("+{secs:.0} s"), sub, if chain > 1 { GOLD } else { MINT }, 5);
                }
            }
            Event::Revive(i) => {
                if who(i).is_some() {
                    self.show.land(&self.frame_poses[i], vel(i), true);
                    self.audio.play(Sfx::Ignite, 1.0, 0.0);
                }
                // keine Spur vom alten zum neuen Ort
                if let Some(m) = self.motion.get_mut(i) { m.cut(); }
            }
            Event::Ram(i) => {
                if who(i).is_some() {
                    self.audio.play(Sfx::Ram, 1.0, 0.0);
                }
            }
            Event::Finish(i) => {
                if let Some(h) = who(i) {
                    let (p, t) = (r.ships[i].place, r.ships[i].finish.unwrap_or(0.0));
                    let head = if r.mode == Mode::Time { "Im Ziel".to_string() } else { format!("Platz {p}") };
                    self.audio.play(Sfx::Final, 1.0, 0.0);
                    let g = world::gate_feet(&r.track);
                    self.show.fountain(g.0, g.1, Vec3::new(3.0, 1.9, 0.5));
                    self.notify(h, &head, time(t), GOLD, 5);
                }
            }
            Event::Kick(i) => {
                if near(i) > 0. { self.show.kick(&self.frame_poses[i], vel(i)); }
                if who(i).is_some() {
                    self.audio.play(Sfx::Pad, 0.7, 0.0);
                }
            }
            Event::Jump(i) => {
                if who(i).is_some() {
                    self.audio.play(Sfx::Ram, 0.9, 0.0);
                }
            }
            Event::Land(i, clean) => {
                if near(i) > 0. { self.show.land(&self.frame_poses[i], vel(i), clean); }
                if let Some(h) = who(i) {
                    self.audio.play(if clean { Sfx::Pad } else { Sfx::Land }, if clean { 0.6 } else { 0.9 }, 0.0);
                    if let Some(c) = self.cams.get_mut(h) {
                        c.shake = 0.5;
                    }
                }
            }
        }
    }

    /// Die aufwendige Rumpf-Freigängigkeit nur einmal pro Gleiter und Bild
    /// berechnen; Trail, Kamera und beide Ansichten teilen das Ergebnis.
    fn update_poses(&mut self) {
        self.frame_poses.clear();
        if let Some(r) = &self.race {
            self.frame_poses.extend((0..r.ships.len()).map(|i| r.pose(i)));
        }
    }

    /// Dauerhafte Spuren nur bei Gleitern in der Nähe eines Fahrers.
    fn show_update(&mut self, dt: f32) {
        let Some(r) = &self.race else { return };
        let me = &r.ships[self.me(0)];
        let at = r.track.at(me.s);
        self.show.step(dt, at.tunnel || at.k.abs() * at.half > 1.9);
        for (s, p) in r.ships.iter().zip(&self.frame_poses) {
            let close = r.ships.iter().any(|h| h.human.is_some() && r.track.delta(h.s, s.s).abs() < 120.);
            if close && s.active() && r.time > 0. {
                self.show.ship(s, p, r.track.at(s.s).t * s.vs, Vec3::from(CRAFTS[s.craft].glow), dt);
            }
        }
    }

    /// Die Tafeln schließen von außen nach innen, zum Start springt alles auf Grün.
    fn start_lights(&self, time: f32, view: &effects::ViewFx, out: &mut Vec<Spark>) {
        if time > 5. {
            return;
        }
        let on = start_lamps_lit(time);
        let col = if time >= 0. { Vec3::new(0.25, 4.2, 2.0) } else { Vec3::new(5.2, 0.35, 0.15) };
        for b in &self.lamps {
            for (k, lit) in on.iter().enumerate() {
                if *lit {
                    let p = b.at + b.right * (b.size * 2.7 * (k as f32 - 2.));
                    quad(out, view.cam(), p, view.up * b.size * 1.15, b.size * 1.15, col + Vec3::splat(0.6), 1.7);
                    quad(out, view.cam(), p, view.up * b.size * 3.4, b.size * 3.4, col, 0.42);
                }
            }
        }
    }

    fn trail_update(&mut self) {
        let Some(r) = &self.race else { return };
        for ((fx, ship), pose) in self.motion.iter_mut().zip(&r.ships).zip(&self.frame_poses) {
            fx.record(pose, r.time + r.lag, ship.active());
        }
    }

    fn cameras(&mut self, dt: f32) {
        let Some(r) = &self.race else { return };
        for h in 0..self.cams.len() {
            if self.cams[h].spectate(r, h, self.save.reduced_motion, dt) {
                continue;
            }
            let i = r.ships.iter().position(|s| s.human == Some(h)).unwrap_or(0);
            let s = &r.ships[i];
            let p = &self.frame_poses[i];
            let tr = r.track.at(s.s + s.vs * r.lag);
            let c = &mut self.cams[h];
            c.shake = (c.shake - dt * 2.4).max(0.0);
            let sp = (s.vs / 260.0).clamp(0.0, 1.6);
            let orbit = s.finish.is_some() && !self.auto;
            if s.state != State::Racing {
                let to = (p.pos - c.pos).normalize_or_zero();
                c.fwd = c.fwd.lerp(to, (4.0 * dt).min(1.0)).normalize_or(Vec3::Z);
                c.pos += c.fwd * 12.0 * dt;
                continue;
            }
            if orbit {
                let a = if self.save.reduced_motion { 2.5 }
                    else { 2.5 + (self.time * 0.4).sin() * 0.5 };
                let dist = 12.5;
                let hgt = 3.2;
                let d = -p.fwd * a.cos() + p.right * a.sin();
                let up = c.up.lerp(p.up, (6.0 * dt).min(1.0)).normalize();
                let at = p.pos + d * dist + up * hgt;
                let aim = p.pos + up * 1.2;
                c.pos = at;
                c.fwd = (aim - at).normalize();
                c.up = up;
                c.fov = effects::ease(c.fov, 62.0, 4.0, dt);
                c.fresh = true;
                continue;
            }
            let (_, _, n, _) = surface(&r.track, s.s + s.vs * r.lag, s.x + s.vx * r.lag, 0.0);
            let heading = (tr.t + (p.fwd - tr.t) * if s.spin_t > 0.0 { 0.0 } else { 0.62 }).normalize();
            let k = if c.fresh { 1.0 } else { 1.0 - (-13.0 * dt).exp() };
            c.fwd = c.fwd.lerp(heading, k).normalize();
            c.up = c.up.lerp(n, k).normalize();
            let (back, high) = [(8.6, 3.0), (12.5, 4.6), (-1.2, 1.35)][self.save.cam.min(2)];
            let back = if back > 0.0 { back + 1.4 * sp } else { back };
            // Die Verfolgerkamera wippt nicht mit, wenn sich der Gleiter in die Kurve legt
            let base = if back > 0.0 { p.pos - p.shove } else { p.pos } - c.up * 0.4;
            c.pos = base - c.fwd * back + c.up * high;
            c.fwd = c.fwd.normalize();
            c.fov = self.motion[i].fov(&self.save);
            c.fresh = false;
        }
    }

    // egui darf den Callback länger behalten. Nur exklusiv verfügbare
    // Szenen wiederverwenden, niemals einen noch sichtbaren Frame ändern.
    fn scene(&mut self, px: [u32; 2]) -> Arc<Scene> {
        let mut scene = self.last_scene.take().unwrap_or_default();
        if Arc::get_mut(&mut scene).is_none() {
            scene = Arc::default();
        }
        let sc = Arc::get_mut(&mut scene).unwrap();
        sc.views.clear();
        sc.ships.clear();
        sc.glows.clear();
        for batch in &mut sc.sparks { batch.clear(); }
        sc.time = self.time;
        sc.flash = if self.save.reduced_motion { 0.0 } else { self.flash };
        sc.fade = self.fade;
        sc.quality = self.save.quality;
        sc.style = self.save.style;
        sc.showroom = false;
        if self.screen.front() {
            self.arcade.scene(sc, px, &self.course, &self.nozzles, &self.save);
        } else {
            self.fill_scene(px, sc);
        }
        self.last_scene = Some(scene.clone());
        scene
    }

    fn fill_scene(&self, px: [u32; 2], sc: &mut Scene) {
        let (w, h) = (px[0] as i32, px[1] as i32);
        if self.screen.browser() {
            if self.screen == Screen::Course {
                self.course.scene(sc, px);
            }
            return;
        }
        if self.screen.hangar() {
            self.hangar.scene(
                sc,
                px,
                &self.save,
                self.mode == Mode::Duel,
                self.screen == Screen::Tune,
                &self.nozzles,
            );
            return;
        }
        let Some(r) = &self.race else { return };
        if self.screen == Screen::Results {
            if self.stage.awards() { self.award_scene(sc, px); }
            return;
        }
        let split = self.cams.len() == 2;
        let mut engines = [effects::EngineLight::default(); 30];
        for (i, s) in r.ships.iter().enumerate() {
            if s.state == State::Out {
                // Platz halten, damit die Nummern stimmen
                sc.ships.push(ShipDraw { craft: s.craft, model: Mat4::IDENTITY, hurt: 0.0, visible: false, edge: Default::default() });
                continue;
            }
            let p = &self.frame_poses[i];
            let hurt = s.last_hit.map_or(0.0, |(_, t)| (1.0 - (r.time - t) * 4.0).clamp(0.0, 1.0));
            sc.ships.push(ShipDraw { craft: s.craft, model: model(p.right, p.up, p.fwd, p.pos), hurt, visible: true, edge: self.motion[i].edge() });
            engines[i] = self.motion[i].engine(s, &self.save);
            sc.glows.push((p.pos - p.fwd * 4.0 + p.up * 0.4, engines[i].light * if s.boost_t > 0. { 1.7 } else { 1.2 }, engines[i].color));
        }
        if self.save.effects.collisions { sc.glows.extend(self.show.lights()); }
        // Der Rand wirft sein Licht auf Bahn und Nachbarn
        for (i, p) in self.frame_poses.iter().enumerate().filter(|(i, _)| r.ships[*i].active()) {
            for (c, side) in self.motion[i].edge().into_iter().zip([-1.0, 1.0]) {
                if c != Vec3::ZERO { sc.glows.push((p.pos + p.right * (side * 3.0) + p.up * 0.2, 0.7, c)); }
            }
        }
        if let (Some((c, g)), true) = (&self.ghost, r.time > 0.0) {
            if let Some([s, x, h, yaw]) = ghost_sample(g, r.time) {
                let (p, t, n, rr) = surface(&r.track, s, x, h + 0.55);
                let (sy, cy) = yaw.sin_cos();
                let fw = (t * cy + rr * sy).normalize();
                sc.ships.push(ShipDraw { craft: *c, model: model(fw.cross(n).normalize(), n, fw, p), hurt: -1.0, visible: true, edge: Default::default() });
            }
        }
        if let Some(view) = self.intro_view(r, [0, 0, w, h]) {
            sc.flash = 0.;
            sc.views.push(view);
            return;
        }
        for (v, c) in self.cams.iter().enumerate() {
            let rect = if split { if v == 0 { [0, h - h / 2 + 1, w, h / 2 - 1] } else { [0, 0, w, h / 2 - 1] } } else { [0, 0, w, h] };
            let (cam, fwd, up, flow, warn, focus, skip) = if c.watching {
                (c.pos, c.fwd, c.up, Vec3::ZERO, 0., c.pos + c.fwd * 36., None)
            } else {
                let i = self.me(v);
                let s = &r.ships[i];
                let racing = s.active() && (s.finish.is_none() || self.auto) && r.time >= 0.0;
                let fx = self.motion[i].camera(&self.save, racing);
                let sh = if self.save.reduced_motion { 0.0 } else { c.shake * c.shake * 0.19 };
                let t = self.time;
                let rr = c.fwd.cross(c.up).normalize();
                let cam = c.pos + rr * (t * 71.0).sin() * sh + c.up * (t * 93.0).cos() * sh;
                let pitch = if s.finish.is_some() && !self.auto || !s.active() { 0.0 } else { [0.10, 0.14, 0.02][self.save.cam.min(2)] };
                let fwd = (c.fwd - c.up * (pitch - fx.pitch)).normalize();
                let up = (c.up + rr * (fx.bank + (t * 57.0).sin() * sh * 0.07)).normalize();
                let skip = (self.save.cam == 2 && s.active() && s.finish.is_none()).then_some(i);
                let warn = if s.active() && s.energy < 25.0 && s.finish.is_none() { (1.0 - s.energy / 25.0) * if self.save.reduced_motion { 0.55 } else { 0.6 + 0.4 * (t * 9.0).sin() } } else { 0.0 };
                let focus = s.vs.max(0.0) * 0.12 + 30.0;
                let focus = r.track.at(s.s + focus).pos.lerp(c.pos, 0.35);
                (cam, fwd, up, fx.flow, warn, focus, skip)
            };
            let fov = c.fov;
            if sc.sparks.len() == v { sc.sparks.push(Vec::with_capacity(2048)); }
            let sp = &mut sc.sparks[v];
            let mut view = effects::ViewFx::new(&self.save, cam, fwd);
            view.up = up;
            // Rauch zuerst, Leuchtendes darüber
            self.show.draw(&view, true, self.save.effects.collisions, sp);
            let vel = if c.watching { Vec3::ZERO } else { let s = &r.ships[self.me(v)]; r.track.at(s.s).t * s.vs };
            self.show.weather(r.track.env, &view, vel, r.time + 10., &self.save, sp);
            if !self.save.reduced_motion { self.show.lightning(&view, sp); }
            self.start_lights(r.time, &view, sp);
            for (k, ship) in r.ships.iter().enumerate() {
                if skip == Some(k) || !ship.active() { continue; }
                self.motion[k].draw(&view, &self.frame_poses[k], &self.nozzles[ship.craft],
                    engines[k], (r.time + r.lag) * 22.0 + k as f32, self.wide[ship.craft], sp);
            }
            self.show.draw(&view, false, self.save.effects.collisions, sp);
            for particle in &self.parts {
                view.particle(sp, particle, self.save.effects.collisions);
            }
            sc.views.push(View { cam, fwd, up, fov: if split { fov * 0.74 } else { fov }, rect, flow, warn, focus, skip });
        }
    }

    // ------------------------------------------------------------ Anzeigen

    fn race_hud(&mut self, k: &Ink, full: Rect) {
        if self.cams.len() == 2 {
            let y = full.center().y;
            let k2 = Ink { p: k.p, k: k.k * 0.66 };
            self.hud(&k2, Rect::from_min_max(full.min, pos2(full.right(), y - 1.0)), 0);
            self.hud(&k2, Rect::from_min_max(pos2(full.left(), y + 1.0), full.max), 1);
            k.p.rect_filled(Rect::from_min_max(pos2(full.left(), y - 2.0), pos2(full.right(), y + 2.0)), 0.0, INK);
        } else {
            self.hud(k, full, 0);
        }
    }

    fn classic_hud(&self, k: &Ink, graphics: &Ink, full: Rect, h: usize, background: f32) {
        let Some(r) = &self.race else { return };
        let me = &r.ships[self.me(h)];
        let c = &CRAFTS[me.craft];
        let z = k.k;
        let m = 26.0 * z;
        let shade = 120.0 * z;
        graphics.fade_y(Rect::from_min_size(full.min, vec2(full.width(), shade)), a(INK, 0.55 * background), a(INK, 0.0));
        graphics.fade_y(Rect::from_min_max(pos2(full.left(), full.bottom() - shade), full.max), a(INK, 0.0), a(INK, 0.62 * background));
        let clock = me.finish.unwrap_or(r.time.max(0.0));
        // Platz
        let tl = full.min + vec2(m, m * 0.6);
        match r.mode {
            Mode::Time => {
                let rec = self.record_key().and_then(|q| self.save.records.get(&q));
                let b = rec.and_then(|e| e.time_trial_best());
                let label = if rec.is_some_and(|e| e.time_trial.is_none()) && b.is_some() {
                    format!("~{}", time(b.unwrap_or_default()))
                } else { b.map_or("noch keine".into(), time) };
                k.text(tl + vec2(0.0, 6.0 * z), Align2::LEFT_TOP, "Bestzeit", W::Medium, 22.0, DIM);
                k.slant(tl + vec2(0.0, 28.0 * z), Align2::LEFT_TOP, &label, W::Bold, 38.0, PAPER);
                if me.finish.is_none() && me.active() {
                    if let Some([progress, ..]) = self.ghost.as_ref().and_then(|(_, g)| ghost_sample(g, r.time)) {
                        let gap = me.progress(r.track.len) - progress;
                        let text = if gap.abs() < 1.0 { "Gleichauf mit Geist".to_string() }
                            else { format!("{:.0} m {} Geist", gap.abs(), if gap > 0.0 { "vor" } else { "hinter" }) };
                        k.text(tl + vec2(0.0, 76.0 * z), Align2::LEFT_TOP, &text, W::Bold, 23.0, if gap >= 0.0 { MINT } else { GOLD });
                    }
                }
            }
            Mode::Knockout => {
                let q = k.slant(tl, Align2::LEFT_TOP, &me.kos.to_string(), W::Black, 92.0, GOLD);
                k.text(pos2(q.right() + 10.0 * z, q.bottom() - 18.0 * z), Align2::LEFT_BOTTOM, "abgeräumt", W::Medium, 26.0, PAPER);
            }
            _ => {
                let q = k.slant(tl, Align2::LEFT_TOP, &me.place.to_string(), W::Black, 92.0, if me.place <= 3 { GOLD } else { PAPER });
                k.text(pos2(q.right() + 8.0 * z, q.bottom() - 18.0 * z), Align2::LEFT_BOTTOM, &format!("von {}", r.ships.len()), W::Medium, 26.0, PAPER);
                // Abstand nach vorn
                if me.place > 1 && me.finish.is_none() {
                    let o = &r.ships[r.order[me.place - 2]];
                    let d = (o.progress(r.track.len) - me.progress(r.track.len)) / me.vs.max(60.0);
                    if o.finish.is_none() && o.active() {
                        k.text(pos2(tl.x + 4.0 * z, q.bottom() - 4.0 * z), Align2::LEFT_TOP, &format!("{}, {:.1} s vor dir", CRAFTS[o.craft].name, d.max(0.0)).replace('.', ","), W::Medium, 21.0, DIM);
                    }
                }
            }
        }
        // Runde und Zeit
        let tr = pos2(full.right() - m, full.top() + m * 0.7);
        if r.mode == Mode::Knockout {
            k.slant(tr, Align2::RIGHT_TOP, &time(r.hunt.left), W::Bold, 46.0, if r.hunt.left < 10.0 { RED } else { PAPER });
            k.text(tr + vec2(0.0, 48.0 * z), Align2::RIGHT_TOP, "Restzeit", W::Medium, 22.0, DIM);
        } else {
            k.slant(tr, Align2::RIGHT_TOP, &time(clock), W::Bold, 46.0, PAPER);
            k.text(tr + vec2(0.0, 48.0 * z), Align2::RIGHT_TOP, &format!("Runde {} von {}", me.lap.clamp(1, r.laps), r.laps), W::Bold, 25.0, PAPER);
            if me.active() && me.finish.is_none() && me.lap_start >= 0.0 {
                k.text(pos2(tr.x, tr.y + (78.0 + 23.0 * me.laps.len().min(3) as f32) * z), Align2::RIGHT_TOP,
                    &format!("Aktuell {}", time((r.time - me.lap_start).max(0.0))), W::Medium, 20.0, PAPER);
            }
            for (i, l) in me.laps.iter().take(3).enumerate() {
                k.text(tr + vec2(0.0, (78.0 + 23.0 * i as f32) * z), Align2::RIGHT_TOP, &time(*l), W::Medium, 20.0, DIM);
            }
        }
        // Energie und Boost
        let bl = pos2(full.left() + m, full.bottom() - m);
        let e = me.energy / 100.0;
        let col = if e < 0.25 { RED } else if e < 0.5 { GOLD } else { MINT };
        let bar = Rect::from_min_max(pos2(bl.x, bl.y - 24.0 * z), pos2(bl.x + 330.0 * z, bl.y));
        graphics.bar(bar, e, col);
        let ready = me.lap > 1;
        k.text(bar.left_top() - vec2(-6.0 * z, 5.0 * z), Align2::LEFT_BOTTOM, "Energie", W::Bold, 23.0, PAPER);
        let (t, tc) = if me.boost_t > 0.0 { ("Boost", RED) } else if me.charge { ("lädt", MINT) } else if me.draft { ("Windschatten", GOLD) } else if ready && me.energy > BOOST_COST + 1.0 { ("Boost bereit", PAPER) } else if ready { ("Boost: Energie fehlt", RED) } else { ("Boost ab Runde 2", DIM) };
        k.text(bar.right_top() - vec2(0.0, 5.0 * z), Align2::RIGHT_BOTTOM, t, W::Medium, 23.0, tc);
        if me.drift > 0.0 && me.finish.is_none() {
            let drift = Rect::from_min_size(bar.left_top() - vec2(0.0, 53.0 * z), vec2(330.0 * z, 7.0 * z));
            graphics.bar(drift, (me.drift / 0.4).clamp(0.0, 1.0), if me.drift > 0.4 { GOLD } else { MINT });
            k.text(drift.left_top() - vec2(0.0, 4.0 * z), Align2::LEFT_BOTTOM,
                if me.drift > 0.4 { "Driftschub: Luftbremse loslassen" } else { "Driftschub lädt" }, W::Medium, 21.0, PAPER);
        }
        // Tempo
        let br = pos2(full.right() - m, full.bottom() - m * 0.45);
        let u = k.text(br - vec2(0.0, 15.0 * z), Align2::RIGHT_BOTTOM, "km/h", W::Medium, 27.0, DIM);
        k.slant(pos2(u.left() - 9.0 * z, br.y), Align2::RIGHT_BOTTOM, &thousands(me.kmh() as u32), W::Black, 88.0, if me.boost_t > 0.0 || me.pad_t > 0.0 { GOLD } else { PAPER });
        k.text(pos2(br.x, br.y - 108.0 * z), Align2::RIGHT_BOTTOM, c.name, W::Medium, 22.0, DIM);
        // Karte
        if self.save.hud.minimap && self.map.len() > 2 {
            let sz = if self.cams.len() == 2 { 105.0 } else { 150.0 } * z;
            let at = pos2(full.right() - m - sz * 1.25, full.bottom() - m - 128.0 * z - sz);
            let f = fit(&self.map, Rect::from_min_size(at, vec2(sz * 1.25, sz)));
            let mut line: Vec<Pos2> = self.map.iter().map(|p| f(*p)).collect();
            line.push(line[0]);
            graphics.p.add(egui::Shape::line(line.clone(), Stroke::new(6.0 * z, a(INK, 0.6))));
            graphics.p.add(egui::Shape::line(line, Stroke::new(2.4 * z, a(PAPER, 0.85))));
            for (i, s) in r.ships.iter().enumerate().rev() {
                if s.state == State::Out {
                    continue;
                }
                let q = r.track.at(s.s).pos;
                let q = f(glam::Vec2::new(q.x, q.z));
                match s.human {
                    Some(x) => {
                        graphics.p.circle(q, 6.0 * z, if x == h { RED } else { MINT }, Stroke::new(2.0 * z, INK));
                    }
                    None if r.order[0] == i => {
                        graphics.p.circle_filled(q, 4.0 * z, GOLD);
                    }
                    None => {
                        graphics.p.circle_filled(q, 2.4 * z, a(PAPER, 0.7));
                    }
                }
            }
        }
    }

    fn countdown(&self, k: &Ink, graphics: &Ink, full: Rect, h: usize) {
        let Some(r) = &self.race else { return };
        let z = k.k;
        let reduced = self.save.reduced_motion || !self.save.hud.animations;
        let mid = full.center() - vec2(0.0, full.height() * 0.17);
        if self.signal(k, graphics, full, h, r) { return; }
        if self.save.hud.messages && let Some(n) = &self.notes[h] {
            let q = if reduced { 1.0 } else { ((2.4 - n.t) * 2.5).clamp(0.0, 1.0) * (n.t * 8.0).min(1.0) };
            if self.save.hud.style != crate::save::HudStyle::Classic {
                hud::message(k, graphics, full, n, q, self.save.hud.background_opacity as f32 / 100.0);
                return;
            }
            k.slant(mid, Align2::CENTER_CENTER, &n.text, W::Black, 74.0, a(n.col, q));
            if !n.sub.is_empty() {
                k.text(mid + vec2(0.0, 52.0 * z), Align2::CENTER_CENTER, &n.sub, W::Bold, 29.0, a(PAPER, q));
            }
        }
    }

    fn click(&self, ctx: &egui::Context, r: Rect) -> (bool, bool) {
        ctx.input(|i| {
            let over = i.pointer.hover_pos().is_some_and(|p| r.contains(p));
            let moved = i.pointer.delta().length() > 0.0;
            (over && moved, over && self.options.allows_click(i))
        })
    }

    /// Senkrechte Auswahlliste; liefert den bestätigten Eintrag.
    fn list(&mut self, ctx: &egui::Context, k: &Ink, at: Pos2, w: f32, items: &[String], n: Nav, size: f32) -> Option<usize> {
        let len = items.len();
        if n.dy != 0 {
            self.sel = (self.sel as i32 + n.dy).rem_euclid(len as i32) as usize;
            self.audio.play(Sfx::Click, 0.8, 0.0);
        }
        self.sel = self.sel.min(len - 1);
        let mut hit = n.ok.then_some(self.sel);
        let lh = size * 1.32 * k.k;
        for (i, s) in items.iter().enumerate() {
            let r = Rect::from_min_size(at + vec2(0.0, i as f32 * lh), vec2(w * k.k, lh * 0.94));
            let (over, click) = self.click(ctx, r);
            if over && self.sel != i {
                self.sel = i;
                self.audio.play(Sfx::Click, 0.5, 0.0);
            }
            if click {
                self.sel = i;
                hit = Some(i);
            }
            let on = self.sel == i;
            if on {
                k.skew(r, RED);
            }
            let p = r.left_center() + vec2(18.0 * k.k, 0.0);
            if on {
                k.text(p, Align2::LEFT_CENTER, s, W::Black, size, INK);
            } else {
                k.slant(p, Align2::LEFT_CENTER, s, W::Bold, size, PAPER);
            }
        }
        if hit.is_some() {
            self.audio.play(Sfx::Pick, 1.0, 0.0);
        }
        hit
    }

    fn foot(&self, k: &Ink, full: Rect, s: &str) {
        k.text(pos2(full.left() + 56.0 * k.k, full.bottom() - 26.0 * k.k), Align2::LEFT_BOTTOM, s, W::Medium, 22.0, DIM);
    }

    fn menu_help(&mut self, k: &Ink, full: Rect, n: Nav) {
        let z = k.k;
        k.p.rect_filled(full, 0.0, a(INK, 0.78));
        let x = full.left() + 56.0 * z;
        k.slant(pos2(x, full.top() + 26.0 * z), Align2::LEFT_TOP, "Steuerung", W::Black, 58.0, PAPER);
        let cols = [0.0, 210.0, 510.0, 810.0];
        let rows = [
            ["", "Allein / Spieler 1", "Spieler 2", "Gamepad"],
            ["Gas", "Pfeil hoch oder W", "Pfeil hoch", "A / Kreuz, RT"],
            ["Bremse", "Pfeil runter oder S", "Pfeil runter", "X / Viereck, LT"],
            ["Lenken", "Pfeile oder A, D", "Pfeile", "Linker Stick"],
            ["Boost", "Leertaste", "Enter", "B / Kreis"],
            ["Luftbremse", "Q und E", "Komma und Punkt", "LB und RB"],
            ["Rammen", "Q oder E doppelt", "Komma/Punkt doppelt", "LB oder RB doppelt"],
            ["Drehangriff", "F", "Minus", "Y / Dreieck"],
            ["Nase im Flug", "Runter hebt, Umschalt senkt", "Runter hebt, M senkt", "Linker Stick"],
            ["Kamera, Look", "C, V", "", ""],
            ["Pause", "Esc", "Esc", "Start"],
        ];
        for (j, r) in rows.iter().enumerate() {
            let y = full.top() + (128.0 + 40.0 * j as f32) * z;
            for (i, s) in r.iter().enumerate() {
                let (w, c) = if j == 0 { (W::Bold, GOLD) } else if i == 0 { (W::Bold, PAPER) } else { (W::Medium, PAPER) };
                k.text(pos2(x + cols[i] * z, y), Align2::LEFT_CENTER, s, w, 29.0, c);
            }
        }
        let y = full.top() + 580.0 * z;
        for (i, s) in ["Luftbremse mit Lenken zieht dich um enge Kurven, Loslassen gibt Schub. Leuchtet dein Rand, schadet er Gegnern.",
            "Nase hoch fliegt weiter, Nase runter ist schneller. Kurz vor dem Aufsetzen Nase hoch: saubere Landung mit Schub.",
            "Ab Runde 2 kostet jeder Boost Energie. Grüne Streifen laden sie auf. Wo die Kante rot blinkt, fehlt die Bande.",
            "Klänge: MuldjordKit von Lars Muldjord (DrumGizmo), CC BY 4.0, bearbeitet. Gitarren und Bass: Karoryfer Samples, CC0."].iter().enumerate() {
            k.text(pos2(x, y + 32.0 * i as f32 * z), Align2::LEFT_CENTER, s, W::Medium, 25.0, DIM);
        }
        self.foot(k, full, "Esc zurück");
        if n.back || n.ok {
            self.go(Screen::Main);
        }
    }

    fn menu_records(&mut self, k: &Ink, full: Rect, n: Nav) {
        let z = k.k;
        k.p.rect_filled(full, 0.0, a(INK, 0.78));
        let x = full.left() + 56.0 * z;
        k.slant(pos2(x, full.top() + 26.0 * z), Align2::LEFT_TOP, "Bestzeiten", W::Black, 58.0, PAPER);
        let c = [0.0, 275.0, 565.0, 745.0, 925.0];
        for (i, s) in ["Strecke", "Ort", "Rennen", "Runde", "Zeitfahren"].iter().enumerate() {
            k.text(pos2(x + c[i] * z, full.top() + 128.0 * z), Align2::LEFT_CENTER, s, W::Bold, 26.0, GOLD);
        }
        for (i, t) in TRACKS.iter().enumerate() {
            let y = full.top() + (168.0 + 42.0 * i as f32) * z;
            let e = self.save.records.get(&rec_key(t.name));
            let f = |v: Option<f32>| v.map_or("offen".to_string(), time);
            let (a1, b1) = (e.and_then(|e| e.race), e.and_then(|e| e.lap));
            k.text(pos2(x, y), Align2::LEFT_CENTER, t.name, W::Bold, 31.0, PAPER);
            k.text(pos2(x + c[1] * z, y), Align2::LEFT_CENTER, t.place, W::Medium, 27.0, DIM);
            k.text(pos2(x + c[2] * z, y), Align2::LEFT_CENTER, &f(a1), W::Bold, 29.0, if a1.is_some() { PAPER } else { DIM });
            k.text(pos2(x + c[3] * z, y), Align2::LEFT_CENTER, &f(b1), W::Bold, 29.0, if b1.is_some() { PAPER } else { DIM });
            let tt = e.and_then(|e| e.time_trial_best());
            let tt_label = if e.is_some_and(|e| e.time_trial.is_none()) && tt.is_some() { format!("~{}", f(tt)) } else { f(tt) };
            k.text(pos2(x + c[4] * z, y), Align2::LEFT_CENTER, &tt_label, W::Bold, 26.0, if tt.is_some() { PAPER } else { DIM });
        }
        let ko = self.save.cups.get(HUNT_KEY).copied().unwrap_or(0);
        let old = self.save.cups.get("Abräumer").map_or(String::new(), |n| format!("   (früher in 150 s: {n})"));
        k.text(pos2(x, full.top() + 690.0 * z), Align2::LEFT_CENTER, &format!("Abräumer: {ko} Gegner in einem Lauf{old}"), W::Bold, 28.0, PAPER);
        self.foot(k, full, "Esc zurück");
        if n.back || n.ok {
            self.go(Screen::Main);
        }
    }
}

fn model(r: Vec3, u: Vec3, f: Vec3, p: Vec3) -> Mat4 {
    Mat4::from_cols(r.extend(0.0), u.extend(0.0), f.extend(0.0), p.extend(1.0))
}

/// Welche der fünf Startlampen brennen: 3 außen, 2 dazu, 1 alle. Beim Start alle in Grün.
fn start_lamps_lit(time: f32) -> [bool; 5] {
    let n = (-time).ceil();
    std::array::from_fn(|k| n <= [3., 2., 1., 2., 3.][k])
}

/// Zur Kamera gedrehte Fläche. `kind` wählt die Form im Shader: 0 Schein, 1 Flamme, 2 Ring,
/// 3 Rauch, 4 Linsenstrich, 5 Düsenfeuer. `seed` 0 bis 7 variiert das Muster.
#[allow(clippy::too_many_arguments)]
fn sprite(o: &mut Vec<Spark>, cam: Vec3, c: Vec3, ax: Vec3, w: f32, col: Vec3, al: f32, kind: u32, seed: u32) {
    let side = ax.cross(cam - c).normalize_or_zero() * w;
    let v = |p: Vec3, x: f32, y: f32| Spark { p: p.into(), uv: [x + 4. * kind as f32, y + 4. * seed as f32], c: [col.x, col.y, col.z, al] };
    let q = [v(c - ax - side, -1., -1.), v(c - ax + side, 1., -1.), v(c + ax + side, 1., 1.), v(c + ax - side, -1., 1.)];
    o.extend([q[0], q[1], q[2], q[0], q[2], q[3]]);
}

fn quad(o: &mut Vec<Spark>, cam: Vec3, c: Vec3, ax: Vec3, w: f32, col: Vec3, al: f32) {
    sprite(o, cam, c, ax, w, col, al, 0, 0);
}

fn flame(o: &mut Vec<Spark>, cam: Vec3, p: Vec3, d: Vec3, r: f32, pw: f32, c: Vec3) {
    let l = r * 7.6 * pw;
    sprite(o, cam, p + d * l * 0.5, d * l * 0.5, r * 1.9, c * 4.2, 1.0, 1, 0);
    quad(o, cam, p + d * l * 0.2, d * l * 0.3, r * 0.8, c + Vec3::splat(2.2), 1.6);
    let v = (cam - p).normalize_or(Vec3::Y);
    let u = v.any_orthonormal_vector();
    let size = r * (2.3 + 1.0 * pw);
    sprite(o, cam, p + v * 0.15, u * size, size, c * 1.5, 0.75 * pw, 5, 0);
}

impl eframe::App for App {
    fn clear_color(&self, _: &egui::Visuals) -> [f32; 4] {
        [0.03, 0.06, 0.07, 1.0]
    }

    /// Läuft auch bei minimiertem Fenster. Lobby und Netzwerkrennen dürfen dann nicht stehen bleiben.
    fn logic(&mut self, ctx: &egui::Context, _: &mut eframe::Frame) {
        let hidden = !std::mem::take(&mut self.drawn);
        self.poll_online();
        if self.online.on() {
            if hidden {
                self.loaded();
                self.pend = [Input::default(); 2];
                if self.screen != Screen::Results {
                    self.run_online();
                }
            }
            ctx.request_repaint();
        }
    }

    fn on_exit(&mut self, _: Option<&eframe::glow::Context>) {
        self.options.finish(&self.save);
    }

    fn raw_input_hook(&mut self, _: &egui::Context, raw: &mut egui::RawInput) {
        self.tick += 1;
        for (t, k) in &self.script {
            // jede Taste drei Bilder lang halten, W bleibt gedrückt
            let up = if *k == Key::W { u32::MAX } else { t + 3 };
            if self.tick == *t || self.tick == up {
                raw.events.push(egui::Event::Key { key: *k, physical_key: None, pressed: self.tick == *t, repeat: false, modifiers: Default::default() });
            }
        }
    }

    fn ui(&mut self, ui: &mut egui::Ui, _: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        let sim_dt = simulation_delta(ctx.input(|i| i.unstable_dt));
        let dt = sim_dt.clamp(0.0005, 0.1);
        // Ein Netzwerkrennen läuft weiter, auch wenn hier das Menü offen ist
        if !self.paused || self.online.on() {
            self.time += dt;
        }
        let full = ctx.content_rect();
        self.drawn = true;
        let mut nav = self.nav(&ctx);

        self.loaded();
        if matches!(self.screen, Screen::Help | Screen::Records)
            && ctx.input(|i| i.focused && i.pointer.secondary_pressed()) {
            nav.back = true;
        }
        // Titel und Demo konsumieren die Eingabe vor globalen Kürzeln.
        let in_title = self.screen == Screen::Title;
        if self.screen.front() {
            self.front_input(&ctx, full, &mut nav, dt);
        }
        if !in_title && !matches!(self.screen, Screen::Title | Screen::Online) && !self.arcade.suppress(self.screen) && ctx.input(|i| {
            if self.screen == Screen::Options {
                self.options.allows_shortcut(i, nav) && options::pressed(i, Key::V)
            } else {
                options::pressed(i, Key::V)
            }
        }) {
            self.save.style = (self.save.style + 1) % 4;
            if self.shot.is_none() { self.save.store(); }
            for h in 0..self.cams.len().min(2) {
                self.note(h, STYLES[self.save.style], "Look, V wechselt weiter".into(), PAPER);
            }
        }
        let racing = self.screen == Screen::Race && self.race.is_some();
        let mut just_paused = false;
        let intro = self.stage.intro();
        let focused = ctx.input(|i| i.focused) || self.shot.is_some() && self.auto || self.online.demo();
        let click = ctx.input(|i| i.pointer.primary_pressed());
        if racing && !self.stage.block_south.is_empty() {
            self.stage.block_south.retain(|id| self.pads.as_ref().is_some_and(|g|
                g.gamepads().any(|(i,p)| i == *id && p.is_pressed(gilrs::Button::South))));
        }
        if racing && !self.paused {
            // Im Vorspann ist Pad-Start wie Süd eine Bestätigung, Escape bleibt Pause.
            if (!focused || nav.start && !(intro && nav.ok)) && !self.stage.closed {
                self.paused = true;
                self.reset_input();
                just_paused = true;
                self.sel = 0;
            } else if intro {
                if nav.ok { self.stage.capture_confirm(&self.pads); }
                self.stage.advance(sim_dt, nav.ok || click, nav.tab);
                if nav.ok || click || nav.tab { self.audio.play(Sfx::Click, 0.7, 0.); }
                nav = Nav::default();
            } else {
                if self.stage.closed && focused && (nav.ok || click) {
                    self.stage.skip_finish = true;
                    nav = Nav::default();
                } else {
                    self.drive_input(&ctx);
                }
                if ctx.input(|i| options::pressed(i, Key::C)) {
                    self.save.cam = (self.save.cam + 1) % 3;
                    if self.shot.is_none() { self.save.store(); }
                    self.cams.iter_mut().filter(|c| !c.watching).for_each(|c| c.fresh = true);
                }
            }
        }
        let presenting = self.screen.hangar() || self.screen.browser() || self.screen == Screen::Results;
        let still = self.paused && !self.online.on() || presenting || intro || self.race.is_none();
        if !still {
            effects::advance(&mut self.parts, sim_dt);
            self.run(sim_dt);
            for n in &mut self.notes {
                if let Some(q) = n {
                    q.t += sim_dt;
                    if q.t > 2.4 {
                        *n = None;
                    }
                }
            }
        }
        if !presenting {
            self.update_poses();
            if !still {
                self.trail_update();
                self.show_update(sim_dt);
                self.cameras(dt);
            } else if self.cams.iter().any(|cam| cam.fresh) {
                self.cameras(0.0);
            }
        }
        self.fade = (self.fade + dt * 2.5).min(1.0);
        // Wetterleuchten
        self.flash = (self.flash - dt * 5.0).max(0.0);
        let storm = self.race.as_ref().is_some_and(|r| r.track.env == Env::Storm);
        if storm && !still && self.rng.next() < dt * 0.35 {
            self.flash = self.rng.range(0.5, 1.4);
            self.show.strike();
        }

        // Ton
        let mut eng = Engine::default();
        let mut song = 0;
        if let Some(r) = &self.race {
            song = env_song(r.track.env);
            let s = &r.ships[self.me(0)];
            let vs = s.vs;
            eng = Engine {
                speed: s.vs / 290.0,
                gas: s.gas,
                on: s.active() && !still && self.screen == Screen::Race,
                boost: s.boost_t > 0.0 || s.pad_t > 0.0,
                charge: s.charge,
                slide: ((s.slip.abs() - 8.0) / 40.0).clamp(0.0, 1.0),
                air: s.h > 0.4,
                scrape: sound::scraping(&r.track, s).0,
                side: sound::scraping(&r.track, s).1,
                place: sound::place(&r.track, s),
            };
            if eng.on {
                let cues = self.ear.listen(&r.track, s, dt);
                if cues.portal { self.audio.play(Sfx::Portal, (s.vs / 260.0).clamp(0.3, 1.0), 0.0); }
                if cues.ignite { self.audio.play(Sfx::Ignite, 0.9, 0.0); }
            }
            // Gegner, die nah vorbeiziehen, rauschen hörbar vorbei
            let me = self.me(0);
            for (j, o) in r.ships.iter().enumerate().filter(|(j, o)| !still && *j != me && o.active()) {
                let d = r.track.delta(s.s, o.s);
                let was = std::mem::replace(&mut self.gaps[j], d);
                if eng.on && was * d < 0.0 && was.abs() < 30.0 && (o.x - s.x).abs() < 14.0 && (o.vs - vs).abs() > 5.0 {
                    self.audio.play(Sfx::Pass, ((o.vs - vs).abs() / 45.0).clamp(0.25, 1.0), ((o.x - s.x) / 8.0).clamp(-1.0, 1.0));
                }
            }
            if s.active() && s.energy < 22.0 && s.finish.is_none() && !still && (self.time * 2.2).fract() < dt * 2.2 {
                self.audio.play(Sfx::Warn, 1.0, 0.0);
            }
        }
        self.audio.engine(eng);
        self.audio.duck(if self.paused { 1.0 } else { 0.0 });
        self.audio.music(song);

        // Bild
        let ppp = ctx.pixels_per_point();
        let px = [(full.width() * ppp).round() as u32, (full.height() * ppp).round() as u32];
        let p = ctx.layer_painter(egui::LayerId::background());
        let next = if self.screen.browser() {
            self.prepare_browser(&ctx, full, nav, dt);
            self.hangar.background(&p, full);
            None
        } else if self.screen.hangar() {
            self.hangar.background(&p, full);
            self.prepare_hangar(&ctx, full, dt)
        } else {
            None
        };
        let scene = self.scene(px);
        let clear = std::mem::take(&mut self.arcade.discard);
        if clear && scene.views.is_empty() {
            self.gpu.lock().unwrap().pending = None;
        }
        if !scene.views.is_empty() || clear {
            let gpu = self.gpu.clone();
            p.add(egui::PaintCallback {
                rect: full,
                callback: Arc::new(egui_glow::CallbackFn::new(move |_, painter| {
                    let mut g = gpu.lock().unwrap();
                    let gl = painter.gl();
                    if clear { g.r.clear_world(gl); }
                    if scene.views.is_empty() { return; }
                    if let Some(w) = g.pending.take() {
                        g.r.set_world(gl, &w);
                    }
                    g.r.render(gl, &scene, painter.intermediate_fbo());
                })),
            });
        } else if !self.screen.browser() {
            p.rect_filled(full, 0.0, INK);
        }
        let z = (full.height() / 800.0).min(full.width() / 1180.0);
        let k = Ink { p: &p, k: z };
        if self.loading.is_some() && self.screen == Screen::Race {
            let q = self.time * 1.6;
            k.slant(full.center(), Align2::CENTER_CENTER, "Strecke wird aufgebaut", W::Black, 54.0, PAPER);
            for i in 0..5 {
                let on = (q * 4.0) as i32 % 5 == i;
                let r = Rect::from_center_size(full.center() + vec2((i as f32 - 2.0) * 44.0 * z, 58.0 * z), vec2(38.0 * z, 12.0 * z));
                k.skew(r, if on { RED } else { a(PAPER, 0.25) });
            }
        }
        match self.screen {
            Screen::Title | Screen::Main => self.paint_front(&ctx, &k, full),
            Screen::Craft | Screen::Tune => {
                self.paint_hangar(&p, full);
                if let Some(screen) = next {
                    self.go(screen);
                }
            }
            Screen::Course | Screen::Setup => self.paint_browser(&p, full),
            Screen::Options => {
                if self.paused {
                    self.race_hud(&k, full);
                }
                self.menu_options(&ctx, &k, full, nav);
            }
            Screen::Help => self.menu_help(&k, full, nav),
            Screen::Records => self.menu_records(&k, full, nav),
            Screen::Results => self.results(&ctx, &k, full, nav, sim_dt),
            Screen::Online => self.paint_online(&ctx, &k, full, nav, dt),
            Screen::Race if self.race.is_some() => {
                if self.stage.intro() {
                    self.broadcast(&k, full);
                } else if self.provisional() {
                    self.board(&k, full, true);
                } else {
                    self.paint_tags(&k, full);
                    self.race_hud(&k, full);
                }
                if self.paused {
                    self.pause(&ctx, &k, full, (!just_paused).then_some(nav));
                }
            }
            Screen::Race => {}
        }

        // Prüfbild
        if self.screen != Screen::Race || self.race.is_some() || self.shot.is_none() {
            self.frames += 1;
        }
        let ready = match self.script.iter().map(|q| q.0).max() {
            Some(last) => self.tick == last + 60,
            None => self.frames == 120,
        };
        if let (Some(path), true) = (&self.shot, ready) {
            let (path, done) = (path.clone(), self.shot_done.clone());
            ctx.request_screenshot(move |img| {
                let raw: Vec<u8> = img.pixels().iter().flat_map(|c| [c.r(), c.g(), c.b()]).collect();
                if let Some(d) = path.parent() {
                    let _ = std::fs::create_dir_all(d);
                }
                if let Err(e) = image::save_buffer(&path, &raw, img.width() as u32, img.height() as u32, image::ColorType::Rgb8) {
                    eprintln!("Bild nicht gespeichert: {e}");
                }
                *done.lock().unwrap() = true;
            });
        }
        if *self.shot_done.lock().unwrap() {
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        }
        if self.screen.front() && !focused && self.shot.is_none() {
            ctx.request_repaint_after(std::time::Duration::from_millis(100));
        } else if self.screen.front() && self.arcade.still(&self.save) && self.shot.is_none() {
            ctx.request_repaint_after(std::time::Duration::from_millis(25));
        } else if self.screen.browser() && self.save.reduced_motion && self.shot.is_none() {
            ctx.request_repaint_after(std::time::Duration::from_millis(40));
        } else {
            ctx.request_repaint();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ghost_interpolates_continuous_progress() {
        let ghost = [[900.0, 0.0, 0.0, 0.0], [1000.0, 2.0, 1.0, 0.2]];
        let sample = ghost_sample(&ghost, 0.5 / 30.0).unwrap();
        assert_eq!(sample, [950.0, 1.0, 0.5, 0.1]);
        assert!(ghost_sample(&ghost, -1.0).is_none());
        assert!(ghost_sample(&ghost, 1.0).is_none());
    }
}
