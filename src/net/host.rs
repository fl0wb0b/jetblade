//! Lobby und gültiges Rennen. Reine Zustandsmaschine ohne Sockets und Uhr, damit sie prüfbar bleibt.
use super::*;
use crate::sim::DT;
use crate::sim::state::WORDS;
use std::hash::{BuildHasher, RandomState};
use std::net::SocketAddr;

/// So lange ohne Eingaben, bis die KI übernimmt.
const AWAY: f64 = 1.0;
/// So lange ohne Lebenszeichen, bis der Platz in der Lobby frei wird und niemand mehr im Rennen wartet.
const GONE: f64 = 10.0;
/// Mehr Spieler hinter derselben Adresse wären kein Haushalt mehr, sondern jemand, der Plätze blockiert.
const SAME: usize = 4;
/// Rechenschritte zwischen zwei Zuständen, also 30 pro Sekunde
const EVERY: u32 = 4;

struct Peer {
    id: u64,
    no: u32,
    addr: SocketAddr,
    me: Profile,
    ping: u32,
    need: f64,
    stamp: f64,
    /// Empfang der letzten Lobby-Nachricht, Bezug für `stamp`
    heard: f64,
    seen: f64,
    /// letzte Eingabe, für die Übernahme durch die KI
    alive: f64,
    loaded: u32,
    back: u32,
    left: bool,
    lane: Lane,
    newest: u32,
    late: u8,
    ack: u32,
    turn: [usize; 2],
}

struct Run {
    race: Race,
    tick: u32,
    start: f64,
    events: Vec<(u32, Major)>,
    count: u32,
    first: Option<f64>,
    done: Option<f64>,
}

pub struct Host {
    owner: u64,
    secret: RandomState,
    peers: Vec<Peer>,
    joined: u32,
    banned: Vec<u64>,
    settings: Settings,
    phase: Phase,
    since: f64,
    setup: Option<Setup>,
    run: Option<Run>,
    races: u32,
    next: f64,
    pub out: Vec<(SocketAddr, Vec<u8>)>,
    #[cfg(test)]
    pub late: u32,
}

impl Host {
    pub fn new(owner: u64) -> Self {
        Self {
            owner,
            secret: RandomState::new(),
            peers: vec![],
            joined: 0,
            banned: vec![],
            settings: Settings::default(),
            phase: Phase::Lobby,
            since: 0.0,
            setup: None,
            run: None,
            races: 0,
            next: 0.0,
            out: vec![],
            #[cfg(test)]
            late: 0,
        }
    }

    #[cfg(test)]
    pub fn race(&self) -> Option<(&Race, u32)> {
        self.run.as_ref().map(|r| (&r.race, r.tick))
    }
    #[cfg(test)]
    pub fn phase(&self) -> Phase {
        self.phase
    }
    #[cfg(test)]
    pub fn players_len(&self) -> usize {
        self.peers.len()
    }

    fn enter(&mut self, phase: Phase, now: f64) {
        (self.phase, self.since, self.next) = (phase, now, now);
    }

    pub fn receive(&mut self, from: SocketAddr, b: &[u8], now: f64) {
        match open(b) {
            Some((TALK, json)) => {
                if let Ok(up) = serde_json::from_slice::<Up>(json) {
                    self.talk(from, up, b.len(), now);
                }
            }
            Some((STICK, b)) => {
                self.stick(from, b, now);
            }
            _ => {}
        }
    }

