//! Lobby und Netzwerkrennen im Spiel. Das Netz selbst liegt in `crate::net`.
use super::hangar::paint::{ICE, LEFT, LINE, PANEL, PLAYER, RIGHT, button, frame, text};
use super::*;
use crate::net::link::{Session, addresses, literal};
use crate::net::{NAME, PORT, Phase, Player, Profile, SEATS, Settings, Setup, clean_name};
use std::hash::{BuildHasher, RandomState};
use std::net::IpAddr;

#[derive(Default)]
pub(super) struct Online {
    pub(super) session: Option<Session>,
    /// laufendes oder zuletzt gefahrenes Rennen
    race: Option<(Setup, usize, Vec<Player>)>,
    message: Option<String>,
    copied: f32,
    /// Prüfansicht: startet von selbst und fährt mit Autopilot
    demo: bool,
    own: [Option<IpAddr>; 2],
    over: f32,
    /// Uhrzeit des letzten Rechnens, unabhängig von gezeichneten Bildern
    last: f64,
    /// Auswahl in der Zeile „Entfernen“
    guest: usize,
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Row {
    Name,
    Create,
    Address,
    Join,
    Craft,
    Tune,
    Track,
    Level,
    Ai,
    Ready,
    Start,
    Copy(usize),
    Kick,
    Leave,
}
use Row::*;

impl Row {
    fn typing(self) -> bool {
        matches!(self, Name | Address)
    }
    fn cycles(self) -> bool {
        matches!(self, Craft | Tune | Track | Level | Ai | Kick)
    }
}

/// Zeichen, die in Adressen und Rechnernamen vorkommen
fn address_char(c: char) -> bool {
    c.is_ascii_alphanumeric() || ".:-_[]%".contains(c)
}

fn typed(field: &mut String, max: usize, ok: impl Fn(char) -> bool, i: &egui::InputState) -> bool {
    let before = field.clone();
    for e in &i.events {
        match e {
            egui::Event::Text(s) | egui::Event::Paste(s) => {
                for c in s.chars().filter(|c| !c.is_control() && ok(*c)) {
                    if field.chars().count() < max {
                        field.push(c);
                    }
                }
            }
            egui::Event::Key { key: Key::Backspace, pressed: true, .. } => {
                field.pop();
            }
            _ => {}
        }
    }
    before != *field
}

impl Online {
    pub(super) fn on(&self) -> bool {
        self.session.is_some()
    }

    pub(super) fn demo(&self) -> bool {
        self.demo
    }

    /// Name des Spielers auf diesem Platz, nur im Netzwerkrennen.
    pub(super) fn name(&self, seat: Option<usize>) -> Option<&str> {
        let (_, _, players) = self.race.as_ref().filter(|_| self.on())?;
        Some(&players.get(seat?)?.me.name)
    }

    fn others(&self) -> impl Iterator<Item = &Player> {
        let v = self.session.as_ref().and_then(|s| s.guest.view.as_ref());
        v.into_iter().flat_map(|v| v.players.iter().enumerate().filter(|(i, _)| *i != v.host).map(|(_, p)| p))
    }

    fn chosen(&self) -> Option<&Player> {
        self.others().nth(self.guest % self.others().count().max(1))
    }

    fn phase(&self) -> Option<Phase> {
        self.session.as_ref()?.guest.view.as_ref().map(|v| v.phase)
    }

    fn rows(&self) -> Vec<Row> {
        let Some(s) = &self.session else { return vec![Name, Create, Address, Join, Leave] };
        if s.guest.view.is_none() {
            return vec![Leave];
        }
        if s.table.is_none() {
            return vec![Craft, Tune, Ready, Leave];
        }
        let mut v = vec![Craft, Tune, Track, Level, Ai, Start];
        v.extend((0..2).filter(|&i| self.own[i].is_some()).map(Copy));
        if self.others().count() > 0 {
            v.push(Kick);
        }
        v.push(Leave);
        v
    }
}

impl App {
    pub(super) fn typing(&self) -> bool {
        self.screen == Screen::Online && self.online.rows().get(self.sel).is_some_and(|r| r.typing())
    }

