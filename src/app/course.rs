//! Gemeinsame, simulierungsfreie Streckenregie für alle fünf Modi.
use super::*;
use data::*;
use hangar::layout::Layout;
use std::cell::OnceCell;

mod camera;
mod data;
mod paint;
#[cfg(test)]
mod tests;

pub(super) fn order(cup: usize) -> &'static [usize] {
    SERIES[cup].tracks
}

impl Screen {
    pub(super) fn browser(self) -> bool {
        matches!(self, Screen::Course | Screen::Setup)
    }
}

#[derive(Clone, Copy, Default, PartialEq, Debug)]
struct Choice {
    group: usize,
    index: usize,
}
impl Choice {
    fn random(self) -> bool {
        self.group == SERIES.len()
    }
    fn id(self) -> usize {
        if self.random() {
            TRACKS.len()
        } else {
            order(self.group)[self.index]
        }
    }
    fn extra(mode: Mode) -> bool {
        !matches!(mode, Mode::Time | Mode::Cup)
    }
    fn count(mode: Mode) -> usize {
        SERIES.len() + Self::extra(mode) as usize
    }
    fn choose(&mut self, group: usize) {
        if self.group != group {
            self.index = 0;
            self.group = group;
        }
    }
    fn navigate(&mut self, n: Nav, mode: Mode) {
        if n.dy != 0 {
            let g = (self.group as i32 + n.dy).rem_euclid(Self::count(mode) as i32) as usize;
            let old = self.index;
            self.choose(g);
            if mode != Mode::Cup && !self.random() {
                self.index = old.min(order(g).len() - 1);
            }
        } else if n.dx != 0 && !self.random() {
            self.index =
                (self.index as i32 + n.dx).rem_euclid(order(self.group).len() as i32) as usize;
        }
    }
    fn start(self, mode: Mode) -> Option<usize> {
        if mode == Mode::Cup {
            Some(order(self.group)[0])
        } else if self.random() {
            None
        } else {
            Some(self.id())
        }
    }
}

#[derive(Default)]
pub(super) struct Preview {
    pub(super) active: Option<usize>,
    task: Option<(usize, WorldLoad)>,
    pub(super) failed: Option<usize>,
    elapsed: f32,
    slow_frames: u8,
    fallback: bool,
}
impl Preview {
    pub(super) fn busy(&self) -> bool { self.task.is_some() }
    // Ausreißer beim Wechsel ignorieren. Eine anhaltend langsame Vorschau
    // bleibt bis zum Verlassen der Auswahl bei den echten Rendererfotos.
    fn sample(&mut self, dt: f32) {
        self.slow_frames = if dt > 0.125 {
            self.slow_frames.saturating_add(1)
        } else {
            0
        };
        self.fallback |= self.slow_frames >= 12;
    }

    // Höchstens ein laufender Bau. Keine Warteschlange veralteter Welten.
    pub(super) fn poll(&mut self, id: usize, tr: &Arc<Track>) -> Option<World> {
        if let Some((key, rx)) = &self.task {
            let key = *key;
            let result = rx.try_recv();
            if matches!(result, Err(std::sync::mpsc::TryRecvError::Empty)) {
                return None;
            }
            self.task = None;
            if key == id {
                match result {
                    Ok((_, w)) => {
                        self.active = Some(key);
                        self.elapsed = 0.;
                        return Some(w);
                    }
                    Err(_) => self.failed = Some(key),
                }
            }
        }
        if self.active != Some(id) && self.failed != Some(id) {
            let tr = tr.clone();
            let (tx, rx) = channel();
            if std::thread::Builder::new()
                .name("Jetblade preview".into())
                .spawn(move || {
                    let w = world::build(&tr);
                    let _ = tx.send((tr, w));
                })
                .is_ok()
            {
                self.task = Some((id, rx));
            } else {
                self.failed = Some(id);
            }
        }
        None
    }
}
#[derive(Default, Copy, Clone, PartialEq)]
enum Action {
    #[default]
    None,
    Back,
    Next,
}