    fn talk(&mut self, from: SocketAddr, up: Up, size: usize, now: f64) {
        // Erst wer unter seiner Adresse antwortet, belegt einen Platz oder bekommt größere Pakete.
        let token = self.secret.hash_one(from);
        if up.token != token {
            // Nie größer als die Anfrage, sonst taugt der Host als Verstärker gegen Dritte
            let b = talk(&serde_json::json!({ "token": token, "id": up.id }));
            if b.len() <= size {
                self.out.push((from, b));
            }
            return;
        }
        let refuse = |s: String| talk(&Down { token, id: up.id, refuse: Some(s), ..Default::default() });
        if up.version != VERSION {
            self.out.push((from, refuse(format!("Andere Version. Der Host hat {VERSION}, du hast {}.", clean_name(&up.version)))));
            return;
        }
        let i = match self.peers.iter().position(|p| p.id == up.id) {
            Some(i) => i,
            None if up.bye => return,
            None if self.banned.contains(&up.id) => {
                self.out.push((from, refuse("Der Host hat dich aus der Lobby entfernt.".into())));
                return;
            }
            None if self.phase != Phase::Lobby => {
                self.out.push((from, refuse("Das Rennen läuft gerade. Du kommst danach automatisch in die Lobby.".into())));
                return;
            }
            None if self.peers.len() >= SEATS => {
                self.out.push((from, refuse(format!("Die Lobby ist voll. Es passen {SEATS} Spieler hinein."))));
                return;
            }
            None if !from.ip().to_canonical().is_loopback() && self.peers.iter().filter(|p| p.addr.ip() == from.ip()).count() >= SAME => {
                self.out.push((from, refuse(format!("Von dieser Adresse sind schon {SAME} Spieler dabei."))));
                return;
            }
            None => {
                self.joined += 1;
                self.peers.push(Peer {
                    id: up.id, no: self.joined, heard: now, addr: from, me: Profile::default(), ping: 0, need: 0.0, stamp: 0.0, seen: now, alive: now, loaded: 0, back: 0,
                    left: false, lane: Lane::default(), newest: 0, late: 0, ack: 0, turn: [0; 2],
                });
                self.next = now;
                self.peers.len() - 1
            }
        };
        let lobby = self.phase == Phase::Lobby;
        let p = &mut self.peers[i];
        (p.addr, p.seen, p.heard, p.stamp, p.ping, p.loaded, p.back) = (from, now, now, up.stamp, up.ping.min(9999), up.loaded, up.back);
        p.need = if up.need.is_finite() { up.need } else { 0.0 };
        p.left = up.bye;
        let me = up.me.clean();
        if lobby && p.me != me {
            p.me = me;
            self.next = now;
        }
        if lobby && up.id == self.owner {
            if let Some(s) = up.settings {
                let s = Settings { track: s.track.map(|t| t.min(TRACKS.len() - 1)), level: s.level.min(2), ai: s.ai };
                if s != self.settings {
                    self.settings = s;
                    self.next = now;
                }
            }
            if let Some(p) = up.kick.and_then(|no| self.peers.iter().position(|p| p.no == no && p.id != self.owner)) {
                let p = self.peers.remove(p);
                self.banned.push(p.id);
                self.next = now;
            }
            // Wer nicht bereit ist, soll die anderen nicht aufhalten können. Das entscheidet der Host.
            if up.start {
                self.prepare(now);
            }
        }
    }

    fn prepare(&mut self, now: f64) {
        self.races += 1;
        let need = self.peers.iter().map(|p| p.need).fold(0.0, f64::max);
        self.setup = Some(Setup {
            id: self.races,
            seed: self.secret.hash_one(self.races) as u32,
            delay: ((need / DT as f64).ceil() as u32).clamp(*DELAY.start(), *DELAY.end()),
            settings: self.settings.clone(),
        });
        self.enter(Phase::Loading, now);
    }

    fn stick(&mut self, from: SocketAddr, b: &[u8], now: f64) -> Option<()> {
        let mut b = Read(b);
        let (token, race, ack, first, n) = (b.u64()?, b.u32()?, b.u32()?, b.u32()?, b.u8()?);
        if token != self.secret.hash_one(from) || self.setup.as_ref()?.id != race {
            return None;
        }
        let run = self.run.as_ref()?;
        let p = self.peers.iter_mut().find(|p| p.addr == from)?;
        if first > run.tick + 240 {
            return None;
        }
        (p.seen, p.alive) = (now, now);
        p.ack = p.ack.max(ack).min(run.count);
        for n in first..first + n as u32 {
            let q: Pack = b.bytes()?;
            if n <= p.newest {
                continue;
            }
            p.newest = n;
            if n > run.tick {
                p.lane.0.insert(n, q);
            } else {
                // Zu spät für diesen Schritt. Ein Tastendruck gilt dann beim nächsten.
                p.late |= q[4] & !BRAKE;
                #[cfg(test)]
                {
                    self.late += 1;
                }
            }
        }
        Some(())
    }

