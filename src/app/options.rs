//! Einstellungen im gleichen Koordinatensystem wie die übrigen Menüs.
use super::{App, Nav, STYLES, Screen};
use crate::audio::Sfx;
use crate::save::{DELAYS, FxLevel, HudSettings, HudStyle, MenuQuality, Save};
use crate::ui::*;
use eframe::egui::{
    self, Align2, Event, InputState, PointerButton, Pos2, Rect, Stroke, pos2, vec2,
};

const QUALITY: [&str; 3] = ["Schnell", "Ausgewogen", "Schön"];
const CAMERAS: [&str; 3] = ["Nah", "Weit", "Cockpit"];

#[derive(Clone, Copy)]
enum Setting {
    MenuScene,
    Attract,
    Wait,
    Music,
    Effects,
    Quality,
    Style,
    Camera,
    Fullscreen,
    Motion,
    Design,
    Size,
    Background,
    Text,
    Map,
    Messages,
    Animations,
    Speed,
    Fov,
    Trails,
    Collisions,
    Profile,
    TrackIntro,
    Grid,
    Drivers,
    Lights,
    Finish,
    Awards,
}

use Setting::*;
const ROWS: [(Setting, &str); 7] = [
    (Music, "Musik"),
    (Effects, "Geräusche"),
    (Quality, "Grafik"),
    (Style, "Look"),
    (Camera, "Kamera"),
    (Fullscreen, "Vollbild"),
    (Motion, "Kamera & Menüs"),
];

const ARCADE_ROWS: [(Setting, &str); 3] = [
    (MenuScene, "Menüinszenierung"),
    (Attract, "Attract Mode"),
    (Wait, "Wartezeit"),
];
const HUD_ROWS: [(Setting, &str); 7] = [
    (Design, "HUD-Stil"),
    (Size, "HUD-Größe"),
    (Background, "HUD-Hintergrund"),
    (Text, "HUD-Schrift"),
    (Map, "Minimap"),
    (Messages, "Rennmeldungen"),
    (Animations, "HUD-Animationen"),
];
const STAGE_ROWS: [(Setting, &str); 7] = [
    (Profile, "Profil"),
    (TrackIntro, "Streckenintro"),
    (Grid, "Startaufstellung"),
    (Drivers, "Fahrerpräsentation"),
    (Lights, "Countdown"),
    (Finish, "Zieleinlauf"),
    (Awards, "Siegerehrung"),
];
const FX_ROWS: [(Setting, &str); 4] = [
    (Speed, "Geschwindigkeitseffekte"),
    (Fov, "Dynamisches Sichtfeld"),
    (Trails, "Triebwerksspuren"),
    (Collisions, "Kollisionspartikel"),
];

const LEVELS: [(FxLevel, &str); 4] = [
    (FxLevel::Off, "Aus"),
    (FxLevel::Subtle, "Dezent"),
    (FxLevel::Normal, "Normal"),
    (FxLevel::Strong, "Intensiv"),
];