pub(super) struct Browser {
    routes: Vec<Route>,
    thumbnails: Vec<OnceCell<Option<egui::TextureHandle>>>,
    choice: Choice,
    preview: Preview,
    previous: Option<usize>,
    clock: f32,
    reveal: f32,
    reduced: bool,
    action: Action,
}
impl Browser {
    pub(super) fn track(&self, id: usize) -> &Arc<Track> { &self.routes[id].tr }
    pub(super) fn new(tracks: Vec<Track>) -> Self {
        Self {
            routes: tracks.into_iter().map(Route::new).collect(),
            thumbnails: (0..TRACKS.len()).map(|_| OnceCell::new()).collect(),
            choice: Choice::default(),
            preview: Preview::default(),
            previous: None,
            clock: 0.,
            reveal: 0.,
            reduced: false,
            action: Action::None,
        }
    }
    pub(super) fn select(&mut self, id: usize) {
        self.choice = SERIES
            .iter()
            .enumerate()
            .find_map(|(group, s)| {
                s.tracks
                    .iter()
                    .position(|&i| i == id)
                    .map(|index| Choice { group, index })
            })
            .unwrap_or_default();
    }
    pub(super) fn release(&mut self) {
        self.preview = Default::default();
        self.routes.truncate(TRACKS.len());
        self.previous = None;
    }
    pub(super) fn enter(&mut self) {
        self.action = Action::None;
        self.reveal = 0.;
        self.previous = None;
    }
    fn live(&self) -> bool {
        self.preview.active == Some(self.choice.id())
            && (!(self.reduced || self.preview.fallback) || self.choice.random())
    }
    pub(super) fn scene(&self, sc: &mut Scene, px: [u32; 2]) {
        if !self.live() {
            return;
        }
        let l = Layout::new(
            Rect::from_min_size(Pos2::ZERO, vec2(px[0] as f32, px[1] as f32)),
            false,
            false,
        );
        let area = paint::window(l);
        let rect = [
            area.left().round() as i32,
            px[1] as i32 - area.bottom().round() as i32,
            area.width().round() as i32,
            area.height().round() as i32,
        ];
        let id = self.choice.id();
        sc.flash = 0.;
        sc.fade = 1.;
        sc.time = self.preview.elapsed;
        sc.views
            .push(camera::fly(&self.routes[id].tr, id, sc.time, rect));
    }
    fn input(
        &mut self,
        l: Layout,
        mode: Mode,
        setup: bool,
        level: &mut usize,
        ctx: &egui::Context,
        click: bool,
        n: Nav,
    ) {
        let hover = ctx.input(|i| i.pointer.hover_pos());
        let hit = |r: Rect| hover.is_some_and(|p| r.contains(p));
        let button = |r: Rect| hover.is_some_and(|p| skew_contains(r, p));
        self.action = if n.back || click && button(l.back()) {
            Action::Back
        } else if n.ok || click && button(l.confirm(0)) {
            Action::Next
        } else {
            Action::None
        };
        let mut over = button(l.back()) || button(l.confirm(0));
        if setup {
            let step = if n.tab { 1 } else { (n.dx + n.dy).signum() };
            *level = (*level as i32 + step).rem_euclid(LEVELS.len() as i32) as usize;
            for i in 0..LEVELS.len() {
                if hit(paint::level_rect(l, i)) {
                    over = true;
                    if click {
                        *level = i;
                    }
                }
            }
        } else {
            self.choice.navigate(n, mode);
            for (i, r) in paint::groups(l, mode, self.choice) {
                if hit(r) {
                    over = true;
                    if click {
                        if self.choice.group == i && (mode == Mode::Cup || self.choice.random()) {
                            self.action = Action::Next;
                        }
                        self.choice.choose(i);
                    }
                }
            }
            for (i, r) in paint::cards(l, self.choice) {
                if hit(r) {
                    over = true;
                    if click {
                        if self.choice.index == i && mode != Mode::Cup {
                            self.action = Action::Next;
                        }
                        self.choice.index = i;
                    }
                }
            }
            for (dir, r) in paint::arrows(l, self.choice) {
                if hit(r) {
                    over = true;
                    if click {
                        self.choice.navigate(
                            Nav {
                                dx: dir,
                                ..Default::default()
                            },
                            mode,
                        );
                    }
                }
            }
        }
        if over {
            ctx.set_cursor_icon(egui::CursorIcon::PointingHand);
        }
    }
}