    fn profile(&self, ready: bool) -> Profile {
        Profile { name: clean_name(&self.save.pilot), craft: self.save.craft[0], tune: self.save.tune[0], ready }
    }

    fn keep(&self) {
        if self.shot.is_none() {
            self.save.store();
        }
    }

    pub(super) fn leave_online(&mut self, message: Option<String>) {
        self.online.session = None;
        self.online.race = None;
        self.online.message = message;
        self.to_menu();
        self.go(Screen::Online);
    }

    /// Jedes Bild, egal welcher Bildschirm offen ist. Hält die Verbindung und folgt dem Host.
    pub(super) fn poll_online(&mut self) {
        let Some(mut s) = self.online.session.take() else { return };
        s.poll();
        let now = s.now();
        let lost = if let Some(e) = s.error.take() {
            Some(e)
        } else if s.guest.closed {
            Some("Der Host hat die Lobby geschlossen.".into())
        } else if s.guest.lost(now) {
            Some(if s.guest.view.is_some() {
                "Verbindung zum Host verloren.".into()
            } else {
                format!("Keine Antwort. Stimmt die Adresse, läuft dort eine Lobby und ist UDP-Port {PORT} freigegeben?")
            })
        } else {
            None
        };
        if lost.is_some() {
            drop(s);
            self.leave_online(lost);
            return;
        }
        let view = s.guest.view.clone();
        if let Some(v) = &view {
            if v.phase == Phase::Lobby {
                // Der Host ist immer bereit, er startet ja selbst
                let ready = s.table.is_some() || s.guest.me.ready;
                let me = self.profile(ready);
                if me != s.guest.me {
                    s.guest.me = me;
                    s.guest.touch();
                }
                s.guest.start |= self.online.demo && v.players.len() == 3 && v.players.iter().all(|p| p.me.ready) && self.online.race.is_none();
            }
            let fresh = v.setup.as_ref().filter(|n| self.online.race.as_ref().is_none_or(|(o, ..)| o.id != n.id));
            if let Some(setup) = fresh.filter(|_| matches!(v.phase, Phase::Loading | Phase::Racing)) {
                s.guest.end();
                self.online.race = Some((setup.clone(), v.seat, v.players.clone()));
                self.online.over = 0.0;
                self.mode = Mode::Single;
                self.cup = None;
                self.auto = false;
                self.paused = false;
                self.random_seed = setup.seed % 9973;
                self.audio.play(Sfx::Pick, 1.0, 0.0);
                self.launch(setup.settings.track);
            }
        }
        self.online.session = Some(s);
        // Rennen vorbei, ohne dass dieses Spiel die Wertung gesehen hat
        if view.is_some_and(|v| v.phase == Phase::Lobby) && self.screen == Screen::Race {
            self.to_lobby();
        }
    }

    pub(super) fn to_lobby(&mut self) {
        if let (Some(s), Some((setup, ..))) = (&mut self.online.session, &self.online.race) {
            s.guest.end();
            s.guest.back = setup.id;
            s.guest.touch();
        }
        self.to_menu();
        self.go(Screen::Online);
    }

    /// Startfeld wie bei allen anderen aufbauen.
    pub(super) fn online_race(&mut self, tr: Arc<track::Track>) -> Option<Race> {
        let s = self.online.session.as_mut()?;
        let (setup, seat, players) = self.online.race.as_ref()?;
        let mut r = setup.race(tr, players);
        s.guest.begin(setup, *seat, &mut r);
        Some(r)
    }

    pub(super) fn run_online(&mut self) {
        let Some(mut r) = self.race.take() else { return };
        let s = self.online.session.as_mut().unwrap();
        let now = s.now();
        let dt = (now - self.online.last).clamp(0.0, 0.25) as f32;
        self.online.last = now;
        let input = if self.online.demo { r.think(r.ships.iter().position(|s| s.human.is_some()).unwrap_or(0)) } else { self.pend[0] };
        let a = s.guest.advance(&mut r, now, dt as f64, input);
        s.flush();
        self.pend = [Input::default(); 2];
        for e in &a.events {
            if let Event::Kick(i) = e {
                self.motion[*i].kick();
            }
        }
        for _ in 0..a.steps.min(30) {
            for (motion, ship) in self.motion.iter_mut().zip(&r.ships) {
                motion.step(ship, DT);
            }
        }
        if !self.stage.closed {
            self.stage.telemetry.observe(&r);
        }
        self.race = Some(r);
        self.update_hud();
        for e in a.events {
            self.event(e);
        }
        if self.online.phase() == Some(Phase::Over) {
            // Einen Moment warten, bis der Endstand aller Gleiter angekommen ist
            self.online.over += dt;
            if self.online.over > 0.9 {
                self.close_race();
                self.paused = false;
                self.stage.show_race();
                self.go(Screen::Results);
            }
        }
    }

