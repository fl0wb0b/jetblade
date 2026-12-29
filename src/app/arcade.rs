//! Die Menüregie hat eine eigene Uhr, einen eigenen Zufallsgenerator und
//! genau einen Vorschauauftrag. Nur auf dem Titel kann sie ein Rennen besitzen.
use super::*;
use crate::save::{ArcadeSettings, MenuQuality};
use egui::Event as UiEvent;
mod demo;
mod paint;
mod scene;
#[cfg(test)]
mod tests;

impl Screen {
    pub(super) fn front(self) -> bool {
        matches!(self, Self::Title | Self::Main)
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Shot {
    Hero,
    Traffic,
    Chase,
    Grid,
    Solo,
    Pack,
    Pair,
    Hangar,
    Fly,
}
use Shot::*;

struct Item {
    label: &'static str,
    description: &'static str,
    shot: Shot,
    action: Action,
}
#[derive(Clone, Copy)]
enum Action {
    Play(Mode),
    Open(Screen),
    Quit,
}
use Action::*;

const ITEMS: [Item; 10] = [
    Item {
        label: "Cup fahren",
        description: "Sammle in vier Rennen Punkte für den Gesamtsieg.",
        shot: Grid,
        action: Play(Mode::Cup),
    },
    Item {
        label: "Einzelrennen",
        description: "Wähle deine Strecke oder lass den Zufall entscheiden.",
        shot: Chase,
        action: Play(Mode::Single),
    },
    Item {
        label: "Zeitfahren",
        description: "Fahre allein und schlage deine persönliche Bestzeit.",
        shot: Solo,
        action: Play(Mode::Time),
    },
    Item {
        label: "Abräumer",
        description: "Kicke alle raus und bleib als Letzter übrig. Jeder Abschuss bringt Zeit.",
        shot: Pack,
        action: Play(Mode::Knockout),
    },
    Item {
        label: "Duell zu zweit",
        description: "Tretet am geteilten Bildschirm gegeneinander an.",
        shot: Pair,
        action: Play(Mode::Duel),
    },
    Item {
        label: "Mehrspieler",
        description: "Erstelle eine Lobby oder tritt per IP-Adresse bei.",
        shot: Traffic,
        action: Open(Screen::Online),
    },
    Item {
        label: "Bestzeiten",
        description: "Vergleiche deine Rundenzeiten und Streckenrekorde.",
        shot: Fly,
        action: Open(Screen::Records),
    },
    Item {
        label: "Einstellungen",
        description: "Passe Bild, Ton und Präsentation an.",
        shot: Hangar,
        action: Open(Screen::Options),
    },
    Item {
        label: "Steuerung",
        description: "Sieh dir die Belegung für Tastatur und Gamepad an.",
        shot: Hero,
        action: Open(Screen::Help),
    },
    Item {
        label: "Beenden",
        description: "Schließe Jetblade und kehre zum Desktop zurück.",
        shot: Fly,
        action: Quit,
    },
];

#[derive(Default)]
struct InputFrame {
    focused: bool,
    edge: bool,
    held: bool,
    moved: bool,
    back: bool,
    hover: Option<usize>,
    click: Option<usize>,
    now: f64,
}

#[derive(Default)]
struct Gate {
    lost: bool,
    captured: Option<usize>,
    suppressed: bool,
    blocked: Vec<Key>,
}
impl Gate {
    fn read(
        &mut self,
        i: &egui::InputState,
        full: Rect,
        pad_edge: bool,
        pad_held: bool,
        quiet: bool,
    ) -> InputFrame {
        let focused = quiet || i.focused && !i.events.contains(&UiEvent::WindowFocused(false));
        self.suppressed = !focused || self.lost;
        self.lost = !focused;
        let mut f = InputFrame {
            now: i.time,
            focused: focused && !self.suppressed,
            held: pad_held || !i.keys_down.is_empty() || i.pointer.any_down(),
            moved: i.pointer.delta().length_sq() > 0.,
            edge: pad_edge,
            ..Default::default()
        };
        if self.suppressed {
            self.captured = None;
        }
        // Außerhalb des Hauptmenüs können KeyUp-Ereignisse an den
        // Hangar gegangen sein. Keine alten Sperren dorthin mitnehmen.
        self.blocked.retain(|key| i.keys_down.contains(key));
        let hit = |pos| (0..ITEMS.len()).find(|&j| skew_contains(paint::row(full, j), pos));
        for e in &i.events {
            match *e {
                UiEvent::Key {
                    key,
                    pressed,
                    repeat,
                    ..
                } => {
                    if !pressed {
                        self.blocked.retain(|&k| k != key);
                    } else if self.suppressed || repeat {
                        if !self.blocked.contains(&key) {
                            self.blocked.push(key);
                        }
                    } else if !self.blocked.contains(&key) {
                        f.edge = true;
                    }
                }
                UiEvent::PointerButton {
                    pos,
                    button,
                    pressed,
                    ..
                } if !self.suppressed => {
                    f.edge |= pressed;
                    f.back |= pressed && button == egui::PointerButton::Secondary;
                    if button == egui::PointerButton::Primary {
                        if pressed {
                            self.captured = hit(pos);
                        } else if let Some(j) = self.captured.take()
                            && hit(pos) == Some(j)
                        {
                            f.click = Some(j);
                        }
                    }
                }
                UiEvent::PointerGone => self.captured = None,
                UiEvent::MouseWheel { delta, .. } if delta.length_sq() > 0. => f.edge = true,
                _ => (),
            }
        }
        f.hover = i.pointer.hover_pos().and_then(hit);
        f
    }
}

struct Transition {
    live: Shot,
    desired: Shot,
    dwell: f32,
    visibility: f32,
    seconds: f32,
}
impl Transition {
    fn new(live: Shot) -> Self {
        Self {
            live,
            desired: live,
            dwell: 0.,
            visibility: 1.,
            seconds: 0.,
        }
    }
    fn tick(&mut self, desired: Shot, dt: f32, static_image: bool) {
        if static_image {
            *self = Self::new(desired);
            return;
        }
        if self.desired != desired {
            self.desired = desired;
            self.dwell = 0.;
        }
        self.seconds += dt;
        self.dwell += dt;
        if self.live != desired && self.dwell >= 0.105 {
            self.visibility = (self.visibility - dt / 0.145).max(0.);
            if self.visibility == 0. {
                self.live = desired;
                self.seconds = 0.;
            }
        } else {
            self.visibility = (self.visibility + dt / 0.24).min(1.);
        }
    }
}

pub(super) struct Arcade {
    preview: course::Preview,
    route: usize,
    rng: Rng,
    demo: Option<demo::Demo>,
    gate: Gate,
    pub(super) pad_edge: bool,
    pub(super) pad_held: bool,
    pub(super) right_held: bool,
    clock: f32,
    last: Option<f64>,
    idle: f64,
    reel: Transition,
    selection: f32,
    entry: f32,
    hero: usize,
    main: bool,
    activate: Option<Action>,
    art: paint::Art,
    pub(super) discard: bool,
}
impl Arcade {
    pub(super) fn new(seed: u32) -> Self {
        let mut rng = Rng(seed | 1);
        let route = [0, 1, 2, 3, 5, 6, 8, 10][(rng.next() * 8.) as usize];
        Self {
            preview: Default::default(),
            route,
            rng,
            demo: None,
            gate: Default::default(),
            pad_edge: false,
            pad_held: false,
            right_held: false,
            clock: 0.,
            last: None,
            idle: 0.,
            reel: Transition::new(Hero),
            selection: 1.,
            entry: 1.,
            hero: 0,
            main: false,
            activate: None,
            art: Default::default(),
            discard: false,
        }
    }
    pub(super) fn preview_view(&mut self, save: &mut Save, args: &[&str]) {
        self.route = 3;
        if args.contains(&"kompakt") {
            save.arcade.quality = MenuQuality::Compact;
        }
        if args.contains(&"minimal") {
            save.arcade.quality = MenuQuality::Minimal;
        }
        if args.contains(&"ruhig") {
            save.reduced_motion = true;
        }
        if args[0] == "demo" {
            self.idle = 120.;
        }
    }
    pub(super) fn suppress(&self, s: Screen) -> bool {
        s.front() && self.gate.suppressed
    }
    pub(super) fn still(&self, save: &Save) -> bool {
        self.demo.is_none() && (save.reduced_motion || save.arcade.quality == MenuQuality::Minimal)
    }
    pub(super) fn enter(&mut self, s: Screen, selected: usize) {
        self.main = s == Screen::Main;
        self.gate.blocked.clear();
        self.gate.captured = None;
        self.last = None;
        self.idle = 0.;
        self.clock = 0.;
        self.entry = 0.;
        self.selection = 0.;
        self.activate = None;
        self.reel.desired = if s == Screen::Title {
            Hero
        } else {
            ITEMS[selected].shot
        };
        self.reel.dwell = 0.;
    }
    pub(super) fn release(&mut self) {
        self.preview = Default::default();
        self.demo = None;
    }
    fn end(&mut self) {
        self.release();
        self.discard = true;
        self.route = (self.route + 1 + (self.rng.next() * (TRACKS.len() - 1) as f32) as usize)
            % TRACKS.len();
        self.hero = (self.hero + 7) % CRAFTS.len();
        self.reel = Transition::new(Hero);
        self.enter(Screen::Title, 0);
    }
    fn intent(
        &mut self,
        screen: Screen,
        f: &InputFrame,
        nav: Nav,
        selected: &mut usize,
    ) -> Option<Screen> {
        if !f.focused {
            self.last = None;
            self.idle = 0.;
            if self.demo.is_some() {
                self.end();
            }
            return None;
        }
        let elapsed = self.last.replace(f.now).map_or(0., |t| (f.now - t).max(0.));
        if screen == Screen::Title {
            self.gate.captured = None;
            if let Some(demo) = self.demo.as_mut() {
                if f.edge || f.moved || demo.advance(elapsed) {
                    self.end();
                }
            } else if f.edge {
                return Some(Screen::Main);
            } else if f.held || f.moved {
                self.idle = 0.;
            } else {
                self.idle += elapsed;
            }
        } else if nav.back || f.back {
            return Some(Screen::Title);
        } else {
            self.idle = 0.;
            let old = *selected;
            if let Some(j) = f.click {
                *selected = j;
            } else if nav.dy != 0 {
                *selected =
                    (*selected as i32 + nav.dy.signum()).rem_euclid(ITEMS.len() as i32) as usize;
            } else if !nav.ok
                && f.moved
                && let Some(j) = f.hover
            {
                *selected = j;
            }
            if *selected != old {
                self.selection = 0.;
            }
            if f.click.is_some() || nav.ok {
                self.activate = Some(ITEMS[*selected].action);
            }
        }
        None
    }
    fn due(&self, screen: Screen, settings: ArcadeSettings) -> bool {
        screen == Screen::Title
            && settings.attract
            && self.demo.is_none()
            && self.idle >= f64::from(settings.delay)
    }
    fn tick(
        &mut self,
        screen: Screen,
        sel: usize,
        dt: f32,
        save: &Save,
        browser: &course::Browser,
    ) -> Option<World> {
        let still = self.still(save);
        self.entry = if still {
            1.
        } else {
            (self.entry + dt / 0.28).min(1.)
        };
        self.selection = if still {
            1.
        } else {
            (self.selection + dt / 0.19).min(1.)
        };
        if !still {
            self.clock = (self.clock + dt) % 32.;
        } else {
            self.clock = 0.;
        }
        let desired = if screen == Screen::Title {
            [Hero, Traffic, Chase, Hangar][(self.clock / 8.) as usize % 4]
        } else {
            ITEMS[sel].shot
        };
        self.reel.tick(desired, dt, still);
        let due = self.due(screen, save.arcade);
        if still && !due {
            if self.preview.active.is_some() || self.preview.busy() {
                self.release();
                self.discard = true;
            }
            return None;
        }
        let t = browser.track(self.route);
        let upload = self.preview.poll(self.route, t);
        if due {
            if self.preview.failed.is_some() {
                self.end();
            } else if self.preview.active == Some(self.route) {
                self.demo = Some(demo::Demo::new(
                    t.clone(),
                    &mut self.rng,
                    save.reduced_motion || save.arcade.quality == MenuQuality::Minimal,
                ));
                self.idle = 0.;
            }
        }
        upload
    }
}

impl App {
    pub(super) fn front_input(&mut self, ctx: &egui::Context, full: Rect, n: &mut Nav, dt: f32) {
        let a = &mut self.arcade;
        let f = ctx.input(|i| {
            a.gate
                .read(i, full, a.pad_edge, a.pad_held, self.shot.is_some())
        });
        if self.screen == Screen::Main && f.hover.is_some() {
            ctx.set_cursor_icon(egui::CursorIcon::PointingHand);
        }
        let before = self.main_sel;
        let mut nav = *n;
        if !a.gate.blocked.is_empty() && !f.edge {
            nav = Nav::default();
        }
        let next = a.intent(self.screen, &f, nav, &mut self.main_sel);
        *n = Nav::default();
        if let Some(s) = next {
            self.go(s);
        }
        if before != self.main_sel {
            self.audio.play(Sfx::Click, 0.8, 0.);
        }
        if self.screen == Screen::Main {
            self.sel = self.main_sel;
        }
        if !f.focused {
            return;
        }
        if let Some(w) = self
            .arcade
            .tick(self.screen, self.main_sel, dt, &self.save, &self.course)
        {
            self.gpu.lock().unwrap().pending = Some(w);
        }
    }
}