fn level_index(level: FxLevel) -> usize {
    LEVELS.iter().position(|v| v.0 == level).unwrap_or(2)
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(super) enum Page {
    #[default]
    Game,
    Hud,
    Visuals,
    Staging,
    Arcade,
}

impl Page {
    const ALL: [Self; 4] = [Self::Game, Self::Hud, Self::Visuals, Self::Staging];

    fn next(self) -> Self {
        if self == Self::Arcade {
            return Self::Game;
        }
        Self::ALL[(self as usize + 1) % Self::ALL.len()]
    }
}

const DESIGNS: [(HudStyle, &str); 3] = [
    (HudStyle::Classic, "Klassisch"),
    (HudStyle::Modern, "Modern"),
    (HudStyle::Minimal, "Minimal"),
];

fn design_index(hud: &HudSettings) -> usize {
    DESIGNS.iter().position(|v| v.0 == hud.style).unwrap_or(1)
}

fn percent(volume: f32) -> i32 {
    (volume * 100.0).round().clamp(0.0, 100.0) as i32
}

enum Value {
    Slider(i32, f32),
    Choice(&'static str),
    Toggle(bool, &'static str),
}

impl Setting {
    fn value(self, save: &Save) -> Value {
        match self {
            Music | Effects | Size | Background | Text => {
                let (v, min, max) = self.range(save);
                Value::Slider(v, (v - min) as f32 / (max - min) as f32)
            }
            Profile => Value::Choice(
                ["Vollständig", "Kompakt", "Minimal", "Individuell"][save.presentation.profile()],
            ),
            TrackIntro => Value::Choice(save.presentation.track.label("Aus")),
            Grid => Value::Choice(save.presentation.grid.label("Aus")),
            Drivers => Value::Choice(save.presentation.drivers.label("Aus")),
            Lights => Value::Choice(if save.presentation.hybrid {
                "Hybrid"
            } else {
                "Einfach"
            }),
            Finish => Value::Choice(save.presentation.finish.label("Einblendung")),
            Awards => Value::Choice(save.presentation.awards.label("Statisch")),
            Speed => Value::Choice(LEVELS[level_index(save.effects.speed)].1),
            Trails => Value::Choice(LEVELS[level_index(save.effects.trails)].1),
            Fov | Collisions => {
                let on = if matches!(self, Fov) {
                    save.effects.dynamic_fov
                } else {
                    save.effects.collisions
                };
                Value::Toggle(on, if on { "An" } else { "Aus" })
            }
            Design => Value::Choice(DESIGNS[design_index(&save.hud)].1),
            Map => Value::Toggle(
                save.hud.minimap,
                if save.hud.minimap { "An" } else { "Aus" },
            ),
            Messages => Value::Toggle(
                save.hud.messages,
                if save.hud.messages { "An" } else { "Aus" },
            ),
            Animations => Value::Toggle(
                save.hud.animations,
                if save.hud.animations {
                    "An"
                } else {
                    "Reduziert"
                },
            ),
            MenuScene => Value::Choice(save.arcade.quality.label()),
            Attract => Value::Toggle(
                save.arcade.attract,
                if save.arcade.attract { "An" } else { "Aus" },
            ),
            Wait => Value::Choice(match save.arcade.delay {
                15 => "15 s",
                60 => "60 s",
                120 => "120 s",
                _ => "30 s",
            }),
            Quality => Value::Choice(QUALITY[save.quality]),
            Style => Value::Choice(STYLES[save.style]),
            Camera => Value::Choice(CAMERAS[save.cam]),
            Fullscreen => {
                Value::Toggle(save.fullscreen, if save.fullscreen { "An" } else { "Aus" })
            }
            Motion => Value::Toggle(
                save.reduced_motion,
                if save.reduced_motion {
                    "Reduziert"
                } else {
                    "Normal"
                },
            ),
        }
    }

    fn range(self, save: &Save) -> (i32, i32, i32) {
        let (value, (min, max)) = match self {
            Music => (percent(save.music) as u8, (0, 100)),
            Effects => (percent(save.sfx) as u8, (0, 100)),
            Size => (save.hud.size, HudSettings::SIZE),
            Background => (save.hud.background_opacity, HudSettings::BACKGROUND),
            Text => (save.hud.text_opacity, HudSettings::TEXT),
            _ => unreachable!("Nur für Schieberegler"),
        };
        (value.into(), min.into(), max.into())
    }

    fn set(self, save: &mut Save, value: i32) -> bool {
        let (old, min, max) = self.range(save);
        let value = value.clamp(min, max);
        match self {
            Music | Effects => {
                let v = if matches!(self, Music) {
                    &mut save.music
                } else {
                    &mut save.sfx
                };
                let next = value as f32 / 100.0;
                return std::mem::replace(v, next) != next;
            }
            Size => save.hud.size = value as u8,
            Background => save.hud.background_opacity = value as u8,
            Text => save.hud.text_opacity = value as u8,
            _ => unreachable!(),
        }
        old != value
    }

    fn step(self, save: &mut Save, direction: i32) -> bool {
        let cycle =
            |i: usize, count: usize| (i as i32 + direction).rem_euclid(count as i32) as usize;
        match self {
            Music | Effects | Size | Background | Text => {
                return self.set(save, self.range(save).0 + direction * 5);
            }
            Profile => save.presentation.cycle(direction),
            TrackIntro => save.presentation.track.step(direction),
            Grid => save.presentation.grid.step(direction),
            Drivers => save.presentation.drivers.step(direction),
            Lights => save.presentation.hybrid = !save.presentation.hybrid,
            Finish => save.presentation.finish.step(direction),
            Awards => save.presentation.awards.step(direction),
            Speed | Trails => {
                let level = if matches!(self, Speed) {
                    &mut save.effects.speed
                } else {
                    &mut save.effects.trails
                };
                *level = LEVELS[cycle(level_index(*level), LEVELS.len())].0;
            }
            Fov => save.effects.dynamic_fov = !save.effects.dynamic_fov,
            Collisions => save.effects.collisions = !save.effects.collisions,
            Design => save.hud.style = DESIGNS[cycle(design_index(&save.hud), DESIGNS.len())].0,
            Map => save.hud.minimap = !save.hud.minimap,
            Messages => save.hud.messages = !save.hud.messages,
            Animations => save.hud.animations = !save.hud.animations,
            MenuScene => {
                save.arcade.quality =
                    MenuQuality::ALL[cycle(save.arcade.quality as usize, MenuQuality::ALL.len())]
            }
            Attract => save.arcade.attract = !save.arcade.attract,
            Wait => {
                let current = DELAYS
                    .iter()
                    .position(|&n| n == save.arcade.delay)
                    .unwrap_or(1);
                save.arcade.delay = DELAYS[cycle(current, DELAYS.len())];
            }
            Quality => save.quality = cycle(save.quality, QUALITY.len()),
            Style => save.style = cycle(save.style, STYLES.len()),
            Camera => save.cam = cycle(save.cam, CAMERAS.len()),
            Fullscreen => save.fullscreen = !save.fullscreen,
            Motion => save.reduced_motion = !save.reduced_motion,
        }
        true
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Control {
    Less,
    More,
    Slider,
    Switch,
    Page(Page),
    Back,
}

#[derive(Clone, Copy)]
struct Row {
    area: Rect,
    less: Rect,
    more: Rect,
    slider: Rect,
    switch: Rect,
}

impl Row {
    fn new(origin: Pos2, z: f32, index: usize) -> Self {
        let area = Rect::from_min_size(
            origin + vec2(46.0, 140.0 + index as f32 * 72.0) * z,
            vec2(764.0, 60.0) * z,
        );
        let rect =
            |x, w, h| Rect::from_center_size(area.left_center() + vec2(x * z, 0.0), vec2(w, h) * z);
        Self {
            area,
            less: rect(334.0, 56.0, 44.0),
            more: rect(710.0, 56.0, 44.0),
            slider: rect(478.0, 208.0, 34.0),
            switch: rect(690.0, 96.0, 42.0),
        }
    }

    fn tab(self, page: Page) -> Rect {
        let z = self.area.height() / 60.0;
        if page == Page::Arcade {
            return Rect::from_min_size(self.area.min + vec2(290., 529.) * z, vec2(292., 48.) * z);
        }
        Rect::from_min_size(
            self.area.min + vec2(435.0 + page as usize as f32 * 161.0, -93.0) * z,
            vec2(155.0, 48.0) * z,
        )
    }

    fn back(self) -> Rect {
        let z = self.area.height() / 60.0;
        Rect::from_min_size(self.area.min + vec2(596., 529.) * z, vec2(155., 48.) * z)
    }

    fn hit(self, setting: Setting, p: Pos2) -> Option<Control> {
        if matches!(
            setting,
            Attract | Fullscreen | Motion | Map | Messages | Animations | Fov | Collisions
        ) {
            return skew_contains(self.switch, p).then_some(Control::Switch);
        }
        if skew_contains(self.less, p) {
            Some(Control::Less)
        } else if skew_contains(self.more, p) {
            Some(Control::More)
        } else if matches!(setting, Music | Effects | Size | Background | Text)
            && self.slider.contains(p)
        {
            Some(Control::Slider)
        } else {
            None
        }
    }

    // Die Enden liegen je eine halbe Griffbreite innerhalb der Fläche.
    fn rail(self) -> std::ops::RangeInclusive<f32> {
        let r = self.slider.shrink(self.slider.height() * 0.25);
        r.left()..=r.right()
    }

    fn fraction(self, x: f32) -> f32 {
        egui::remap_clamp(x, self.rail(), 0.0..=1.0)
    }
}

// Tastenwiederholungen beim Wechsel der Zeile bleiben möglich. Ein gehaltener
// Bestätigungsknopf darf aber z. B. nicht laufend den Fensterzustand wechseln.
pub(super) fn pressed(i: &InputState, target: egui::Key) -> bool {
    i.events.iter().any(
        |e| matches!(e, Event::Key { key, pressed: true, repeat: false, .. } if *key == target),
    )
}

#[derive(Default)]
pub(super) struct Interaction {
    pub(super) page: Page,
    held: Option<Control>,
    dirty: bool,
    // Ein in den Einstellungen begonnener Klick gehört nie dem Folgemenü.
    block_click: bool,
}

impl Interaction {
    fn items(&self) -> &'static [(Setting, &'static str)] {
        match self.page {
            Page::Arcade => &ARCADE_ROWS,
            Page::Game => &ROWS,
            Page::Hud => &HUD_ROWS,
            Page::Visuals => &FX_ROWS,
            Page::Staging => &STAGE_ROWS,
        }
    }

    pub(super) fn begin_frame(&mut self, i: &InputState) {
        if self.block_click && i.pointer.primary_pressed() {
            self.block_click = false;
        }
    }

    pub(super) fn allows_click(&self, i: &InputState) -> bool {
        !self.block_click && i.pointer.primary_clicked()
    }

    pub(super) fn allows_shortcut(&self, input: &InputState, n: Nav) -> bool {
        input.focused
            && self.held.is_none()
            && !input.pointer.primary_pressed()
            && !n.back
            && n.dx == 0
            && !n.ok
    }

    pub(super) fn finish(&mut self, save: &Save) {
        self.held = None;
        if std::mem::take(&mut self.dirty) {
            save.store();
        }
    }

    // Solange die Maus ein Element hält, bleibt auch die Auswahl daran gebunden.
    fn input(
        &mut self,
        rows: &[Row; ROWS.len()],
        sel: &mut usize,
        save: &mut Save,
        i: &InputState,
        n: Nav,
    ) -> bool {
        self.block_click = i.pointer.primary_down();
        if !i.focused || i.events.contains(&Event::WindowFocused(false)) {
            self.held = None;
            return false;
        }
        if n.back {
            self.held = None;
            return true;
        }
        let arcade = n.menu || pressed(i, egui::Key::M);
        if (n.tab || arcade)
            && self.held.is_none()
            && !i.pointer.primary_down()
            && !i.pointer.primary_released()
        {
            self.page = if arcade && self.page != Page::Arcade {
                Page::Arcade
            } else {
                self.page.next()
            };
            *sel = 0;
            return false;
        }
        let items = self.items();
        let rows = &rows[..items.len()];
        let mut mouse = self.held.is_some();
        for event in &i.events {
            let pos = match *event {
                Event::PointerButton {
                    pos,
                    button: PointerButton::Primary,
                    pressed: true,
                    ..
                } => {
                    mouse = true;
                    if self.held.is_none() && skew_contains(rows[0].back(), pos) {
                        self.held = Some(Control::Back);
                        continue;
                    }
                    if self.held.is_none()
                        && let Some(page) = Page::ALL
                            .into_iter()
                            .chain([Page::Arcade])
                            .find(|&v| skew_contains(rows[0].tab(v), pos))
                    {
                        self.held = Some(Control::Page(page));
                        continue;
                    }
                    if self.held.is_none()
                        && let Some(index) = rows.iter().position(|r| skew_contains(r.area, pos))
                    {
                        *sel = index;
                        self.held = rows[index].hit(items[index].0, pos);
                    }
                    pos
                }
                Event::PointerMoved(pos) => pos,
                Event::PointerButton {
                    pos,
                    button: PointerButton::Primary,
                    pressed: false,
                    ..
                } => {
                    mouse = true;
                    if let Some(key) = self.held.take() {
                        if key == Control::Back {
                            return skew_contains(rows[0].back(), pos);
                        }
                        if let Control::Page(page) = key {
                            if skew_contains(rows[0].tab(page), pos) {
                                self.page = page;
                                *sel = 0;
                            }
                            return false;
                        }
                        let setting = items[*sel].0;
                        if key == Control::Slider {
                            self.slide(save, setting, rows[*sel], pos.x);
                        } else if rows[*sel].hit(setting, pos) == Some(key) {
                            self.dirty |=
                                setting.step(save, if key == Control::Less { -1 } else { 1 });
                        }
                    }
                    continue;
                }
                Event::PointerGone => {
                    self.held = None;
                    continue;
                }
                _ => continue,
            };
            if self.held == Some(Control::Slider) {
                self.slide(save, items[*sel].0, rows[*sel], pos.x);
            }
        }
        if !i.pointer.primary_down() {
            self.held = None;
        }
        if mouse {
            return false;
        }
        if n.dy != 0 {
            *sel = (*sel as i32 + n.dy.signum()).rem_euclid(items.len() as i32) as usize;
        }
        if n.dx != 0 || n.ok {
            self.dirty |= items[*sel]
                .0
                .step(save, if n.dx != 0 { n.dx.signum() } else { 1 });
        } else if n.dy == 0
            && i.pointer.delta().length_sq() > 0.0
            && let Some(pos) = i.pointer.hover_pos()
            && let Some(index) = rows.iter().position(|r| skew_contains(r.area, pos))
        {
            *sel = index;
        }
        false
    }

    fn slide(&mut self, save: &mut Save, setting: Setting, row: Row, x: f32) {
        let (_, min, max) = setting.range(save);
        let next = egui::lerp(min as f32..=max as f32, row.fraction(x));
        self.dirty |= setting.set(save, next.round() as i32);
    }
}

impl App {
    pub(super) fn menu_options(&mut self, ctx: &egui::Context, k: &Ink, full: Rect, n: Nav) {
        let z = k.k;
        let rows = std::array::from_fn(|i| Row::new(full.min, z, i));
        let before = (self.save.music, self.save.sfx);
        let fullscreen = self.save.fullscreen;
        let selected = self.sel;
        let old_page = self.options.page;
        let camera = self.save.cam;
        let projection = (self.save.reduced_motion, self.save.effects.dynamic_fov);
        let style = self.save.hud.style;
        let (pointer, back) = ctx.input(|i| {
            let back = self
                .options
                .input(&rows, &mut self.sel, &mut self.save, i, n);
            (i.pointer.hover_pos().filter(|_| i.focused), back)
        });
        if self.paused {
            if camera != self.save.cam {
                self.cams.iter_mut().for_each(|c| c.fresh = true);
                self.cameras(0.0);
            } else if projection != (self.save.reduced_motion, self.save.effects.dynamic_fov) {
                self.cameras(0.0);
            }
            if style == HudStyle::Classic && style != self.save.hud.style {
                self.sync_hud();
            }
            if !self.save.hud.messages {
                self.notes = [None, None];
            }
        }
        if before != (self.save.music, self.save.sfx) {
            self.audio.volumes(self.save.music, self.save.sfx);
        }
        if fullscreen != self.save.fullscreen {
            ctx.send_viewport_cmd(egui::ViewportCommand::Fullscreen(self.save.fullscreen));
        }
        if self.options.held.is_none() && self.options.dirty {
            self.options.finish(&self.save);
            self.audio.play(Sfx::Pick, 0.8, 0.0);
        } else if old_page != self.options.page || (selected != self.sel && n.dy != 0) {
            self.audio.play(Sfx::Click, 0.8, 0.0);
        }

        k.fade_x(full, a(INK, 0.88), a(INK, 0.0));
        k.slant(
            full.min + vec2(56.0, 26.0) * z,
            Align2::LEFT_TOP,
            "Einstellungen",
            W::Black,
            58.0,
            PAPER,
        );
        for (control, label, r) in [
            (Control::Page(Page::Game), "Spiel", rows[0].tab(Page::Game)),
            (Control::Page(Page::Hud), "Renn-HUD", rows[0].tab(Page::Hud)),
            (
                Control::Page(Page::Visuals),
                "Effekte",
                rows[0].tab(Page::Visuals),
            ),
            (
                Control::Page(Page::Staging),
                "Präsentation",
                rows[0].tab(Page::Staging),
            ),
            (
                Control::Page(Page::Arcade),
                "Titel & Menü   M / X",
                rows[0].tab(Page::Arcade),
            ),
            (Control::Back, "Zurück", rows[0].back()),
        ] {
            let hot = pointer.is_some_and(|p| skew_contains(r, p))
                && (self.options.held.is_none() || self.options.held == Some(control));
            if hot {
                ctx.set_cursor_icon(egui::CursorIcon::PointingHand);
            }
            let bg = if hot && self.options.held.is_some() {
                GOLD
            } else if hot {
                PAPER
            } else if control == Control::Page(self.options.page) {
                RED
            } else {
                INK
            };
            k.skew(r, bg);
            k.text(
                r.center(),
                Align2::CENTER_CENTER,
                label,
                W::Black,
                if label == "Präsentation" { 22. } else { 28.0 },
                if bg == INK { PAPER } else { INK },
            );
        }
        for (index, (row, &(setting, label))) in rows.iter().zip(self.options.items()).enumerate() {
            let on = index == self.sel;
            let hit = pointer.and_then(|p| row.hit(setting, p));
            let hover = hit
                .filter(|&c| self.options.held.is_none() || (on && self.options.held == Some(c)));
            let held = self
                .options
                .held
                .filter(|&c| on && (c == Control::Slider || hover == Some(c)));
            if hover.is_some() || held == Some(Control::Slider) {
                ctx.set_cursor_icon(
                    if hover == Some(Control::Slider) || held == Some(Control::Slider) {
                        egui::CursorIcon::ResizeHorizontal
                    } else {
                        egui::CursorIcon::PointingHand
                    },
                );
            }
            k.skew(row.area, if on { RED } else { a(INK, 0.80) });
            let fg = if on { INK } else { PAPER };
            k.text(
                row.area.left_center() + vec2(30.0 * z, 0.0),
                Align2::LEFT_CENTER,
                label,
                W::Bold,
                if matches!(self.options.page, Page::Staging | Page::Arcade) {
                    26.
                } else if self.options.page == Page::Visuals {
                    30.0
                } else {
                    36.0
                },
                fg,
            );

            row.draw(k, setting.value(&self.save), fg, hover, held);
        }
        if matches!(self.options.page, Page::Visuals | Page::Arcade) {
            let hint = if self.options.page == Page::Arcade {
                if self.save.reduced_motion {
                    "Bewegung reduziert · Stilles Titelbild und ruhige Demokamera"
                } else {
                    "Die KI-Demo startet nur bei Inaktivität auf dem Titelbildschirm."
                }
            } else if self.save.reduced_motion {
                "Kamera reduziert · Sichtfeld fest, keine Randlinien oder Kamerastöße"
            } else {
                "Geschwindigkeitseffekte steuern Randlinien, Luftstrom und Drift."
            };
            let rect = Rect::from_min_size(rows[4].area.min, vec2(764., 50.) * z);
            k.skew(rect, a(INK, 0.80));
            k.text(
                rect.left_center() + vec2(30., 0.) * z,
                Align2::LEFT_CENTER,
                hint,
                W::Bold,
                23.,
                MINT,
            );
        }
        self.foot(
            k,
            full,
            "Tab / Y: Seite wechseln     Links/Rechts: ändern     Esc: zurück",
        );
        if back {
            if self.paused {
                self.go(Screen::Race);
                self.sel = super::pause::SETTINGS;
            } else {
                self.go(Screen::Main);
            }
        }
    }
}

impl Row {
    fn draw(
        &self,
        k: &Ink,
        value: Value,
        fg: egui::Color32,
        hover: Option<Control>,
        held: Option<Control>,
    ) {
        let z = k.k;
        let button = |r: Rect, c: Control| {
            let active = held == Some(c);
            let hot = hover == Some(c);
            k.skew(
                r,
                if active {
                    GOLD
                } else if hot {
                    PAPER
                } else {
                    INK
                },
            );
            if !active && !hot {
                k.skew_line(
                    r,
                    Stroke::new(1.6 * z, if fg == INK { PAPER } else { a(PAPER, 0.6) }),
                );
            }
            if active || hot { INK } else { PAPER }
        };

        let volume = match value {
            Value::Toggle(enabled, value) => {
                k.text(
                    self.switch.left_center() - vec2(18.0 * z, 0.0),
                    Align2::RIGHT_CENTER,
                    value,
                    W::Black,
                    32.0,
                    fg,
                );
                let accent = button(self.switch, Control::Switch);
                let knob = self.switch.center() + vec2(if enabled { 21.0 } else { -21.0 }, 0.0) * z;
                let r = Rect::from_center_size(knob, vec2(36.0, 30.0) * z);
                if enabled {
                    k.skew(r, if accent == INK { INK } else { MINT });
                } else {
                    k.skew_line(r, Stroke::new(3.0 * z, accent));
                }

                return;
            }
            Value::Slider(v, fill) => {
                self.draw_slider(
                    k,
                    v,
                    fill,
                    fg,
                    hover == Some(Control::Slider),
                    held == Some(Control::Slider),
                );
                true
            }
            Value::Choice(text) => {
                k.text(
                    self.less.center().lerp(self.more.center(), 0.5),
                    Align2::CENTER_CENTER,
                    text,
                    W::Black,
                    32.0,
                    fg,
                );

                false
            }
        };
        for (r, c, sign) in [
            (self.less, Control::Less, -1.0),
            (self.more, Control::More, 1.0),
        ] {
            let color = button(r, c);
            let line = Stroke::new(4.0 * z, color);
            let at = |x, y| r.center() + vec2(x, y) * z;
            if volume {
                k.p.line_segment([at(-10.0, 0.0), at(10.0, 0.0)], line);
                if sign > 0.0 {
                    k.p.line_segment([at(0.0, -10.0), at(0.0, 10.0)], line);
                }
            } else {
                k.p.line(
                    vec![
                        at(-sign * 5.0, -10.0),
                        at(sign * 5.0, 0.0),
                        at(-sign * 5.0, 10.0),
                    ],
                    line,
                );
            }
        }
    }

    fn draw_slider(
        &self,
        k: &Ink,
        v: i32,
        fraction: f32,
        fg: egui::Color32,
        hot: bool,
        dragging: bool,
    ) {
        let z = k.k;
        let r = self.slider;

        let fill = if dragging {
            GOLD
        } else if hot {
            MINT
        } else {
            RED
        };
        let rail = self.rail();
        let x = egui::lerp(rail.clone(), fraction);
        k.p.rect_filled(r, 0.0, INK);
        let bar = Rect::from_x_y_ranges(rail, r.center().y - 5.0 * z..=r.center().y + 5.0 * z);
        k.p.rect_filled(bar, 0.0, a(PAPER, 0.3));
        if fraction > 0.0 {
            k.p.rect_filled(
                Rect::from_min_max(bar.min, pos2(x, bar.bottom())),
                0.0,
                fill,
            );
        }
        let grip = Rect::from_center_size(
            pos2(x, r.center().y),
            vec2(16.0, if dragging { 32.0 } else { 26.0 }) * z,
        );
        k.skew(grip, if dragging || hot { fill } else { PAPER });
        k.text(
            pos2((r.right() + self.more.left()) * 0.5, r.center().y),
            Align2::CENTER_CENTER,
            &format!("{v} %"),
            W::Black,
            29.0,
            fg,
        );
    }
}

#[cfg(test)]
mod tests;