    // ------------------------------------------------------------ Bedienung

    fn act(&mut self, ctx: &egui::Context, row: Row, step: i32) {
        let cycle = |v: usize, n: usize| (v as i32 + step.signum()).rem_euclid(n as i32) as usize;
        self.audio.play(if row.cycles() { Sfx::Click } else { Sfx::Pick }, 0.8, 0.0);
        match row {
            Name | Address => {}
            Create | Join => {
                self.save.pilot = clean_name(&self.save.pilot);
                self.keep();
                let id = RandomState::new().hash_one(std::process::id());
                let me = self.profile(row == Create);
                self.online.message = None;
                self.online.race = None;
                if row == Join {
                    if self.save.table.trim().is_empty() {
                        self.online.message = Some("Trag zuerst die Adresse des Hosts ein.".into());
                        return;
                    }
                    self.online.session = Some(Session::join(id, me, &self.save.table));
                } else {
                    match Session::host(id, me, Settings { track: Some(0), level: self.save.level, ai: true }) {
                        Ok(s) => {
                            self.online.session = Some(s);
                            self.online.own = addresses();
                            // Lokale IPv6-Adressen helfen außerhalb des eigenen Netzes nicht
                            self.online.own[1] = self.online.own[1].filter(|ip| matches!(ip, IpAddr::V6(v) if v.segments()[0] & 0xe000 == 0x2000));
                        }
                        Err(e) => {
                            self.online.message = Some(if e.kind() == std::io::ErrorKind::AddrInUse {
                                format!("UDP-Port {PORT} ist belegt. Läuft schon eine Lobby auf diesem Rechner?")
                            } else {
                                format!("Die Lobby konnte nicht geöffnet werden: {e}")
                            })
                        }
                    }
                }
                self.sel = 0;
            }
            Craft => self.save.craft[0] = cycle(self.save.craft[0], CRAFTS.len()),
            Tune => self.save.tune[0] = ((self.save.tune[0] * 20.0).round() + step.signum() as f32).clamp(0.0, 20.0) / 20.0,
            Track | Level | Ai => {
                if let Some(o) = self.online.session.as_mut().and_then(|s| {
                    s.guest.touch();
                    s.guest.settings.as_mut()
                }) {
                    match row {
                        Track => {
                            let i = cycle(o.track.map_or(TRACKS.len(), |t| t), TRACKS.len() + 1);
                            o.track = (i < TRACKS.len()).then_some(i);
                        }
                        Level => o.level = cycle(o.level, 3),
                        _ => o.ai = !o.ai,
                    }
                }
            }
            Ready => {
                if let Some(s) = &mut self.online.session {
                    s.guest.me.ready = !s.guest.me.ready;
                    s.guest.touch();
                }
                self.keep();
            }
            Start => {
                if let Some(s) = &mut self.online.session {
                    s.guest.start = true;
                    s.guest.touch();
                }
                self.keep();
            }
            // Links und rechts wählen, Enter entfernt
            Kick if step.abs() == 1 => self.online.guest = cycle(self.online.guest, self.online.others().count().max(1)),
            Kick => {
                let no = self.online.chosen().map(|p| p.no);
                if let Some(s) = &mut self.online.session {
                    s.guest.kick = no;
                    s.guest.touch();
                }
            }
            Copy(i) => {
                if let Some(ip) = self.online.own[i] {
                    ctx.copy_text(ip.to_string());
                    self.online.copied = 2.5;
                }
            }
            Leave => {
                self.keep();
                if self.online.on() {
                    self.leave_online(None);
                } else {
                    self.go(Screen::Main);
                }
            }
        }
    }