impl App {
    pub(super) fn prepare_browser(&mut self, ctx: &egui::Context, full: Rect, n: Nav, dt: f32) {
        let setup = self.screen == Screen::Setup;
        let b = &mut self.course;
        let prior = (b.choice, self.save.level);
        let click = ctx.input(|i| self.options.allows_click(i));
        b.input(
            Layout::new(full, false, false),
            self.mode,
            setup,
            &mut self.save.level,
            ctx,
            click,
            n,
        );
        if b.action != Action::None {
            self.audio.play(Sfx::Pick, 0.85, 0.);
        } else if prior != (b.choice, self.save.level) {
            self.audio.play(Sfx::Click, 0.7, 0.);
        }
        b.reduced = self.save.reduced_motion;
        if !b.reduced {
            b.clock = (b.clock + dt) % 120.;
            self.hangar.menu_motion(dt);
        }
        if prior.0 != b.choice {
            b.previous = Some(prior.0.id());
            b.reveal = 0.;
            b.preview.elapsed = 0.;
            b.preview.slow_frames = 0;
        }
        b.reveal = if b.reduced {
            1.
        } else {
            (b.reveal + dt / 0.23).min(1.)
        };
        if b.reveal >= 1. {
            b.previous = None;
        }
        let id = b.choice.id();
        if b.choice.random() && id == b.routes.len() {
            // Das Ziehen des Seeds wird erst beim Start verbucht.
            let seed = (Rng(self.rng.0).next() * 9999.) as u32 + 1;
            b.routes.push(Route::new(Track::random(seed)));
        }
        if !setup
            && b.live()
            && !b.choice.random()
            && b.preview.elapsed > 0.25
            && ctx.input(|i| i.focused)
        {
            b.preview.sample(ctx.input(|i| i.unstable_dt));
        }
        if !setup && (!(b.reduced || b.preview.fallback) || b.choice.random()) {
            if let Some(w) = b.preview.poll(id, &b.routes[id].tr) {
                self.gpu.lock().unwrap().pending = Some(w);
            } else if b.live() && !b.reduced {
                b.preview.elapsed = (b.preview.elapsed + dt) % (b.routes[id].tr.len / 23.);
            }
        }
    }
    pub(super) fn paint_browser(&mut self, p: &egui::Painter, full: Rect) {
        self.render_browser(p, full);
        match self.course.action {
            Action::None => (),
            Action::Back => self.go(if self.screen == Screen::Setup {
                Screen::Course
            } else {
                Screen::Tune
            }),
            Action::Next if self.screen == Screen::Course && self.mode != Mode::Time => {
                self.go(Screen::Setup)
            }
            Action::Next => self.start_selection(),
        }
    }
    fn start_selection(&mut self) {
        let choice = self.course.choice;
        let id = choice.start(self.mode);
        let key = id.unwrap_or(TRACKS.len());
        if id.is_none() {
            self.rng.next();
            self.random_seed = self.course.routes[key].tr.seed;
        }
        self.cup = (self.mode == Mode::Cup).then(|| Cup::new(choice.group));
        if self.shot.is_none() {
            self.save.store();
        }
        // Ein laufender Aufbau wechselt zum Rennlader. Eine bereits übertragene
        // Welt bleibt auf der GPU. Nur ein anderer Kurs benötigt einen neuen Bau.
        let ready = self.course.preview.active == Some(key);
        let pending = self.course.preview.task.take().filter(|(i, _)| *i == key);
        if !ready && pending.is_none() {
            self.launch(id);
            return;
        }
        let tr = self.course.routes[key].tr.clone();
        self.course.release();
        self.screen = Screen::Race;
        self.track_id = id;
        self.load_error = false;
        self.fade = 0.;
        if ready {
            self.begin(tr);
        } else {
            self.loading = pending.map(|(_, rx)| rx);
        }
    }
}

pub(super) fn fly(tr: &Track, id: Option<usize>, t: f32, rect: [i32; 4]) -> View {
    camera::fly(tr, id.unwrap_or(TRACKS.len()), t, rect)
}
pub(super) fn color(cup: usize) -> Color32 {
    SERIES[cup].light
}
pub(super) fn logo(k: &Ink, cup: usize, center: Pos2, radius: f32) {
    paint::emblem(k, center, radius, &SERIES[cup], 1.);
}
pub(super) fn distance(m: f32) -> String {
    km(m)
}
pub(super) fn records(save: &Save, id: usize, trial: bool) -> [String; 2] {
    best(save, id, trial)
}
impl Browser {
    pub(super) fn preview_card(
        &self,
        k: &Ink,
        id: usize,
        image: Rect,
        map: Rect,
        accent: Color32,
    ) -> (&str, String) {
        self.photo(k, id, image, 1.);
        let route = &self.routes[id];
        k.p.rect_filled(map, 0., a(INK, 0.9));
        route.draw_map(k, map.shrink(8. * k.k), 0., accent);
        (&route.character, route.distance(Mode::Cup))
    }
}