    pub fn tick(&mut self, now: f64) {
        match self.phase {
            Phase::Lobby => {
                let n = self.peers.len();
                // Der Host selbst sitzt im selben Programm und fliegt nie aus der eigenen Lobby
                self.peers.retain(|p| !p.left && (p.id == self.owner || now - p.seen < GONE));
                if n != self.peers.len() {
                    self.next = now;
                }
            }
            Phase::Loading => {
                let setup = self.setup.as_ref().unwrap();
                let waiting = self.peers.iter().any(|p| !p.left && now - p.seen < GONE && p.loaded != setup.id);
                if !waiting || now - self.since > 30.0 {
                    let race = setup.race(Arc::new(setup.track()), &self.players(now));
                    for p in &mut self.peers {
                        // Bis zum Startsignal hat jeder Zeit für die erste Eingabe
                        p.alive = now + 4.0;
                        (p.lane, p.newest, p.late, p.ack, p.turn) = (Lane::default(), 0, 0, 0, [0; 2]);
                    }
                    self.run = Some(Run { race, tick: 0, start: now, events: vec![], count: 0, first: None, done: None });
                    self.enter(Phase::Racing, now);
                }
            }
            Phase::Racing => {
                let start = self.run.as_ref().unwrap().start;
                // Nach einem Aussetzer aufholen, aber nicht endlos am Stück
                for _ in 0..240 {
                    if self.phase != Phase::Racing || (self.run.as_ref().unwrap().tick + 1) as f64 * DT as f64 > now - start {
                        break;
                    }
                    self.step(now);
                }
            }
            Phase::Over => {
                let id = self.setup.as_ref().unwrap().id;
                let waiting = self.peers.iter().any(|p| !p.left && now - p.seen < GONE && p.back != id);
                if now >= self.next {
                    self.snapshots();
                }
                if !waiting || now - self.since > 60.0 {
                    self.run = None;
                    self.setup = None;
                    for p in &mut self.peers {
                        p.me.ready = false;
                    }
                    self.enter(Phase::Lobby, now);
                }
            }
        }
        if now >= self.next {
            self.next = now + 0.2;
            let players = self.players(now);
            let host = self.peers.iter().position(|p| p.id == self.owner).unwrap_or(0);
            for (seat, p) in self.peers.iter().enumerate() {
                let d = Down {
                    token: self.secret.hash_one(p.addr), id: p.id, stamp: p.stamp, held: now - p.heard, refuse: None, closed: false, seat, host,
                    phase: self.phase, players: players.clone(), settings: self.settings.clone(), setup: self.setup.clone(),
                };
                self.out.push((p.addr, talk(&d)));
            }
        }
    }

    fn players(&self, now: f64) -> Vec<Player> {
        self.peers.iter().map(|p| Player { no: p.no, me: p.me.clone(), ping: p.ping, here: !p.left && now - p.seen < 3.0 }).collect()
    }

    fn step(&mut self, now: f64) {
        let run = self.run.as_mut().unwrap();
        let n = run.tick + 1;
        let mut inputs = [Input::default(); SEATS];
        run.race.away = 0;
        let mut gone = 0u8;
        for (seat, p) in self.peers.iter_mut().enumerate() {
            let mut q = p.lane.get(n);
            q[4] |= std::mem::take(&mut p.late);
            p.lane.0.insert(n, q);
            p.lane.forget(n);
            inputs[seat] = unpack(q);
            if p.left || now - p.alive > AWAY {
                run.race.away |= 1 << seat;
            }
            if p.left || now - p.alive > GONE {
                gone |= 1 << seat;
            }
        }
        run.race.step(&inputs, false);
        run.tick = n;
        for e in run.race.events.drain(..) {
            if let Some(m) = Major::of(&e) {
                run.count += 1;
                run.events.push((run.count, m));
            }
        }
        let seats = || run.race.ships.iter().filter(|s| s.seat.is_some());
        if run.first.is_none() && seats().any(|s| s.finish.is_some()) {
            run.first = Some(now);
        }
        let all = seats().all(|s| s.finish.is_some() || !s.active() || gone >> s.seat.unwrap() & 1 == 1);
        if all || run.first.is_some_and(|t| now - t > 60.0) || run.race.time > 900.0 {
            run.done.get_or_insert(now);
        } else {
            // Jemand ist nach einer Störung zurück und fährt noch
            run.done = None;
        }
        // Kurzer Auslauf, damit niemand mitten im Zieleinlauf herausgerissen wird
        if run.done.is_some_and(|t| now - t > 3.6) {
            self.enter(Phase::Over, now);
        }
        if n % EVERY == 0 {
            self.snapshots();
        }
    }