    fn label(&self, row: Row) -> (String, String) {
        let v = self.online.session.as_ref().and_then(|s| s.guest.settings.clone()).unwrap_or_default();
        let (a, b) = match row {
            Name => ("Dein Name", self.save.pilot.clone()),
            Create => ("Lobby erstellen", String::new()),
            Address => ("Adresse", self.save.table.clone()),
            Join => ("Beitreten", String::new()),
            Craft => ("Gleiter", CRAFTS[self.save.craft[0]].name.into()),
            Tune => ("Tuning", format!("{:.0} % Tempo", self.save.tune[0] * 100.0)),
            Track => ("Strecke", v.track.map_or("Zufallsbahn".into(), |t| TRACKS[t].name.into())),
            Level => ("KI-Stufe", LEVELS[v.level].into()),
            Ai => ("KI-Gegner", if v.ai { "füllen das Feld auf" } else { "keine" }.into()),
            Ready => (if self.online.session.as_ref().is_some_and(|s| s.guest.me.ready) { "Doch nicht bereit" } else { "Bereit" }, String::new()),
            Start => ("Rennen starten", String::new()),
            Copy(0) => ("IPv4 kopieren", self.online.own[0].map_or(String::new(), |a| a.to_string())),
            Copy(_) => ("IPv6 kopieren", self.online.own[1].map_or(String::new(), |a| a.to_string())),
            Kick => ("Entfernen", self.online.chosen().map_or(String::new(), |p| p.me.name.clone())),
            Leave => (if !self.online.on() { "Zurück" } else if self.online.session.as_ref().unwrap().table.is_some() { "Lobby schließen" } else { "Verlassen" }, String::new()),
        };
        (a.into(), b)
    }

    pub(super) fn paint_online(&mut self, ctx: &egui::Context, k: &Ink, full: Rect, n: Nav, dt: f32) {
        self.hangar.background(k.p, full);
        self.online.copied = (self.online.copied - dt).max(0.0);
        let z = k.k;
        let rows = self.online.rows();
        self.sel = self.sel.min(rows.len() - 1);
        if n.dy != 0 {
            self.sel = (self.sel as i32 + n.dy.signum()).rem_euclid(rows.len() as i32) as usize;
            self.audio.play(Sfx::Click, 0.8, 0.0);
        }
        let x = full.left() + 56.0 * z;
        let y = full.top() + 24.0 * z;
        let title = if self.online.on() { "Lobby" } else { "Mehrspieler" };
        k.slant(pos2(x, y), Align2::LEFT_TOP, title, W::Black, 58.0, PAPER);
        let mut action = None;
        for (i, &row) in rows.iter().enumerate() {
            let r = Rect::from_min_size(pos2(x - 14.0 * z, y + (106.0 + i as f32 * 55.0) * z), vec2(560.0, 48.0) * z);
            let (over, click) = self.click(ctx, r);
            if over && self.sel != i {
                self.sel = i;
                self.audio.play(Sfx::Click, 0.5, 0.0);
            }
            if click {
                self.sel = i;
                // Links der Mitte zurück, rechts vor
                let right = ctx.input(|i| i.pointer.interact_pos()).is_none_or(|p| p.x > r.left() + r.width() * 0.62);
                // Beim Entfernen führt ein Klick auf die Beschriftung aus, die Pfeile wählen nur
                let on_name = ctx.input(|i| i.pointer.interact_pos()).is_some_and(|p| p.x < r.left() + r.width() * 0.3);
                action = Some((row, if row == Kick && on_name { 0 } else if right { 1 } else { -1 }));
            }
            let on = self.sel == i;
            k.skew(r, if on { RED } else { a(PANEL, 0.9) });
            let (name, value) = self.label(row);
            let col = if on { INK } else { PAPER };
            text(k, r.left_center() + vec2(24.0, 0.0) * z, LEFT, &name, 25.0, col);
            let at = r.right_center() - vec2(if row.cycles() { 50.0 } else { 24.0 }, 0.0) * z;
            if row.typing() {
                let caret = if on && (self.time * 2.0).fract() < 0.5 { "|" } else { " " };
                let shown = if value.is_empty() && !on { if row == Name { "Pilot" } else { "z. B. 192.168.1.20" }.to_string() } else { value.clone() + caret };
                text(k, at, RIGHT, &shown, 23.0, if value.is_empty() && !on { a(PAPER, 0.45) } else { col });
            } else if !value.is_empty() {
                let copied = matches!(row, Copy(_)) && on && self.online.copied > 0.0;
                let size = if value.len() > 24 { 15.0 } else { 23.0 };
                text(k, at, RIGHT, if copied { "Kopiert" } else { &value }, size, col);
            }
            if row.cycles() {
                text(k, r.right_center() - vec2(22.0, 0.0) * z, RIGHT, "›", 28.0, col);
                let w = k.width(&value, W::Bold, 23.0);
                text(k, at - vec2(w + 12.0 * z, 0.0), RIGHT, "‹", 28.0, col);
            }
        }
        if let Some(row) = rows.get(self.sel).copied() {
            if row.typing() {
                let changed = ctx.input(|i| match row {
                    Name => typed(&mut self.save.pilot, NAME, |_| true, i),
                    _ => typed(&mut self.save.table, 80, address_char, i),
                });
                if changed {
                    self.online.message = None;
                }
                // Enter im Feld führt gleich aus, wofür es gedacht ist
                if n.ok && row == Address {
                    action = Some((Join, 1));
                } else if n.ok {
                    self.sel += 1;
                }
            } else if n.dx != 0 && row.cycles() {
                action = Some((row, n.dx));
            } else if n.ok {
                action = Some((row, if row == Kick { 0 } else { 1 }));
            }
        }
        if n.back {
            action = Some((Leave, 1));
        }
        self.side(k, full);
        if let Some((row, step)) = action {
            self.act(ctx, row, step);
        }
        self.foot(k, full, "Pfeile wählen und ändern, Enter bestätigt, Esc geht zurück");
    }

