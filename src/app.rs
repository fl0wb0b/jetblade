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
use std::collections::VecDeque;
use std::path::PathBuf;
use std::sync::mpsc::{Receiver, channel};
use std::sync::{Arc, Mutex};

pub const STYLES: [&str; 4] = ["Klar", "Plakat", "Beton", "Glas"];
const LEVELS: [&str; 3] = ["Novize", "Profi", "Meister"];

#[derive(Clone, Copy, PartialEq)]
enum Screen {
    Main,
    Craft(usize),
    Course,
    Race,
    Results,
    Records,
    Options,
    Help,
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
}

struct Cup {
    id: usize,
    race: usize,
    points: [u32; 30],
    tries: u32,
    counted: bool,
}

struct Cam {
    pos: Vec3,
    fwd: Vec3,
    up: Vec3,
    fov: f32,
    shake: f32,
    fresh: bool,
}

struct Note {
    text: String,
    sub: String,
    t: f32,
    col: Color32,
}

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
}

pub struct App {
    gpu: Arc<Mutex<Gpu>>,
    audio: Audio,
    pads: Option<gilrs::Gilrs>,
    save: Save,
    screen: Screen,
    sel: usize,
    main_sel: usize,
    course: usize,
    mode: Mode,
    race: Option<Race>,
    demo: bool,
    loading: Option<Receiver<(Arc<Track>, World)>>,
    cup: Option<Cup>,
    track_id: Option<usize>,
    random_seed: u32,
    paused: bool,
    acc: f32,
    time: f32,
    cams: Vec<Cam>,
    demo_cut: f32,
    parts: Vec<Particle>,
    trails: Vec<VecDeque<Vec3>>,
    nozzles: Vec<Vec<(Vec3, f32)>>,
    notes: [Option<Note>; 2],
    pend: [Input; 2],
    lean_tap: [(f32, f32); 2],
    lean_was: [f32; 2],
    pad_actions: [[bool; 2]; 2],
    frame_poses: Vec<Pose>,
    load_error: bool,
    stick_was: (i32, i32),
    ghost_rec: Vec<[f32; 4]>,
    ghost: Option<(usize, Vec<[f32; 4]>)>,
    end_t: f32,
    new_best: bool,
    map: Vec<glam::Vec2>,
    outlines: Vec<Vec<glam::Vec2>>,
    lens: Vec<f32>,
    flash: f32,
    /// Abstand zu jedem Gegner im letzten Bild
    gaps: [f32; 30],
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
        let mut app = App {
            gpu: Arc::new(Mutex::new(Gpu { r: Renderer::new(&gl), pending: None })),
            audio: Audio::new(!quiet),
            pads: if quiet { None } else { gilrs::Gilrs::new().ok() },
            save,
            screen: Screen::Main,
            sel: 0,
            main_sel: 0,
            course: 0,
            mode: Mode::Cup,
            race: None,
            demo: true,
            loading: None,
            cup: None,
            track_id: Some(0),
            random_seed: seed % 9973,
            paused: false,
            acc: 0.0,
            time: 0.0,
            cams: vec![],
            demo_cut: 0.0,
            parts: vec![],
            trails: vec![VecDeque::new(); 30],
            nozzles: CRAFTS.iter().map(|c| craft::build(c).nozzles).collect(),
            notes: [None, None],
            pend: [Input::default(); 2],
            lean_tap: [(0.0, -9.0); 2],
            lean_was: [0.0; 2],
            pad_actions: [[false; 2]; 2],
            frame_poses: Vec::new(),
            load_error: false,
            stick_was: (0, 0),
            ghost_rec: vec![],
            ghost: None,
            end_t: 0.0,
            new_best: false,
            map: vec![],
            outlines: tracks.iter().map(|t| t.outline(160)).collect(),
            lens: tracks.iter().map(|t| t.len).collect(),
            flash: 0.0,
            gaps: [0.0; 30],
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
        let demo_track = if quiet { 0 } else { seed as usize % 12 };
        if let Some(v) = show {
            app.debug_view(&v);
        } else {
            app.start_load(Some(demo_track));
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
            "gleiter" => {
                self.screen = Screen::Craft(0);
                self.save.craft[0] = n(1, 0.0) as usize % 30;
                self.sel = self.save.craft[0];
            }
            "strecken" => {
                self.mode = Mode::Single;
                self.screen = Screen::Course;
            }
            "cups" => self.screen = Screen::Course,
            "optionen" => self.screen = Screen::Options,
            "hilfe" => self.screen = Screen::Help,
            "zeiten" => self.screen = Screen::Records,
            "tasten" => {}
            k => {
                self.mode = match k {
                    "duell" => Mode::Duel,
                    "zeit" => Mode::Time,
                    "ko" => Mode::Knockout,
                    "cup" | "ergebnis" => Mode::Cup,
                    _ => Mode::Single,
                };
                if self.mode == Mode::Cup {
                    self.cup = Some(Cup { id: 0, race: 0, points: [0; 30], tries: 3, counted: false });
                }
                self.demo = false;
                self.auto = true;
                self.screen = Screen::Race;
                self.jump = Some(n(2, 10.0));
                self.save.craft[0] = n(3, 0.0) as usize % 30;
                self.start_load(Some(n(1, 0.0) as usize % 12));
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
        self.start_load(Some(0));
    }

    fn start_load(&mut self, id: Option<usize>) {
        let (tx, rx) = channel();
        let seed = self.random_seed;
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

    fn record_key(&self) -> Option<String> {
        self.track_id.map(|i| rec_key(TRACKS[i].name))
    }

    fn begin(&mut self, tr: Arc<Track>) {
        self.map = tr.outline(200);
        self.parts.clear();
        self.trails.iter_mut().for_each(|t| t.clear());
        self.notes = [None, None];
        self.reset_input();
        self.gaps = [0.0; 30];
        self.paused = false;
        self.acc = 0.0;
        self.end_t = 0.0;
        self.new_best = false;
        self.ghost_rec.clear();
        self.ghost = None;
        let humans = if self.demo { 0 } else if self.mode == Mode::Duel { 2 } else { 1 };
        let mine: Vec<usize> = (0..humans).map(|h| self.save.craft[h]).collect();
        let mut others: Vec<usize> = (0..30).filter(|c| !mine.contains(c)).collect();
        for i in (1..others.len()).rev() {
            others.swap(i, (self.rng.next() * (i + 1) as f32) as usize);
        }
        let mut grid: Vec<Entry> = vec![];
        if self.mode != Mode::Time || self.demo {
            // Stärken: im Cup führen die Punktbesten das Feld an
            if let (Some(c), Mode::Cup) = (&self.cup, self.mode) {
                others.sort_by_key(|&o| std::cmp::Reverse(c.points[o]));
            }
            let n = others.len();
            for (i, c) in others.into_iter().enumerate() {
                let skill = 1.0 - i as f32 / n as f32 * 0.9 + self.rng.range(-0.08, 0.08);
                grid.push(Entry { craft: c, human: None, tune: self.rng.range(0.2, 0.9), skill: skill.clamp(0.0, 1.0) });
            }
        }
        // Zwei Spieler dürfen denselben Gleiter wählen. In diesem Fall
        // muss ein KI-Gleiter weichen, niemals ein menschlicher Spieler.
        append_players(&mut grid, mine.iter().enumerate().map(|(h, c)|
            Entry { craft: *c, human: Some(h), tune: self.save.tune[h], skill: 0.6 }
        ).collect());
        let mut r = Race::new(tr, if self.demo { Mode::Knockout } else { self.mode }, 3, if self.demo { 2 } else { self.save.level }, &grid, (self.rng.next() * 1e6) as u32);
        if self.mode == Mode::Knockout && !self.demo {
            for s in r.ships.iter_mut().filter(|s| s.human.is_none()) {
                s.energy = 48.0;
            }
        }
        if self.demo {
            r.rolling(11.0);
        }
        if let Some(t) = self.jump.take() {
            r.rolling(t);
            if t > 45.0 {
                self.end_t = 4.0;
                self.screen = Screen::Results;
            }
        }
        if self.mode == Mode::Time && !self.demo {
            if let Some(rec) = self.record_key().and_then(|k| self.save.records.get(&k)) {
                if rec.ghost.len() >= 2 {
                    self.ghost = Some((rec.ghost_craft.min(29), rec.ghost.clone()));
                }
            }
        }
        let views = humans.max(1);
        self.cams = (0..views).map(|_| Cam { pos: Vec3::ZERO, fwd: Vec3::Z, up: Vec3::Y, fov: 70.0, shake: 0.0, fresh: true }).collect();
        self.demo_cut = 0.0;
        self.race = Some(r);
    }

    fn me(&self, h: usize) -> usize {
        self.race.as_ref().and_then(|r| r.ships.iter().position(|s| s.human == Some(h))).unwrap_or(0)
    }

    fn go(&mut self, s: Screen) {
        self.screen = s;
        self.sel = match s {
            Screen::Main => self.main_sel,
            Screen::Craft(p) => self.save.craft[p],
            Screen::Course => self.course,
            _ => 0,
        };
    }

    fn to_menu(&mut self) {
        self.demo = true;
        self.cup = None;
        self.auto = false;
        self.go(Screen::Main);
        let t = (self.rng.next() * 11.9) as usize;
        self.start_load(Some(t));
    }

    fn launch(&mut self, id: Option<usize>) {
        self.demo = false;
        self.screen = Screen::Race;
        self.start_load(id);
    }

    // ------------------------------------------------------------ Eingaben

    fn nav(&mut self, ctx: &egui::Context) -> Nav {
        let mut n = ctx.input(|i| {
            let p = |k| i.key_pressed(k) as i32;
            Nav {
                dx: p(Key::ArrowRight) + p(Key::D) - p(Key::ArrowLeft) - p(Key::A),
                dy: p(Key::ArrowDown) + p(Key::S) - p(Key::ArrowUp) - p(Key::W),
                ok: i.key_pressed(Key::Enter) || i.key_pressed(Key::Space),
                back: i.key_pressed(Key::Escape) || i.key_pressed(Key::Backspace),
                tab: i.key_pressed(Key::Tab),
                start: i.key_pressed(Key::Escape),
            }
        });
        if let Some(g) = &mut self.pads {
            use gilrs::{Axis, Button, EventType};
            while let Some(e) = g.next_event() {
                if let EventType::ButtonPressed(b, _) = e.event {
                    match b {
                        Button::South => n.ok = true,
                        Button::Start => {
                            n.ok = true;
                            n.start = true;
                        }
                        Button::East => n.back = true,
                        Button::North => n.tab = true,
                        Button::DPadUp => n.dy = -1,
                        Button::DPadDown => n.dy = 1,
                        Button::DPadLeft => n.dx = -1,
                        Button::DPadRight => n.dx = 1,
                        _ => {}
                    }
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
            if st != self.stick_was {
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
    }

    fn drive_input(&mut self, ctx: &egui::Context) {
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
                let all: Vec<_> = g.gamepads().collect();
                let pick = if !duel { all.first() } else if all.len() >= 2 { all.get(h) } else if h == 1 { all.first() } else { None };
                if let Some((_, p)) = pick {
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
                    if p.is_pressed(Button::South) {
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
            // Gamepad-Aktionen genau einmal pro Druck, wie auf der Tastatur.
            o.boost |= actions[0] && !self.pad_actions[h][0];
            o.spin |= actions[1] && !self.pad_actions[h][1];
            self.pad_actions[h] = actions;
            o.lean = o.lean.clamp(-1.0, 1.0);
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
        if h < 2 {
            self.notes[h] = Some(Note { text: text.into(), sub, t: 0.0, col });
        }
    }

    fn burst(&mut self, p: Vec3, n: usize, speed: f32, col: Vec3, size: f32, life: f32, base: Vec3) {
        for _ in 0..n {
            let d = Vec3::new(self.rng.range(-1., 1.), self.rng.range(-0.4, 1.), self.rng.range(-1., 1.)).normalize_or_zero();
            let k = self.rng.range(0.3, 1.0);
            let l = life * self.rng.range(0.4, 1.0);
            self.parts.push(Particle { p, v: base + d * speed * k, life: l, max: l, size: size * self.rng.range(0.5, 1.2), col, grav: 30.0, stretch: 0.02 });
        }
    }

    fn run(&mut self, dt: f32) {
        let auto = self.demo || self.auto;
        let Some(mut r) = self.race.take() else { return };
        self.acc += simulation_delta(dt);
        while self.acc >= DT {
            self.acc -= DT;
            r.step(&self.pend, auto);
            for p in &mut self.pend {
                p.boost = false;
                p.spin = false;
                p.ram = 0.0;
            }
            if self.mode == Mode::Time && !self.demo && r.time >= 0.0 {
                let i = r.ships.iter().position(|s| s.human == Some(0)).unwrap_or(0);
                let s = &r.ships[i];
                if s.finish.is_none() && self.ghost_rec.len() as f32 <= r.time * 30.0 && self.ghost_rec.len() < MAX_GHOST_FRAMES {
                    self.ghost_rec.push([s.progress(r.track.len), s.x, s.h, s.yaw]);
                }
            }
        }
        r.lag = self.acc;
        let ev = std::mem::take(&mut r.events);
        self.race = Some(r);
        for e in ev {
            self.event(e);
        }
        let r = self.race.as_ref().unwrap();
        if self.demo {
            if r.time > 75.0 || r.ships.iter().filter(|s| s.active()).count() < 12 {
                self.to_demo_restart();
            }
            return;
        }
        // Rennende
        let n = if self.mode == Mode::Duel { 2 } else { 1 };
        let done = (0..n).all(|h| {
            let s = &r.ships[self.me(h)];
            s.finish.is_some() || s.state == State::Out
        });
        let ko_end = self.mode == Mode::Knockout && (r.time > 150.0 || r.ships.iter().filter(|s| s.human.is_none()).all(|s| !s.active()));
        if done || ko_end {
            let first = self.end_t == 0.0;
            self.end_t += dt;
            if first {
                self.close_race();
            }
            if self.end_t > 3.6 && self.screen == Screen::Race {
                self.go(Screen::Results);
            }
        }
    }

    fn to_demo_restart(&mut self) {
        let t = (self.rng.next() * 11.9) as usize;
        self.start_load(Some(t));
    }

    /// Bestzeiten und Cup-Punkte festhalten.
    fn close_race(&mut self) {
        let Some(r) = &self.race else { return };
        let s = &r.ships[self.me(0)];
        let (finish, craft, kos, place) = (s.finish, s.craft, s.kos, s.place);
        let lap = s.laps.iter().copied().fold(f32::MAX, f32::min);
        if matches!(self.mode, Mode::Cup | Mode::Single | Mode::Time) && !self.auto {
            if let Some(k) = self.record_key() {
                let ghost = std::mem::take(&mut self.ghost_rec);
                let time_mode = self.mode == Mode::Time;
                let e = self.save.records.entry(k).or_default();
                if lap < e.lap.unwrap_or(f32::MAX) {
                    e.lap = Some(lap);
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
            let e = self.save.cups.entry("Abräumer".into()).or_insert(0);
            if kos as usize > *e {
                *e = kos as usize;
                self.new_best = true;
                self.save.store();
            }
        }
        if finish.is_some() && place <= 3 {
            self.audio.play(Sfx::Win, 0.9, 0.0);
        }
    }

    fn event(&mut self, e: Event) {
        let Some(r) = &self.race else { return };
        let quiet = self.demo;
        let who = |i: usize| r.ships[i].human;
        let near = |i: usize| -> f32 {
            let mut v = 0.0f32;
            for h in r.ships.iter().filter(|s| s.human.is_some()) {
                v = v.max(1.0 - r.track.delta(h.s, r.ships[i].s).abs() / 110.0);
            }
            if quiet { 0.0 } else { v.max(0.0) }
        };
        let vel = |i: usize| {
            let s = &r.ships[i];
            r.track.at(s.s).t * s.vs
        };
        let name = |i: usize| CRAFTS[r.ships[i].craft].name;
        match e {
            Event::Countdown(c) => {
                if !quiet {
                    self.audio.play(if c == 0 { Sfx::Go } else { Sfx::Beep }, 1.0, 0.0);
                }
            }
            Event::Boost(i) => {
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
                if who(i).is_some() {
                    self.audio.play(Sfx::Pad, 1.0, 0.0);
                }
            }
            Event::Pad(..) => {}
            Event::Rail(i, f, p) => {
                let (v, w, n) = (vel(i), who(i), near(i));
                self.burst(p, 7, 26.0, Vec3::new(9.0, 5.0, 1.8), 0.13, 0.5, v * 0.75);
                if let Some(h) = w {
                    self.audio.play(Sfx::Rail, (f / 25.0).clamp(0.3, 1.0), 0.0);
                    if let Some(c) = self.cams.get_mut(h) {
                        c.shake = (f / 30.0).min(1.0);
                    }
                } else if n > 0.7 {
                    self.audio.play(Sfx::Rail, 0.15, 0.4);
                }
            }
            Event::Bump(i, j, f, p) => {
                let (v, a, b, n) = (vel(i), who(i), who(j), near(i));
                self.burst(p, 9, 22.0, Vec3::new(8.0, 6.0, 3.6), 0.12, 0.45, v * 0.85);
                for h in [a, b].into_iter().flatten() {
                    self.audio.play(Sfx::Hit, (f / 30.0).clamp(0.35, 1.0), 0.0);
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
                self.burst(p, 46, 42.0, Vec3::new(11.0, 4.6, 1.2), 0.75, 1.1, v * 0.35);
                self.burst(p, 40, 75.0, Vec3::new(12.0, 9.0, 5.0), 0.16, 1.3, v * 0.4);
                if w.is_some() || n > 0.1 {
                    self.audio.play(Sfx::Boom, if w.is_some() { 1.0 } else { n * 0.7 }, 0.0);
                }
                if let Some(h) = w {
                    self.note(h, "Ausgeschieden", "Dein Gleiter ist zerstört".into(), RED);
                }
            }
            Event::Fall(i) => {
                if let Some(h) = who(i) {
                    self.audio.play(Sfx::Fall, 1.0, 0.0);
                    self.note(h, "Abgestürzt", "Zu weit über die Kante".into(), RED);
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
                        self.note(h, &head, sub, if last { GOLD } else { MINT });
                    }
                }
            }
            Event::Ko(by, i) => {
                let n = name(i);
                if let Some(h) = who(by) {
                    self.audio.play(Sfx::Pick, 1.0, 0.0);
                    self.note(h, "Abgeräumt", format!("{n} ist raus, Energie plus 25"), GOLD);
                }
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
                    self.note(h, &head, time(t), GOLD);
                }
            }
            Event::Kick(i) => {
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

    fn trail_update(&mut self) {
        let Some(r) = &self.race else { return };
        for (i, t) in self.trails.iter_mut().enumerate() {
            let Some(s) = r.ships.get(i) else { continue };
            if !s.active() {
                t.clear();
                continue;
            }
            let p = &self.frame_poses[i];
            let q = p.pos + p.up * 0.4 - p.fwd * 3.0;
            if t.back().is_none_or(|b| b.distance(q) > 2.0) {
                t.push_back(q);
            }
            let keep = if s.boost_t > 0.0 || s.pad_t > 0.0 { 26 } else { 9 };
            while t.len() > keep {
                t.pop_front();
            }
        }
    }

    fn cameras(&mut self, dt: f32) {
        let Some(r) = &self.race else { return };
        let demo = self.demo;
        if demo {
            self.demo_cut -= dt;
        }
        for h in 0..self.cams.len() {
            let i = if demo { r.order[2.min(r.order.len() - 1)] } else { r.ships.iter().position(|s| s.human == Some(h)).unwrap_or(0) };
            let s = &r.ships[i];
            let p = &self.frame_poses[i];
            let tr = r.track.at(s.s + s.vs * r.lag);
            let c = &mut self.cams[h];
            c.shake = (c.shake - dt * 2.4).max(0.0);
            let sp = (s.vs / 260.0).clamp(0.0, 1.6);
            let orbit = demo || s.finish.is_some() && !self.auto;
            if s.state != State::Racing {
                let to = (p.pos - c.pos).normalize_or_zero();
                c.fwd = c.fwd.lerp(to, (4.0 * dt).min(1.0)).normalize_or(Vec3::Z);
                c.pos += c.fwd * 12.0 * dt;
                continue;
            }
            if orbit || r.time < 0.0 && !self.auto {
                let q = if r.time < 0.0 { ((r.time + 4.0) / 3.4).clamp(0.0, 1.0) } else { 0.0 };
                let q = q * q * (3.0 - 2.0 * q);
                let a = if demo { 2.45 + (self.time * 0.13).sin() * 0.45 } else if r.time < 0.0 { 2.6 * (1.0 - q) } else { 2.5 + (self.time * 0.4).sin() * 0.5 };
                let dist = if demo { 13.0 } else { 9.5 + 3.0 * (1.0 - q) };
                let hgt = if demo { 3.6 } else { 3.2 };
                let d = -p.fwd * a.cos() + p.right * a.sin();
                let up = if demo || r.time < 0.0 { p.up } else { c.up.lerp(p.up, (6.0 * dt).min(1.0)).normalize() };
                let at = p.pos + d * dist + up * hgt;
                let aim = if demo { p.pos - p.right * 1.0 + up * 0.6 } else { p.pos + up * 1.2 + p.fwd * 8.0 * q };
                c.pos = at;
                c.fwd = (aim - at).normalize();
                c.up = up;
                c.fov = if demo { 58.0 } else { 62.0 };
                c.fresh = true;
                continue;
            }
            let (_, _, n, _) = surface(&r.track, s.s + s.vs * r.lag, s.x + s.vx * r.lag, 0.0);
            let heading = (tr.t + (p.fwd - tr.t) * if s.spin_t > 0.0 { 0.0 } else { 0.62 }).normalize();
            let k = if c.fresh { 1.0 } else { 1.0 - (-13.0 * dt).exp() };
            c.fwd = c.fwd.lerp(heading, k).normalize();
            c.up = c.up.lerp(n, k).normalize();
            let boost = s.boost_t > 0.0 || s.pad_t > 0.0;
            let (back, high) = [(8.6, 3.0), (12.5, 4.6), (-1.2, 1.35)][self.save.cam.min(2)];
            let back = if back > 0.0 { back + 1.4 * sp } else { back };
            // Die Verfolgerkamera wippt nicht mit, wenn sich der Gleiter in die Kurve legt
            let base = if back > 0.0 { p.pos - p.shove } else { p.pos } - c.up * 0.4;
            c.pos = base - c.fwd * back + c.up * high;
            c.fwd = c.fwd.normalize();
            let f = if self.save.reduced_motion { 68.0 } else { 68.0 + 13.0 * sp + if boost { 11.0 } else { 0.0 } };
            c.fov += (f - c.fov) * if c.fresh { 1.0 } else { (4.0 * dt).min(1.0) };
            c.fresh = false;
        }
    }

    fn scene(&mut self, px: [u32; 2]) -> Scene {
        let (w, h) = (px[0] as i32, px[1] as i32);
        let mut sc = Scene {
            views: vec![], ships: vec![], sparks: vec![], glows: vec![], time: self.time, flash: if self.save.reduced_motion { 0.0 } else { self.flash }, fade: self.fade,
            quality: self.save.quality, style: self.save.style, showroom: false,
        };
        if let Screen::Craft(p) = self.screen {
            let id = self.save.craft[p];
            let a = self.time * 0.45 + 0.6;
            let (f, u) = (Vec3::new(a.sin(), 0.0, a.cos()), Vec3::Y);
            let r = f.cross(u);
            let pos = Vec3::Y * (0.75 + (self.time * 1.6).sin() * 0.07);
            sc.showroom = true;
            sc.ships.push(ShipDraw { craft: id, model: model(r, u, f, pos), hurt: 0.0, visible: true });
            let cam = Vec3::new(0.0, 3.5, 12.4);
            let fwd = (Vec3::new(1.5, 0.35, 0.0) - cam).normalize();
            let glow = Vec3::from(CRAFTS[id].glow);
            sc.glows.push((pos - f * 4.0 + u * 0.4, 5.0, glow));
            let mut sp = vec![];
            for &(n, rad) in &self.nozzles[id] {
                let o = pos + r * n.x + u * n.y + f * n.z;
                flame(&mut sp, cam, o, -f, rad, 1.1 + (self.time * 31.0).sin() * 0.08, glow);
            }
            sc.sparks.push(sp);
            sc.views.push(View { cam, fwd, up: Vec3::Y, fov: 44.0, rect: [0, 0, w, h], speed: 0.0, warn: 0.0, focus: pos, skip: None });
            return sc;
        }
        let Some(r) = &self.race else { return sc };
        let split = self.cams.len() == 2;
        let mut flames: Vec<(Vec3, Vec3, f32, f32, Vec3)> = vec![];
        for (i, s) in r.ships.iter().enumerate() {
            if s.state == State::Out {
                // Platz halten, damit die Nummern stimmen
                sc.ships.push(ShipDraw { craft: s.craft, model: Mat4::IDENTITY, hurt: 0.0, visible: false });
                continue;
            }
            let p = &self.frame_poses[i];
            let hurt = s.last_hit.map_or(0.0, |(_, t)| (1.0 - (r.time - t) * 4.0).clamp(0.0, 1.0));
            sc.ships.push(ShipDraw { craft: s.craft, model: model(p.right, p.up, p.fwd, p.pos), hurt, visible: true });
            let boost = s.boost_t > 0.0 || s.pad_t > 0.0;
            let c = &CRAFTS[s.craft];
            let mut col = Vec3::from(c.glow);
            if s.boost_t > 0.0 {
                col = Vec3::new(1.0, 0.55, 0.2);
            }
            let pw = (0.35 + s.gas * 0.65) * if boost { 2.1 } else { 1.0 };
            for &(n, rad) in &self.nozzles[s.craft] {
                flames.push((p.pos + p.right * n.x + p.up * n.y + p.fwd * n.z, -p.fwd, rad, pw * (1.0 + (self.time * 47.0 + i as f32).sin() * 0.1), col));
            }
            sc.glows.push((p.pos - p.fwd * 4.0 + p.up * 0.4, if boost { 9.0 } else { 3.5 } * (0.3 + s.gas * 0.7), col));
        }
        if let (Some((c, g)), true) = (&self.ghost, r.time > 0.0) {
            if let Some([s, x, h, yaw]) = ghost_sample(g, r.time) {
                let (p, t, n, rr) = surface(&r.track, s, x, h + 0.55);
                let (sy, cy) = yaw.sin_cos();
                let fw = (t * cy + rr * sy).normalize();
                sc.ships.push(ShipDraw { craft: *c, model: model(fw.cross(n).normalize(), n, fw, p), hurt: -1.0, visible: true });
            }
        }
        for (v, c) in self.cams.iter().enumerate() {
            let rect = if split { if v == 0 { [0, h - h / 2 + 1, w, h / 2 - 1] } else { [0, 0, w, h / 2 - 1] } } else { [0, 0, w, h] };
            let i = if self.demo { r.order[2.min(r.order.len() - 1)] } else { self.me(v) };
            let s = &r.ships[i];
            let boost = if s.boost_t > 0.0 || s.pad_t > 0.0 { 0.75 } else { 0.0 };
            let speed = if self.save.reduced_motion { 0.0 } else if self.demo || s.finish.is_some() && !self.auto || !s.active() { 0.15 } else { ((s.vs - 110.0) / 230.0).clamp(0.0, 1.0) * 0.75 + boost };
            let sh = if self.save.reduced_motion { 0.0 } else { c.shake * c.shake * 0.35 };
            let t = self.time;
            let rr = c.fwd.cross(c.up).normalize();
            let cam = c.pos + rr * (t * 71.0).sin() * sh + c.up * (t * 93.0).cos() * sh;
            let pitch = if self.demo || s.finish.is_some() && !self.auto || !s.active() || r.time < 0.0 { 0.0 } else { [0.10, 0.14, 0.02][self.save.cam.min(2)] };
            let fwd = (c.fwd - c.up * pitch).normalize();
            let skip = (!self.demo && self.save.cam == 2 && s.active() && s.finish.is_none() && r.time > 0.0).then_some(i);
            let warn = if !self.demo && s.active() && s.energy < 25.0 && s.finish.is_none() { (1.0 - s.energy / 25.0) * if self.save.reduced_motion { 0.55 } else { 0.6 + 0.4 * (t * 9.0).sin() } } else { 0.0 };
            let mut sp = vec![];
            for f in &flames {
                if f.0.distance_squared(cam) < 900.0 * 900.0 {
                    flame(&mut sp, cam, f.0, f.1, f.2, f.3, f.4);
                }
            }
            for (k, tr) in self.trails.iter().enumerate() {
                let Some(o) = r.ships.get(k) else { continue };
                let col = Vec3::from(CRAFTS[o.craft].glow);
                let hot = if o.boost_t > 0.0 || o.pad_t > 0.0 { 1.0 } else { 0.35 };
                for (q, ab) in tr.iter().zip(tr.iter().skip(1)).enumerate() {
                    let f = q as f32 / tr.len() as f32;
                    let m = (*ab.0 + *ab.1) * 0.5;
                    quad(&mut sp, cam, m, (*ab.1 - *ab.0) * 0.9, 0.55 * f + 0.1, col, 0.7 * f * hot);
                }
            }
            for p in &self.parts {
                let f = p.life / p.max;
                let ax = p.v * p.stretch;
                let ax = if ax.length() < p.size { ax.normalize_or(Vec3::Y) * p.size } else { ax };
                quad(&mut sp, cam, p.p, ax, p.size * (0.5 + 0.5 * f), p.col, f);
            }
            sc.sparks.push(sp);
            let focus = s.vs.max(0.0) * 0.12 + 30.0;
            let focus = r.track.at(s.s + focus).pos.lerp(c.pos, 0.35);
            sc.views.push(View { cam, fwd, up: c.up, fov: if split { c.fov * 0.74 } else { c.fov }, rect, speed, warn, focus, skip });
        }
        sc
    }

    // ------------------------------------------------------------ Anzeigen

    fn hud(&self, k: &Ink, full: Rect, h: usize) {
        let Some(r) = &self.race else { return };
        let me = &r.ships[self.me(h)];
        let c = &CRAFTS[me.craft];
        let z = k.k;
        let m = 26.0 * z;
        let shade = 120.0 * z;
        k.fade_y(Rect::from_min_size(full.min, vec2(full.width(), shade)), a(INK, 0.55), a(INK, 0.0));
        k.fade_y(Rect::from_min_max(pos2(full.left(), full.bottom() - shade), full.max), a(INK, 0.0), a(INK, 0.62));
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
            k.slant(tr, Align2::RIGHT_TOP, &time((150.0 - r.time).clamp(0.0, 150.0)), W::Bold, 46.0, PAPER);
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
        k.bar(bar, e, col);
        let ready = me.lap > 1;
        k.text(bar.left_top() - vec2(-6.0 * z, 5.0 * z), Align2::LEFT_BOTTOM, "Energie", W::Bold, 23.0, PAPER);
        let (t, tc) = if me.boost_t > 0.0 { ("Boost", RED) } else if me.charge { ("lädt", MINT) } else if me.draft { ("Windschatten", GOLD) } else if ready && me.energy > BOOST_COST + 1.0 { ("Boost bereit", PAPER) } else if ready { ("Boost: Energie fehlt", RED) } else { ("Boost ab Runde 2", DIM) };
        k.text(bar.right_top() - vec2(0.0, 5.0 * z), Align2::RIGHT_BOTTOM, t, W::Medium, 23.0, tc);
        if me.drift > 0.0 && me.finish.is_none() {
            let drift = Rect::from_min_size(bar.left_top() - vec2(0.0, 53.0 * z), vec2(330.0 * z, 7.0 * z));
            k.bar(drift, (me.drift / 0.4).clamp(0.0, 1.0), if me.drift > 0.4 { GOLD } else { MINT });
            k.text(drift.left_top() - vec2(0.0, 4.0 * z), Align2::LEFT_BOTTOM,
                if me.drift > 0.4 { "Driftschub: Luftbremse loslassen" } else { "Driftschub lädt" }, W::Medium, 21.0, PAPER);
        }
        // Tempo
        let br = pos2(full.right() - m, full.bottom() - m * 0.45);
        let u = k.text(br - vec2(0.0, 15.0 * z), Align2::RIGHT_BOTTOM, "km/h", W::Medium, 27.0, DIM);
        k.slant(pos2(u.left() - 9.0 * z, br.y), Align2::RIGHT_BOTTOM, &thousands(me.kmh() as u32), W::Black, 88.0, if me.boost_t > 0.0 || me.pad_t > 0.0 { GOLD } else { PAPER });
        k.text(pos2(br.x, br.y - 108.0 * z), Align2::RIGHT_BOTTOM, c.name, W::Medium, 22.0, DIM);
        // Karte
        if self.map.len() > 2 {
            let sz = if self.cams.len() == 2 { 105.0 } else { 150.0 } * z;
            let at = pos2(full.right() - m - sz * 1.25, full.bottom() - m - 128.0 * z - sz);
            let f = fit(&self.map, Rect::from_min_size(at, vec2(sz * 1.25, sz)));
            let mut line: Vec<Pos2> = self.map.iter().map(|p| f(*p)).collect();
            line.push(line[0]);
            k.p.add(egui::Shape::line(line.clone(), Stroke::new(6.0 * z, a(INK, 0.6))));
            k.p.add(egui::Shape::line(line, Stroke::new(2.4 * z, a(PAPER, 0.85))));
            for (i, s) in r.ships.iter().enumerate().rev() {
                if s.state == State::Out {
                    continue;
                }
                let q = r.track.at(s.s).pos;
                let q = f(glam::Vec2::new(q.x, q.z));
                match s.human {
                    Some(x) => {
                        k.p.circle(q, 6.0 * z, if x == h { RED } else { MINT }, Stroke::new(2.0 * z, INK));
                    }
                    None if r.order[0] == i => {
                        k.p.circle_filled(q, 4.0 * z, GOLD);
                    }
                    None => {
                        k.p.circle_filled(q, 2.4 * z, a(PAPER, 0.7));
                    }
                }
            }
        }
        // Countdown
        let mid = full.center() - vec2(0.0, full.height() * 0.17);
        if r.time < 0.0 && r.time > -3.0 {
            let n = (-r.time).ceil();
            let q = n + r.time; // 0..1
            k.slant(mid, Align2::CENTER_CENTER, &format!("{n:.0}"), W::Black, 190.0 - 40.0 * q, a(PAPER, 1.0 - q * 0.6));
        } else if r.time >= 0.0 && r.time < 0.9 && !self.auto {
            k.slant(mid, Align2::CENTER_CENTER, "Los!", W::Black, 190.0, a(GOLD, 1.0 - r.time / 0.9));
        } else if r.time <= -3.0 {
            k.slant(mid, Align2::CENTER_CENTER, &r.track.name, W::Black, 96.0, PAPER);
            k.text(mid + vec2(0.0, 62.0 * z), Align2::CENTER_CENTER, &r.track.place, W::Medium, 32.0, PAPER);
        } else if let Some(n) = &self.notes[h] {
            let q = ((2.4 - n.t) * 2.5).clamp(0.0, 1.0) * (n.t * 8.0).min(1.0);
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
            (over && moved, over && i.pointer.primary_clicked())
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

    fn chips(&mut self, ctx: &egui::Context, k: &Ink, at: Pos2, items: &[&str], on: usize) -> Option<usize> {
        let mut x = at.x;
        let mut hit = None;
        for (i, s) in items.iter().enumerate() {
            let w = k.width(s, W::Bold, 25.0) + 34.0 * k.k;
            let r = Rect::from_min_size(pos2(x, at.y), vec2(w, 38.0 * k.k));
            if i == on {
                k.skew(r, PAPER);
            } else {
                k.skew(r, a(INK, 0.6));
            }
            k.text(r.center(), Align2::CENTER_CENTER, s, W::Bold, 25.0, if i == on { INK } else { PAPER });
            if self.click(ctx, r).1 {
                hit = Some(i);
            }
            x += w + 4.0 * k.k;
        }
        hit
    }

    fn foot(&self, k: &Ink, full: Rect, s: &str) {
        k.text(pos2(full.left() + 56.0 * k.k, full.bottom() - 26.0 * k.k), Align2::LEFT_BOTTOM, s, W::Medium, 22.0, DIM);
    }

    fn menu_main(&mut self, ctx: &egui::Context, k: &Ink, full: Rect, n: Nav) {
        let z = k.k;
        k.fade_x(Rect::from_min_max(full.min, pos2(full.left() + 760.0 * z, full.bottom())), a(INK, 0.9), a(INK, 0.0));
        let x = full.left() + 56.0 * z;
        k.slant(pos2(x, full.top() + 34.0 * z), Align2::LEFT_TOP, "Jetblade", W::Black, 128.0, PAPER);
        let items = ["Cup fahren", "Einzelrennen", "Zeitfahren", "Abräumer", "Duell zu zweit", "Bestzeiten", "Einstellungen", "Steuerung", "Beenden"].map(String::from);
        let info = [
            "Vier Rennen mit Punktewertung",
            "Strecke selbst wählen oder zufällig",
            "Ohne Gegner, gegen deine Bestzeit",
            "In 150 Sekunden möglichst viele Gegner ausschalten",
            "Zwei Spieler, geteilter Bildschirm",
            "",
            "",
            "",
            "",
        ];
        let hit = self.list(ctx, k, pos2(x - 14.0 * z, full.top() + 232.0 * z), 380.0, &items, n, 41.0);
        self.main_sel = self.sel;
        k.text(pos2(x + 4.0 * z, full.bottom() - 26.0 * z), Align2::LEFT_BOTTOM, if self.load_error { "Strecke konnte nicht geladen werden – erneut versuchen." } else { info[self.sel] }, W::Medium, 25.0, if self.load_error { RED } else { PAPER });
        if let Some(i) = hit {
            match i {
                0..=4 => {
                    self.mode = [Mode::Cup, Mode::Single, Mode::Time, Mode::Knockout, Mode::Duel][i];
                    self.course = 0;
                    self.go(Screen::Craft(0));
                }
                5 => self.go(Screen::Records),
                6 => self.go(Screen::Options),
                7 => self.go(Screen::Help),
                _ => ctx.send_viewport_cmd(egui::ViewportCommand::Close),
            }
        }
    }

    fn menu_craft(&mut self, ctx: &egui::Context, k: &Ink, full: Rect, n: Nav, p: usize) {
        let z = k.k;
        let mut id = self.save.craft[p];
        let x = full.left() + 56.0 * z;
        let head = if self.mode == Mode::Duel { format!("Gleiter für Spieler {}", p + 1) } else { "Gleiter wählen".into() };
        k.slant(pos2(x, full.top() + 26.0 * z), Align2::LEFT_TOP, &head, W::Black, 58.0, PAPER);
        // Raster 6 x 5
        let (cw, ch) = (64.0 * z, 50.0 * z);
        let g0 = pos2(x, full.bottom() - 90.0 * z - 5.0 * ch);
        if n.dx != 0 || n.dy != 0 {
            let (cx, cy) = ((id % 6) as i32, (id / 6) as i32);
            id = ((cy + n.dy).rem_euclid(5) * 6 + (cx + n.dx).rem_euclid(6)) as usize;
            self.audio.play(Sfx::Click, 0.8, 0.0);
        }
        let mut ok = n.ok;
        for i in 0..30 {
            let r = Rect::from_min_size(g0 + vec2((i % 6) as f32 * cw, (i / 6) as f32 * ch), vec2(cw - 5.0 * z, ch - 5.0 * z));
            let c = &CRAFTS[i];
            let rgb = |v: [f32; 3]| {
                let q = |x: f32| (x.powf(1.0 / 2.2) * 255.0) as u8;
                Color32::from_rgb(q(v[0]), q(v[1]), q(v[2]))
            };
            k.skew(r, a(INK, 0.82));
            let s = Rect::from_min_max(pos2(r.left() + 3.0 * z, r.bottom() - 9.0 * z), pos2(r.right() - 9.0 * z, r.bottom() - 4.0 * z));
            k.p.rect_filled(Rect::from_min_max(s.min, pos2(s.center().x, s.bottom())), 0.0, rgb(c.a));
            k.p.rect_filled(Rect::from_min_max(pos2(s.center().x, s.top()), s.max), 0.0, rgb(c.b));
            k.text(r.center() - vec2(0.0, 5.0 * z), Align2::CENTER_CENTER, &c.no.to_string(), W::Bold, 27.0, PAPER);
            if i == id {
                k.skew_line(r.expand(1.5 * z), Stroke::new(3.0 * z, RED));
            }
            if self.click(ctx, r).1 {
                if id == i {
                    ok = true;
                }
                id = i;
                self.audio.play(Sfx::Click, 0.8, 0.0);
            }
        }
        self.save.craft[p] = id;
        let c = &CRAFTS[id];
        // Datenblatt rechts
        let rx = full.right() - 400.0 * z;
        let y = full.top() + 40.0 * z;
        k.slant(pos2(rx, y), Align2::LEFT_TOP, c.name, W::Black, 66.0, PAPER);
        k.text(pos2(rx + 3.0 * z, y + 82.0 * z), Align2::LEFT_TOP, &format!("Nr. {}, gefahren von {}", c.no, c.pilot), W::Medium, 26.0, DIM);
        for (i, (l, v)) in [("Panzerung", c.armor), ("Boost", c.boost), ("Haftung", c.grip)].into_iter().enumerate() {
            let yy = y + (142.0 + 46.0 * i as f32) * z;
            k.text(pos2(rx + 3.0 * z, yy), Align2::LEFT_CENTER, l, W::Medium, 27.0, PAPER);
            k.bar(Rect::from_min_size(pos2(rx + 118.0 * z, yy - 9.0 * z), vec2(190.0 * z, 18.0 * z)), 0.08 + 0.92 * v, if v > 0.79 { GOLD } else { PAPER });
            k.slant(pos2(rx + 334.0 * z, yy), Align2::CENTER_CENTER, Craft::grade(v), W::Black, 36.0, if v > 0.79 { GOLD } else { PAPER });
        }
        k.text(pos2(rx + 3.0 * z, y + 280.0 * z), Align2::LEFT_CENTER, &format!("Gewicht {} kg", thousands(c.weight as u32)), W::Medium, 27.0, PAPER);
        // Abstimmung
        let ty = full.bottom() - 206.0 * z;
        k.text(pos2(rx + 3.0 * z, ty), Align2::LEFT_CENTER, "Abstimmung (Tab)", W::Bold, 27.0, PAPER);
        let tr = Rect::from_min_size(pos2(rx, ty + 22.0 * z), vec2(344.0 * z, 26.0 * z));
        let t = &mut self.save.tune[p];
        if n.tab {
            *t = if *t > 0.99 { 0.0 } else { (*t + 0.25).min(1.0) };
        }
        ctx.input(|i| {
            if i.pointer.primary_down() {
                if let Some(q) = i.pointer.hover_pos().filter(|q| tr.expand(8.0 * z).contains(*q)) {
                    *t = ((q.x - tr.left()) / tr.width()).clamp(0.0, 1.0);
                }
            }
        });
        let t = *t;
        k.skew(tr, a(INK, 0.7));
        let kx = tr.left() + 16.0 * z + (tr.width() - 32.0 * z) * t;
        k.skew(Rect::from_center_size(pos2(kx, tr.center().y), vec2(24.0 * z, 34.0 * z)), RED);
        k.text(tr.left_bottom() + vec2(3.0 * z, 8.0 * z), Align2::LEFT_TOP, "Beschleunigung", W::Medium, 22.0, DIM);
        k.text(tr.right_bottom() + vec2(0.0, 8.0 * z), Align2::RIGHT_TOP, "Höchsttempo", W::Medium, 22.0, DIM);
        let go = Rect::from_min_size(pos2(rx, full.bottom() - 98.0 * z), vec2(344.0 * z, 56.0 * z));
        k.skew(go, RED);
        k.text(go.center(), Align2::CENTER_CENTER, "Weiter (Enter)", W::Black, 34.0, INK);
        ok |= self.click(ctx, go).1;
        self.foot(k, full, "Pfeiltasten wählen, Esc zurück");
        if ok {
            self.audio.play(Sfx::Pick, 1.0, 0.0);
            self.save.store();
            if self.mode == Mode::Duel && p == 0 {
                self.go(Screen::Craft(1));
            } else {
                self.go(Screen::Course);
            }
        } else if n.back {
            self.go(if p == 1 { Screen::Craft(0) } else { Screen::Main });
        }
    }

    fn course_map(&self, k: &Ink, i: usize, r: Rect, c: Color32, w: f32) {
        let f = fit(&self.outlines[i], r);
        let mut l: Vec<Pos2> = self.outlines[i].iter().map(|p| f(*p)).collect();
        l.push(l[0]);
        k.p.add(egui::Shape::line(l, Stroke::new(w * k.k, c)));
    }

    fn menu_course(&mut self, ctx: &egui::Context, k: &Ink, full: Rect, n: Nav) {
        let z = k.k;
        k.p.rect_filled(full, 0.0, a(INK, 0.72));
        let x = full.left() + 56.0 * z;
        let cup = self.mode == Mode::Cup;
        k.slant(pos2(x, full.top() + 26.0 * z), Align2::LEFT_TOP, if cup { "Cup wählen" } else { "Strecke wählen" }, W::Black, 58.0, PAPER);
        if self.mode != Mode::Time {
            if n.tab {
                self.save.level = (self.save.level + 1) % 3;
            }
            let lx = full.right() - 410.0 * z;
            k.text(pos2(lx - 10.0 * z, full.top() + 62.0 * z), Align2::RIGHT_CENTER, "Gegner (Tab)", W::Medium, 25.0, DIM);
            if let Some(l) = self.chips(ctx, k, pos2(lx, full.top() + 43.0 * z), &LEVELS, self.save.level) {
                self.save.level = l;
            }
        }
        let mut ok = n.ok;
        let area = Rect::from_min_max(pos2(x, full.top() + 118.0 * z), pos2(full.right() - 56.0 * z, full.bottom() - 74.0 * z));
        if cup {
            if n.dy != 0 || n.dx != 0 {
                self.sel = (self.sel as i32 + n.dy + n.dx).rem_euclid(3) as usize;
                self.audio.play(Sfx::Click, 0.8, 0.0);
            }
            self.sel = self.sel.min(2);
            let rh = area.height() / 3.0;
            for c in 0..3 {
                let r = Rect::from_min_size(area.min + vec2(0.0, c as f32 * rh), vec2(area.width(), rh - 14.0 * z));
                let (over, click) = self.click(ctx, r);
                if over || click {
                    self.sel = c;
                }
                ok |= click;
                let on = self.sel == c;
                k.skew(r, if on { RED } else { a(INK, 0.75) });
                let fg = if on { INK } else { PAPER };
                let tx = r.left() + 58.0 * z;
                k.text(pos2(tx, r.center().y - 22.0 * z), Align2::LEFT_CENTER, CUPS[c].0, W::Black, 50.0, fg);
                k.text(pos2(tx, r.center().y + 18.0 * z), Align2::LEFT_CENTER, CUPS[c].1, W::Medium, 26.0, fg);
                if let Some(b) = self.save.cups.get(&format!("{}-{}", c, self.save.level)) {
                    k.text(pos2(tx, r.center().y + 48.0 * z), Align2::LEFT_CENTER, &format!("Bisher Platz {b}"), W::Bold, 23.0, fg);
                }
                let w = (r.width() - 390.0 * z) / 4.0;
                for t in 0..4 {
                    let q = Rect::from_min_size(pos2(r.left() + 340.0 * z + t as f32 * w, r.top() + 20.0 * z), vec2(w - 30.0 * z, r.height() - 70.0 * z));
                    self.course_map(k, c * 4 + t, q, fg, 3.0);
                    k.text(pos2(q.center().x, r.bottom() - 14.0 * z), Align2::CENTER_BOTTOM, TRACKS[c * 4 + t].name, W::Bold, 24.0, fg);
                }
            }
        } else {
            let extra = self.mode != Mode::Time;
            let count = if extra { 13 } else { 12 };
            if n.dx != 0 || n.dy != 0 {
                let (cx, cy) = ((self.sel % 4) as i32, (self.sel / 4) as i32);
                self.sel = if self.sel == 12 {
                    if n.dy > 0 { 0 } else if n.dy < 0 { 8 } else { 12 }
                } else if extra && (cy + n.dy > 2 || cy + n.dy < 0) {
                    12
                } else {
                    ((cy + n.dy).rem_euclid(3) * 4 + (cx + n.dx).rem_euclid(4)) as usize
                };
                self.audio.play(Sfx::Click, 0.8, 0.0);
            }
            self.sel = self.sel.min(count - 1);
            let rh = (area.height() - if extra { 62.0 * z } else { 0.0 }) / 3.0;
            let w = area.width() / 4.0;
            for i in 0..12 {
                let r = Rect::from_min_size(area.min + vec2((i % 4) as f32 * w, (i / 4) as f32 * rh), vec2(w - 10.0 * z, rh - 10.0 * z));
                let (over, click) = self.click(ctx, r);
                if over || click {
                    self.sel = i;
                }
                ok |= click;
                let on = self.sel == i;
                k.skew(r, if on { RED } else { a(INK, 0.75) });
                let fg = if on { INK } else { PAPER };
                self.course_map(k, i, Rect::from_min_max(r.min + vec2(60.0 * z, 16.0 * z), r.max - vec2(60.0 * z, 66.0 * z)), fg, 3.0);
                k.text(pos2(r.center().x, r.bottom() - 30.0 * z), Align2::CENTER_BOTTOM, TRACKS[i].name, W::Black, 30.0, fg);
                k.text(pos2(r.center().x, r.bottom() - 9.0 * z), Align2::CENTER_BOTTOM, &format!("{}, {:.1} km", TRACKS[i].place, self.lens[i] / 1000.0).replace('.', ","), W::Medium, 21.0, fg);
            }
            if extra {
                let r = Rect::from_min_size(pos2(area.left(), area.bottom() - 54.0 * z), vec2(area.width() - 10.0 * z, 52.0 * z));
                let (over, click) = self.click(ctx, r);
                if over || click {
                    self.sel = 12;
                }
                ok |= click;
                let on = self.sel == 12;
                k.skew(r, if on { RED } else { a(INK, 0.75) });
                k.text(r.center(), Align2::CENTER_CENTER, "Zufallsstrecke", W::Bold, 28.0, if on { INK } else { PAPER });
            }
        }
        self.course = self.sel;
        self.foot(k, full, "Enter startet, Esc zurück");
        if ok {
            self.audio.play(Sfx::Pick, 1.0, 0.0);
            self.save.store();
            if cup {
                self.cup = Some(Cup { id: self.sel, race: 0, points: [0; 30], tries: 3, counted: false });
                self.launch(Some(self.sel * 4));
            } else if self.sel == 12 {
                self.random_seed = (self.rng.next() * 9999.0) as u32 + 1;
                self.launch(None);
            } else {
                self.launch(Some(self.sel));
            }
        } else if n.back {
            self.go(Screen::Craft(if self.mode == Mode::Duel { 1 } else { 0 }));
        }
    }

    fn menu_options(&mut self, ctx: &egui::Context, k: &Ink, full: Rect, n: Nav) {
        let z = k.k;
        k.fade_x(full, a(INK, 0.88), a(INK, 0.0));
        let x = full.left() + 56.0 * z;
        k.slant(pos2(x, full.top() + 26.0 * z), Align2::LEFT_TOP, "Einstellungen", W::Black, 58.0, PAPER);
        let pc = |v: f32| format!("{:.0} %", v * 100.0);
        let rows = [
            ("Musik", pc(self.save.music)),
            ("Geräusche", pc(self.save.sfx)),
            ("Grafik", ["Schnell", "Ausgewogen", "Schön"][self.save.quality].to_string()),
            ("Look", STYLES[self.save.style].to_string()),
            ("Kamera", ["Nah", "Weit", "Cockpit"][self.save.cam.min(2)].to_string()),
            ("Vollbild", if self.save.fullscreen { "An" } else { "Aus" }.to_string()),
            ("Kameraeffekte", if self.save.reduced_motion { "Reduziert" } else { "Normal" }.to_string()),
        ];
        if n.dy != 0 {
            self.sel = (self.sel as i32 + n.dy).rem_euclid(rows.len() as i32) as usize;
            self.audio.play(Sfx::Click, 0.8, 0.0);
        }
        let mut d = n.dx + n.ok as i32;
        for (i, (l, v)) in rows.iter().enumerate() {
            let r = Rect::from_min_size(pos2(x - 10.0 * z, full.top() + (140.0 + 72.0 * i as f32) * z), vec2(620.0 * z, 60.0 * z));
            let (over, click) = self.click(ctx, r);
            if over || click {
                self.sel = i;
            }
            if click {
                let left = ctx.input(|q| q.pointer.hover_pos()).is_some_and(|p| p.x < r.left() + r.width() * 0.6);
                d = if left { -1 } else { 1 };
            }
            let on = self.sel == i;
            k.skew(r, if on { RED } else { a(INK, 0.75) });
            let fg = if on { INK } else { PAPER };
            k.text(r.left_center() + vec2(30.0 * z, 0.0), Align2::LEFT_CENTER, l, W::Bold, 36.0, fg);
            k.text(r.right_center() - vec2(140.0 * z, 0.0), Align2::CENTER_CENTER, &format!("‹  {v}  ›"), W::Black, 36.0, fg);
        }
        if d != 0 {
            let cyc = |v: usize, m: i32| (v as i32 + d).rem_euclid(m) as usize;
            match self.sel {
                0 => self.save.music = (self.save.music + d as f32 * 0.1).clamp(0.0, 1.0),
                1 => self.save.sfx = (self.save.sfx + d as f32 * 0.1).clamp(0.0, 1.0),
                2 => self.save.quality = cyc(self.save.quality, 3),
                3 => self.save.style = cyc(self.save.style, 4),
                4 => self.save.cam = cyc(self.save.cam, 3),
                5 => {
                    self.save.fullscreen = !self.save.fullscreen;
                    ctx.send_viewport_cmd(egui::ViewportCommand::Fullscreen(self.save.fullscreen));
                }
                _ => self.save.reduced_motion = !self.save.reduced_motion,
            }
            self.audio.volumes(self.save.music, self.save.sfx);
            self.audio.play(Sfx::Pick, 0.8, 0.0);
            self.save.store();
        }
        self.foot(k, full, "Links und rechts ändern, Esc zurück");
        if n.back {
            self.go(Screen::Main);
        }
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
        for (i, s) in ["Luftbremse mit Lenken zieht dich um enge Kurven. Halte den Drift und lass los: Das gibt einen kleinen Schub.",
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
        let ko = self.save.cups.get("Abräumer").copied().unwrap_or(0);
        k.text(pos2(x, full.top() + 690.0 * z), Align2::LEFT_CENTER, &format!("Abräumer: {ko} Gegner in einem Lauf"), W::Bold, 28.0, PAPER);
        self.foot(k, full, "Esc zurück");
        if n.back || n.ok {
            self.go(Screen::Main);
        }
    }

    fn results(&mut self, ctx: &egui::Context, k: &Ink, full: Rect, n: Nav) {
        let z = k.k;
        k.p.rect_filled(full, 0.0, a(INK, 0.74));
        let i = self.me(0);
        let Some(r) = &self.race else { return };
        let me = &r.ships[i];
        let x = full.left() + 56.0 * z;
        let out = me.finish.is_none() && self.mode != Mode::Knockout;
        let (finish, craft) = (me.finish, me.craft);
        let laps = me.laps.clone();
        // Cup-Punkte einmalig verbuchen
        if let Some(c) = &mut self.cup {
            if !c.counted && !out {
                for s in &r.ships {
                    if s.state != State::Out || s.finish.is_some() {
                        c.points[s.craft] += points(s.place);
                    }
                }
                c.counted = true;
            }
        }
        let title = match self.mode {
            Mode::Knockout => format!("{} abgeräumt", me.kos),
            Mode::Time if !out => time(finish.unwrap_or(0.0)),
            _ if out => "Ausgeschieden".into(),
            _ => format!("Platz {}", me.place),
        };
        k.slant(pos2(x, full.top() + 26.0 * z), Align2::LEFT_TOP, &title, W::Black, 84.0, if out { RED } else { GOLD });
        let sub = format!("{}, {}{}", r.track.name, r.track.place, if self.new_best { ". Neue Bestleistung!" } else { "" });
        k.text(pos2(x + 3.0 * z, full.top() + 124.0 * z), Align2::LEFT_TOP, &sub, W::Medium, 28.0, PAPER);
        // Rangliste
        let rx = full.left() + full.width() * 0.44;
        if self.mode != Mode::Time {
            let mut rows: Vec<(usize, usize, String, bool)> = r.order.iter().enumerate().map(|(p, &j)| {
                let s = &r.ships[j];
                let t = match (s.finish, s.state) {
                    (Some(t), _) => time(t),
                    (_, State::Racing) => "unterwegs".into(),
                    _ => "raus".into(),
                };
                (p + 1, s.craft, t, s.human.is_some())
            }).collect();
            let final_cup = self.cup.is_some() && !out;
            let mut head = "Rennen";
            if let (Some(c), true) = (&self.cup, final_cup) {
                head = "Cup-Stand";
                let mut o: Vec<usize> = (0..30).collect();
                o.sort_by_key(|&q| std::cmp::Reverse(c.points[q]));
                rows = o.iter().enumerate().map(|(p, &q)| (p + 1, q, format!("{} Pkt.", c.points[q]), q == craft)).collect();
            }
            k.text(pos2(rx, full.top() + 60.0 * z), Align2::LEFT_CENTER, head, W::Bold, 30.0, GOLD);
            let mine: Vec<_> = rows.iter().skip(12).filter(|q| q.3).cloned().collect();
            for (j, q) in rows.iter().take(13 - mine.len()).cloned().chain(mine).enumerate() {
                let y = full.top() + (104.0 + 44.0 * j as f32) * z;
                let row = Rect::from_min_max(pos2(rx - 16.0 * z, y - 20.0 * z), pos2(full.right() - 50.0 * z, y + 20.0 * z));
                if q.3 {
                    k.skew(row, RED);
                }
                let fg = if q.3 { INK } else { PAPER };
                k.text(pos2(rx + 34.0 * z, y), Align2::RIGHT_CENTER, &q.0.to_string(), W::Black, 30.0, fg);
                k.text(pos2(rx + 52.0 * z, y), Align2::LEFT_CENTER, CRAFTS[q.1].name, W::Bold, 30.0, fg);
                k.text(pos2(rx + 236.0 * z, y), Align2::LEFT_CENTER, CRAFTS[q.1].pilot, W::Medium, 25.0, if q.3 { INK } else { DIM });
                k.text(pos2(full.right() - 70.0 * z, y), Align2::RIGHT_CENTER, &q.2, W::Bold, 28.0, fg);
            }
        }
        for (j, l) in laps.iter().take(3).enumerate() {
            k.text(pos2(x + 3.0 * z, full.top() + (190.0 + 34.0 * j as f32) * z), Align2::LEFT_CENTER, &format!("Runde {}   {}", j + 1, time(*l)), W::Medium, 28.0, PAPER);
        }
        // Weiter
        let last = self.cup.as_ref().is_some_and(|c| c.race == 3);
        let tries = self.cup.as_ref().map_or(0, |c| c.tries);
        let items: Vec<String> = match (&self.cup, out) {
            (Some(_), true) if tries > 0 => vec![format!("Neuer Versuch, noch {tries}"), "Cup abbrechen".into()],
            (Some(_), true) => vec!["Cup vorbei, zum Menü".into()],
            (Some(_), false) if last => vec!["Cup abschließen".into()],
            (Some(_), false) => vec!["Nächste Strecke".into(), "Cup abbrechen".into()],
            _ => vec!["Nochmal".into(), "Andere Strecke".into(), "Zum Menü".into()],
        };
        let mut n2 = n;
        n2.ok &= self.end_t > 3.8;
        let at = pos2(x - 14.0 * z, full.top() + 340.0 * z);
        if last && !out {
            if let Some(c) = &self.cup {
                let mut o: Vec<usize> = (0..30).collect();
                o.sort_by_key(|&q| std::cmp::Reverse(c.points[q]));
                let p = o.iter().position(|&q| q == craft).unwrap_or(29) + 1;
                k.slant(pos2(x, full.top() + 306.0 * z), Align2::LEFT_CENTER, &if p == 1 { "Cupsieg!".to_string() } else { format!("Cup-Platz {p}") }, W::Black, 46.0, GOLD);
                let key = format!("{}-{}", c.id, self.save.level);
                let e = self.save.cups.entry(key).or_insert(99);
                if p < *e && !self.auto {
                    *e = p;
                    self.save.store();
                }
            }
        }
        if let Some(h) = self.list(ctx, k, at, 400.0, &items, n2, 38.0) {
            match (self.cup.is_some(), out, h) {
                (true, true, 0) if tries > 0 => {
                    let c = self.cup.as_mut().unwrap();
                    c.tries -= 1;
                    let id = c.id * 4 + c.race;
                    self.launch(Some(id));
                }
                (true, false, 0) if !last => {
                    let c = self.cup.as_mut().unwrap();
                    c.race += 1;
                    c.counted = false;
                    let id = c.id * 4 + c.race;
                    self.launch(Some(id));
                }
                (false, _, 0) => self.launch(self.track_id),
                (false, _, 1) => {
                    self.demo = true;
                    self.go(Screen::Course);
                }
                _ => self.to_menu(),
            }
        }
    }

    fn pause(&mut self, ctx: &egui::Context, k: &Ink, full: Rect, n: Nav) {
        let z = k.k;
        k.p.rect_filled(full, 0.0, a(INK, 0.7));
        let x = full.left() + 56.0 * z;
        k.slant(pos2(x, full.top() + 130.0 * z), Align2::LEFT_TOP, "Pause", W::Black, 96.0, PAPER);
        let items = ["Weiterfahren", "Neu starten", "Rennen verlassen"].map(String::from);
        // Im Cup kostet ein Neustart einen Versuch
        let cup = self.cup.as_ref().map(|c| c.tries);
        if let Some(t) = cup {
            k.text(pos2(x, full.top() + 500.0 * z), Align2::LEFT_TOP, &format!("Ein Neustart kostet im Cup einen Versuch. Übrig: {t}"), W::Medium, 26.0, PAPER);
        }
        match self.list(ctx, k, pos2(x - 14.0 * z, full.top() + 260.0 * z), 400.0, &items, n, 44.0) {
            Some(0) => self.paused = false,
            Some(1) if cup != Some(0) => {
                if let Some(c) = &mut self.cup {
                    c.tries -= 1;
                }
                self.launch(self.track_id);
            }
            Some(2) => self.to_menu(),
            _ if n.back => self.paused = false,
            _ => {}
        }
    }
}

fn model(r: Vec3, u: Vec3, f: Vec3, p: Vec3) -> Mat4 {
    Mat4::from_cols(r.extend(0.0), u.extend(0.0), f.extend(0.0), p.extend(1.0))
}

fn quad(o: &mut Vec<Spark>, cam: Vec3, c: Vec3, ax: Vec3, w: f32, col: Vec3, al: f32) {
    let side = ax.cross(cam - c).normalize_or_zero() * w;
    let v = |p: Vec3, x: f32, y: f32| Spark { p: p.into(), uv: [x, y], c: [col.x, col.y, col.z, al] };
    let q = [v(c - ax - side, -1., -1.), v(c - ax + side, 1., -1.), v(c + ax + side, 1., 1.), v(c + ax - side, -1., 1.)];
    o.extend([q[0], q[1], q[2], q[0], q[2], q[3]]);
}

fn flame(o: &mut Vec<Spark>, cam: Vec3, p: Vec3, d: Vec3, r: f32, pw: f32, c: Vec3) {
    let l = r * 7.0 * pw;
    quad(o, cam, p + d * l * 0.42, d * l * 0.62, r * 1.5, c * 2.6, 1.0);
    quad(o, cam, p + d * l * 0.2, d * l * 0.3, r * 0.85, c + Vec3::splat(1.6), 1.5);
    let v = (cam - p).normalize_or(Vec3::Y);
    let u = v.any_orthonormal_vector();
    quad(o, cam, p, u * r * 3.4, r * 3.4, c, 0.42 * pw);
}

impl eframe::App for App {
    fn clear_color(&self, _: &egui::Visuals) -> [f32; 4] {
        [0.03, 0.06, 0.07, 1.0]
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
        self.time += dt;
        let full = ctx.content_rect();
        let nav = self.nav(&ctx);

        // Strecke fertig aufgebaut?
        if let Some(rx) = &self.loading {
            match rx.try_recv() {
                Ok((t, w)) => {
                    self.gpu.lock().unwrap().pending = Some(w);
                    self.loading = None;
                    self.begin(t);
                }
                Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                    self.loading = None;
                    self.load_error = true;
                    self.demo = true;
                    self.cup = None;
                    self.paused = false;
                    self.go(Screen::Main);
                }
                Err(std::sync::mpsc::TryRecvError::Empty) => {}
            }
        }
        // Look überall mit V umschalten
        if ctx.input(|i| i.key_pressed(Key::V)) {
            self.save.style = (self.save.style + 1) % 4;
            self.save.store();
            for h in 0..self.cams.len().min(2) {
                self.note(h, STYLES[self.save.style], "Look, V wechselt weiter".into(), PAPER);
            }
        }
        let racing = self.screen == Screen::Race && self.race.is_some();
        let mut just_paused = false;
        if racing && !self.demo {
            if nav.start && !self.paused && self.end_t == 0.0 || !ctx.input(|i| i.focused) && self.shot.is_none() && !self.paused && self.end_t == 0.0 {
                self.paused = true;
                self.reset_input();
                just_paused = true;
                self.sel = 0;
            } else if !self.paused {
                self.drive_input(&ctx);
                if ctx.input(|i| i.key_pressed(Key::C)) {
                    self.save.cam = (self.save.cam + 1) % 3;
                    if self.shot.is_none() {
                        self.save.store();
                    }
                    self.cams.iter_mut().for_each(|c| c.fresh = true);
                }
            }
        }
        let still = self.paused || matches!(self.screen, Screen::Craft(_));
        if !still {
            self.run(sim_dt);
            for p in &mut self.parts {
                p.life -= dt;
                p.v.y -= p.grav * dt;
                p.p += p.v * dt;
                p.v *= 1.0 - 1.2 * dt;
            }
            self.parts.retain(|p| p.life > 0.0);
            for n in &mut self.notes {
                if let Some(q) = n {
                    q.t += dt;
                    if q.t > 2.4 {
                        *n = None;
                    }
                }
            }
        }
        if !matches!(self.screen, Screen::Craft(_)) {
            self.update_poses();
            if !still {
                self.trail_update();
            }
            self.cameras(dt);
        }
        self.fade = (self.fade + dt * 2.5).min(1.0);
        // Wetterleuchten
        self.flash = (self.flash - dt * 5.0).max(0.0);
        let storm = self.race.as_ref().is_some_and(|r| r.track.env == Env::Storm);
        if storm && self.rng.next() < dt * 0.35 {
            self.flash = self.rng.range(0.5, 1.4);
        }

        // Ton
        let mut eng = Engine::default();
        let mut song = 0;
        if let (Some(r), false) = (&self.race, self.demo) {
            song = env_song(r.track.env);
            let s = &r.ships[self.me(0)];
            let vs = s.vs;
            eng = Engine {
                speed: s.vs / 290.0,
                gas: s.gas,
                on: s.active() && !self.paused && self.screen == Screen::Race,
                boost: s.boost_t > 0.0 || s.pad_t > 0.0,
                charge: s.charge,
                slide: ((s.slip.abs() - 8.0) / 40.0).clamp(0.0, 1.0),
                air: s.h > 0.4,
            };
            // Gegner, die nah vorbeiziehen, rauschen hörbar vorbei
            let me = self.me(0);
            for (j, o) in r.ships.iter().enumerate().filter(|(j, o)| *j != me && o.active()) {
                let d = r.track.delta(s.s, o.s);
                let was = std::mem::replace(&mut self.gaps[j], d);
                if eng.on && was * d < 0.0 && was.abs() < 30.0 && (o.x - s.x).abs() < 14.0 && (o.vs - vs).abs() > 5.0 {
                    self.audio.play(Sfx::Pass, ((o.vs - vs).abs() / 45.0).clamp(0.25, 1.0), ((o.x - s.x) / 8.0).clamp(-1.0, 1.0));
                }
            }
            if s.active() && s.energy < 22.0 && s.finish.is_none() && !self.paused && (self.time * 2.2).fract() < dt * 2.2 {
                self.audio.play(Sfx::Warn, 1.0, 0.0);
            }
        }
        self.audio.engine(eng);
        self.audio.duck(if self.paused { 1.0 } else { 0.0 });
        self.audio.music(song);

        // Bild
        let ppp = ctx.pixels_per_point();
        let px = [(full.width() * ppp).round() as u32, (full.height() * ppp).round() as u32];
        let scene = self.scene(px);
        let p = ctx.layer_painter(egui::LayerId::background());
        if !scene.views.is_empty() {
            let gpu = self.gpu.clone();
            p.add(egui::PaintCallback {
                rect: full,
                callback: Arc::new(egui_glow::CallbackFn::new(move |_, painter| {
                    let mut g = gpu.lock().unwrap();
                    let gl = painter.gl();
                    if let Some(w) = g.pending.take() {
                        g.r.set_world(gl, &w);
                    }
                    g.r.render(gl, &scene, painter.intermediate_fbo());
                })),
            });
        } else {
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
            Screen::Main => self.menu_main(&ctx, &k, full, nav),
            Screen::Craft(i) => self.menu_craft(&ctx, &k, full, nav, i),
            Screen::Course => self.menu_course(&ctx, &k, full, nav),
            Screen::Options => self.menu_options(&ctx, &k, full, nav),
            Screen::Help => self.menu_help(&k, full, nav),
            Screen::Records => self.menu_records(&k, full, nav),
            Screen::Results => self.results(&ctx, &k, full, nav),
            Screen::Race if self.race.is_some() => {
                if self.cams.len() == 2 {
                    let y = full.center().y;
                    let k2 = Ink { p: &p, k: z * 0.66 };
                    self.hud(&k2, Rect::from_min_max(full.min, pos2(full.right(), y - 1.0)), 0);
                    self.hud(&k2, Rect::from_min_max(pos2(full.left(), y + 1.0), full.max), 1);
                    p.rect_filled(Rect::from_min_max(pos2(full.left(), y - 2.0), pos2(full.right(), y + 2.0)), 0.0, INK);
                } else {
                    self.hud(&k, full, 0);
                }
                if self.paused {
                    let n = if just_paused { Nav::default() } else { nav };
                    self.pause(&ctx, &k, full, n);
                }
            }
            Screen::Race => {}
        }

        // Prüfbild
        if self.race.is_some() || self.shot.is_none() {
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
        ctx.request_repaint();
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