    fn snapshots(&mut self) {
        let Some(run) = &self.run else { return };
        let id = self.setup.as_ref().unwrap().id;
        let words: Vec<_> = run.race.ships.iter().map(|s| s.words()).collect();
        let [people, ai] = [true, false].map(|h| (0..words.len()).filter(|&i| run.race.ships[i].seat.is_some() == h).collect::<Vec<_>>());
        let mut lanes = vec![self.peers.len() as u8];
        for p in &self.peers {
            let known: Vec<_> = p.lane.0.iter().zip(run.tick..).take_while(|((k, _), n)| *k == n).map(|((_, q), _)| *q).take(10).collect();
            lanes.push(known.len() as u8);
            known.iter().for_each(|q| lanes.extend_from_slice(q));
        }
        for p in self.peers.iter_mut().filter(|p| !p.left) {
            let mut b = vec![HEAD[0], HEAD[1], STATE];
            b.extend_from_slice(&p.id.to_le_bytes());
            b.extend_from_slice(&id.to_le_bytes());
            b.extend_from_slice(&run.tick.to_le_bytes());
            b.push((p.newest as i64 - run.tick as i64).clamp(-127, 127) as i8 as u8);
            b.push(run.race.away);
            b.extend_from_slice(&lanes);
            let news = &run.events[p.ack as usize..];
            let news = &news[..news.len().min(8)];
            b.push(news.len() as u8);
            for (id, m) in news {
                b.extend_from_slice(&id.to_le_bytes());
                b.extend_from_slice(&[m.kind, m.a, m.b]);
                b.extend_from_slice(&m.v.to_bits().to_le_bytes());
            }
            // Spieler zuerst, die KI reihum im restlichen Platz
            for (group, turn, room) in [(&people, 0, MTU - 280), (&ai, 1, MTU)] {
                for _ in 0..group.len() {
                    let i = group[p.turn[turn] % group.len()];
                    let at = b.len();
                    put_ship(&mut b, i, &words[i]);
                    if b.len() > room {
                        b.truncate(at);
                        break;
                    }
                    p.turn[turn] += 1;
                }
            }
            self.out.push((p.addr, b));
        }
    }

    /// Abschied an alle, wenn der Host die Lobby schließt.
    pub fn close(&mut self) {
        for p in &self.peers {
            self.out.push((p.addr, talk(&Down { token: self.secret.hash_one(p.addr), id: p.id, closed: true, ..Default::default() })));
        }
    }
}

/// Nummer, Maske der belegten Felder, dann nur diese Felder.
fn put_ship(b: &mut Vec<u8>, i: usize, w: &[u32; WORDS]) {
    let mask = w.iter().enumerate().fold(0u64, |m, (k, v)| m | ((*v != 0) as u64) << k);
    b.push(i as u8);
    b.extend_from_slice(&mask.to_le_bytes()[..6]);
    w.iter().filter(|v| **v != 0).for_each(|v| b.extend_from_slice(&v.to_le_bytes()));
}

pub(super) fn get_ship(b: &mut Read) -> Option<(usize, [u32; WORDS])> {
    let i = b.u8()? as usize;
    let m: [u8; 6] = b.bytes()?;
    let mask = m.iter().rev().fold(0u64, |a, v| a << 8 | *v as u64);
    let mut w = [0; WORDS];
    for (k, w) in w.iter_mut().enumerate() {
        if mask >> k & 1 == 1 {
            *w = b.u32()?;
        }
    }
    Some((i, w))
}