    /// Rechte Hälfte: Anleitung vor dem Beitritt, danach die Spielerliste.
    fn side(&self, k: &Ink, full: Rect) {
        let z = k.k;
        let area = Rect::from_min_max(pos2(full.left() + 660.0 * z, full.top() + 130.0 * z), pos2(full.right() - 40.0 * z, full.bottom() - 96.0 * z));
        let lines = |y: f32, s: &[&str], c: Color32| {
            for (i, s) in s.iter().enumerate() {
                text(k, pos2(area.left(), area.top() + (y + i as f32 * 29.0) * z), LEFT, s, 19.0, c);
            }
        };
        let Some(s) = &self.online.session else {
            if let Some(m) = &self.online.message {
                let g = k.p.layout(m.clone(), font(W::Bold, 21.0 * z), GOLD, area.width());
                k.p.galley(pos2(area.left(), area.bottom() - g.size().y), g, GOLD);
            }
            lines(14.0, &["Im selben Netzwerk"], ICE);
            lines(44.0, &["Einer erstellt die Lobby und nennt seine IP-Adresse,", "die anderen tragen sie ein und treten bei."], PAPER);
            lines(124.0, &["Übers Internet"], ICE);
            lines(154.0, &["Der Host gibt im Router UDP-Port 47800 für seinen Rechner", "frei und nennt seine öffentliche IP-Adresse.", "Geht das nicht, hilft IPv6 oder ein gemeinsames VPN."], PAPER);
            lines(263.0, &["Alle brauchen dieselbe Spielversion:", crate::net::VERSION], a(PAPER, 0.7));
            return;
        };
        let Some(v) = &s.guest.view else {
            lines(14.0, &["Verbinde …"], ICE);
            if let Some(r) = &s.guest.refuse {
                let g = k.p.layout(r.clone(), font(W::Bold, 21.0 * z), GOLD, area.width());
                k.p.galley(area.left_top() + vec2(0.0, 44.0) * z, g, GOLD);
            }
            return;
        };
        text(k, area.left_top() - vec2(0.0, 14.0) * z, LEFT, &format!("Spieler   {} / {SEATS}", v.players.len()), 20.0, ICE);
        for (i, p) in v.players.iter().enumerate() {
            let r = Rect::from_min_size(area.min + vec2(0.0, 8.0 + i as f32 * 57.0) * z, vec2(area.width(), 51.0 * z));
            k.p.rect_filled(r, 0.0, PANEL);
            frame(k, r, 1.0, if i == v.seat { PLAYER[0] } else { a(LINE, 0.6) });
            self.hangar.portrait(k, p.me.craft, Rect::from_min_size(r.min + vec2(5.0, 5.0) * z, vec2(41.0, 41.0) * z));
            let host = if i == v.host { "   Host" } else { "" };
            text(k, r.left_center() + vec2(58.0, -10.0) * z, LEFT, &format!("{}{host}", p.me.name), 20.0, if i == v.seat { PLAYER[0] } else { PAPER });
            text(k, r.left_center() + vec2(58.0, 13.0) * z, LEFT, CRAFTS[p.me.craft].name, 16.0, a(PAPER, 0.7));
            let (state, c) = if !p.here { ("keine Antwort", GOLD) } else if p.me.ready { ("bereit", MINT) } else { ("wählt noch", a(PAPER, 0.7)) };
            text(k, r.right_center() - vec2(14.0, 10.0) * z, RIGHT, state, 18.0, c);
            if i != v.host {
                text(k, r.right_center() - vec2(14.0, -13.0) * z, RIGHT, &format!("{} ms", p.ping), 15.0, a(PAPER, 0.6));
            }
        }
        let status = if v.phase != Phase::Lobby {
            "Das Rennen läuft noch. Gleich geht es hier weiter.".to_string()
        } else if s.table.is_some() {
            match v.players.iter().filter(|p| !p.me.ready).count() {
                _ if v.players.len() == 1 => "Warte auf Mitspieler. Du kannst auch allein starten.".into(),
                0 => "Alle bereit.".into(),
                n => format!("Noch {n} nicht bereit. Du kannst trotzdem starten."),
            }
        } else {
            let t = v.settings.track.map_or("Zufallsbahn", |t| TRACKS[t].name);
            format!("{t}   ·   KI {}   ·   Der Host startet.", if v.settings.ai { LEVELS[v.settings.level.min(2)] } else { "aus" })
        };
        text(k, pos2(area.left(), area.bottom() + 14.0 * z), LEFT, &status, 20.0, GOLD);
    }

    /// Namen über den Gleitern der Mitspieler, dazu wer noch unterwegs ist.
    pub(super) fn paint_tags(&self, k: &Ink, full: Rect) {
        let (Some(r), Some(c)) = (&self.race, self.cams.first()) else { return };
        if !self.online.on() {
            return;
        }
        let right = c.fwd.cross(c.up).normalize_or_zero();
        let up = right.cross(c.fwd);
        let scale = full.height() * 0.5 / (c.fov.to_radians() * 0.5).tan();
        for (s, p) in r.ships.iter().zip(&self.frame_poses) {
            let Some(name) = self.online.name(s.seat).filter(|_| s.human.is_none() && s.active()) else { continue };
            let d = p.pos + p.up * 2.6 - c.pos;
            let depth = d.dot(c.fwd);
            if !(4.0..450.0).contains(&depth) {
                continue;
            }
            let at = full.center() + vec2(d.dot(right), -d.dot(up)) * (scale / depth);
            if full.shrink(30.0 * k.k).contains(at) {
                let size = (900.0 / depth).clamp(15.0, 25.0);
                let r = k.text(at - vec2(0.0, 8.0) * k.k, Align2::CENTER_BOTTOM, name, W::Bold, size, PLAYER[1]);
                let tip = r.center_bottom() + vec2(0.0, 7.0) * k.k;
                k.p.add(egui::Shape::convex_polygon(vec![tip, tip + vec2(-5.0, -6.0) * k.k, tip + vec2(5.0, -6.0) * k.k], PLAYER[1], Stroke::NONE));
            }
        }
        let own = r.ships.iter().find(|s| s.human == Some(0));
        let left = r.ships.iter().filter(|s| s.seat.is_some() && s.active() && s.finish.is_none()).count();
        if r.time < -3.99 {
            k.text(full.center(), Align2::CENTER_CENTER, "Warte auf Mitspieler", W::Bold, 30.0, PAPER);
        } else if left > 0 && own.is_some_and(|s| s.finish.is_some() || !s.active()) {
            let s = if left == 1 { "Noch 1 Spieler unterwegs".into() } else { format!("Noch {left} Spieler unterwegs") };
            let at = pos2(full.center().x, full.bottom() - 60.0 * k.k);
            let w = k.width(&s, W::Bold, 24.0) + 50.0 * k.k;
            button(k, Rect::from_center_size(at, vec2(w, 42.0 * k.k)), "", ICE, false, false);
            k.text(at, Align2::CENTER_CENTER, &s, W::Bold, 24.0, PAPER);
        }
    }

    /// Prüfansichten mit zwei Bots, die über echtes UDP auf diesem Rechner mitspielen.
    pub(super) fn online_preview(&mut self, view: &str) {
        self.save.pilot = "Fl0wb0b".into();
        self.go(Screen::Online);
        let race = view == "netzrennen";
        if view == "mehrspieler" {
            return;
        }
        match Session::host(1, self.profile(true), Settings { track: Some(3), level: 1, ai: true }) {
            Ok(s) => self.online.session = Some(s),
            Err(e) => {
                self.online.message = Some(e.to_string());
                return;
            }
        }
        self.online.demo = race;
        self.online.own = [literal("192.168.1.20").map(|a| a.ip()), literal("2001:db8::7a1").map(|a| a.ip())];
        for (id, name, craft) in [(2, "HawkTG", 7), (3, "Gast", 18)] {
            std::thread::spawn(move || bot(id, Profile { name: name.into(), craft, tune: 0.5, ready: race || id == 2 }));
        }
    }
}

fn bot(id: u64, me: Profile) {
    let mut s = Session::join(id, me, "127.0.0.1");
    let mut race: Option<Race> = None;
    while !s.guest.closed {
        s.poll();
        if race.is_none() && let Some(v) = s.guest.view.clone() && let Some(setup) = &v.setup {
            let mut r = setup.race(Arc::new(setup.track()), &v.players);
            s.guest.begin(setup, v.seat, &mut r);
            race = Some(r);
        }
        if let Some(r) = &mut race {
            let input = r.think(r.ships.iter().position(|s| s.human.is_some()).unwrap_or(0));
            let now = s.now();
            s.guest.advance(r, now, 0.015, input);
            s.flush();
        }
        std::thread::sleep(std::time::Duration::from_millis(15));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn typing_accepts_names_and_addresses_only_within_limits() {
        let ctx = egui::Context::default();
        let feed = |field: &mut String, max, ok: fn(char) -> bool, events: Vec<egui::Event>| {
            let mut out = ctx.run_ui(egui::RawInput { events, ..Default::default() }, |ui| {
                ui.input(|i| typed(field, max, ok, i));
            });
            out.textures_delta.clear();
        };
        let mut f = String::new();
        feed(&mut f, 80, address_char, vec![egui::Event::Paste(" 192.168.1.5:47800\n".into())]);
        assert_eq!(f, "192.168.1.5:47800");
        feed(&mut f, 80, address_char, vec![egui::Event::Key { key: Key::Backspace, physical_key: None, pressed: true, repeat: true, modifiers: Default::default() }]);
        assert_eq!(f, "192.168.1.5:4780");
        let mut n = String::new();
        feed(&mut n, NAME, |_| true, vec![egui::Event::Text("Jörg der Schnelle Pilot".into())]);
        assert_eq!(n.chars().count(), NAME);
        assert_eq!(clean_name("  \u{7}  "), "Pilot");
    }

    #[test]
    fn host_and_guest_see_only_their_own_controls() {
        let mut o = Online::default();
        assert!(o.rows().contains(&Join) && o.name(Some(0)).is_none());
        o.session = Some(Session::join(1, Profile::default(), "127.0.0.1"));
        // Vor der Antwort des Hosts geht nur Abbrechen
        assert_eq!(o.rows(), vec![Leave]);
    }
}
