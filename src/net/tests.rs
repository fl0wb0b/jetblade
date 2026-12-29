//! Mehrspieler über eine nachgebildete Leitung mit Laufzeit, Schwankung und Verlust, ohne echte Uhr.
use super::guest::Guest;
use super::host::Host;
use super::*;
use crate::sim::{DT, State};
use std::net::SocketAddr;

const FRAME: f64 = 1.0 / 60.0;

#[derive(Clone, Copy)]
struct Line {
    way: f64,
    jitter: f64,
    loss: f32,
}
const LOCAL: Line = Line { way: 0.0002, jitter: 0.0002, loss: 0.0 };

struct Pc {
    guest: Guest,
    race: Option<Race>,
    line: Line,
    addr: SocketAddr,
    on: bool,
    /// Bildversatz, damit nicht alle Spiele gleichzeitig zeichnen
    phase: f64,
    events: Vec<Event>,
    /// absichtliche Tastendrücke: Zeitpunkt des Drucks
    boosts: Vec<f64>,
}

struct World {
    host: Host,
    pcs: Vec<Pc>,
    now: f64,
    /// Ankunft, Ziel (kein Gast heißt Host), Absender, Inhalt
    wire: Vec<(f64, Option<usize>, usize, Vec<u8>)>,
    rng: Rng,
    bytes: [usize; 2],
}

fn profile(craft: usize) -> Profile {
    Profile { name: format!("Pilot {craft}"), craft, tune: 0.5, ready: true }
}

impl World {
    fn new(lines: &[Line], settings: Settings) -> Self {
        let pcs = lines.iter().enumerate().map(|(i, l)| {
            let mut guest = Guest::new(100 + i as u64, profile(i * 3), 0.0);
            if i == 0 {
                guest.settings = Some(settings.clone());
            }
            Pc { guest, race: None, line: *l, addr: SocketAddr::from(([10, 0, 0, i as u8 + 1], 5000)), on: true, phase: i as f64 * 0.0037, events: vec![], boosts: vec![] }
        }).collect();
        World { host: Host::new(100), pcs, now: 0.0, wire: vec![], rng: Rng(77), bytes: [0; 2] }
    }

    fn send(&mut self, i: usize, to: Option<usize>, b: Vec<u8>) {
        let l = self.pcs[i].line;
        assert!(b.len() <= MTU + 60, "Paket mit {} Byte", b.len());
        self.bytes[to.is_some() as usize] += b.len() + 28;
        if self.pcs[i].on && self.rng.next() >= l.loss {
            let at = self.now + l.way + l.jitter * self.rng.next() as f64;
            self.wire.push((at, to, i, b));
        }
    }

    fn deliver(&mut self) {
        let now = self.now;
        let (mut due, rest): (Vec<_>, Vec<_>) = std::mem::take(&mut self.wire).into_iter().partition(|w| w.0 <= now);
        self.wire = rest;
        due.sort_by(|a, b| a.0.total_cmp(&b.0));
        for (_, to, i, b) in due {
            match to {
                None => self.host.receive(self.pcs[i].addr, &b, now),
                Some(i) if self.pcs[i].on => self.pcs[i].guest.receive(&b, now),
                _ => {}
            }
        }
    }

    /// Eine Millisekunde Welt. `drive` lenkt den Gast, der gerade ein Bild zeichnet.
    fn tick(&mut self, drive: &mut dyn FnMut(usize, &mut Race, f64) -> Input) {
        let before = self.now;
        self.now += 0.001;
        self.deliver();
        self.host.tick(self.now);
        for (addr, b) in std::mem::take(&mut self.host.out) {
            if let Some(i) = self.pcs.iter().position(|p| p.addr == addr) {
                self.send(i, Some(i), b);
            }
        }
        for i in 0..self.pcs.len() {
            let p = &mut self.pcs[i];
            let frame = |t: f64| ((t + p.phase) / FRAME) as i64;
            if !p.on || frame(before) == frame(self.now) {
                continue;
            }
            p.guest.tick(self.now);
            if let Some(v) = p.guest.view.clone() {
                match (&v.setup, v.phase) {
                    (Some(s), Phase::Loading | Phase::Racing) if !p.guest.racing() => {
                        let mut r = s.race(Arc::new(s.track()), &v.players);
                        p.guest.begin(s, v.seat, &mut r);
                        p.race = Some(r);
                    }
                    (_, Phase::Lobby) => p.guest.end(),
                    _ => {}
                }
            }
            if let Some(r) = p.race.as_mut().filter(|_| p.guest.racing()) {
                let input = drive(i, r, self.now);
                if input.boost {
                    p.boosts.push(self.now);
                }
                let a = p.guest.advance(r, self.now, FRAME, input);
                p.events.extend(a.events);
            }
            for b in std::mem::take(&mut p.guest.out) {
                self.send(i, None, b);
            }
        }
    }

    fn until(&mut self, seconds: f64, drive: &mut dyn FnMut(usize, &mut Race, f64) -> Input, done: impl Fn(&World) -> bool) -> bool {
        let end = self.now + seconds;
        while self.now < end {
            self.tick(drive);
            if done(self) {
                return true;
            }
        }
        false
    }

    fn start(&mut self) {
        let n = self.pcs.len();
        assert!(self.until(5.0, &mut idle, |w| w.pcs.iter().all(|p| p.guest.view.as_ref().is_some_and(|v| v.players.len() == n && v.players.iter().all(|p| p.me.ready)))), "Lobby unvollständig");
        // Erst messen lassen, wie lang die Wege sind
        self.until(2.0, &mut idle, |_| false);
        self.pcs[0].guest.start = true;
        assert!(self.until(5.0, &mut idle, |w| w.host.phase() == Phase::Racing), "kein Start");
    }
}

fn idle(_: usize, _: &mut Race, _: f64) -> Input {
    Input::default()
}

/// Lenkt wie die KI, über denselben Weg wie ein Mensch.
fn pilot(_: usize, r: &mut Race, _: f64) -> Input {
    let i = r.ships.iter().position(|s| s.human == Some(0)).unwrap();
    if r.time < 0.0 || !r.ships[i].active() { Input::default() } else { r.think(i) }
}

/// Gast 1 rechnet absichtlich minimal anders, wie ein anderes Betriebssystem.
fn rounding(i: usize, r: &mut Race, t: f64) -> Input {
    if i == 1 {
        for s in r.ships.iter_mut().filter(|s| s.active()) {
            s.vs *= 1.0 + 2e-5;
            s.yaw += 1e-5;
        }
    }
    pilot(i, r, t)
}

fn gap(a: &Race, b: &Race) -> f32 {
    a.ships.iter().zip(&b.ships).map(|(x, y)| a.track.delta(x.s, y.s).abs().max((x.x - y.x).abs())).fold(0.0, f32::max)
}

const WIFI: Line = Line { way: 0.030, jitter: 0.008, loss: 0.02 };

/// Ein ganzes Rennen mit 60 ms Ping, Schwankung und Verlust endet bei allen gleich.
#[test]
fn full_race_stays_in_sync_and_ends_identically() {
    let mut w = World::new(&[LOCAL, WIFI, Line { way: 0.022, jitter: 0.012, loss: 0.01 }], Settings { track: Some(1), level: 1, ai: true });
    w.start();
    let t0 = w.now;
    assert!(w.until(400.0, &mut rounding, |w| w.host.phase() == Phase::Over), "Rennen endet nicht");
    let secs = w.now - t0;
    let jolts: Vec<_> = w.pcs.iter().map(|p| p.guest.jolt).collect();
    println!("Rennen {secs:.0} s, größte Korrektur eigener/fremde Gleiter {jolts:.2?}, spät {}, je Gast hoch {:.0} und runter {:.0} KB/s",
        w.host.late, w.bytes[0] as f64 / secs / 3000.0, w.bytes[1] as f64 / secs / 3000.0);
    w.until(3.0, &mut pilot, |_| false);
    let (h, _) = w.host.race().unwrap();
    for (i, p) in w.pcs.iter().enumerate() {
        let r = p.race.as_ref().unwrap();
        assert_eq!(h.order, r.order, "Reihenfolge bei Gast {i}");
        for (k, (a, b)) in h.ships.iter().zip(&r.ships).enumerate() {
            assert_eq!((a.finish, a.state, &a.laps, a.place), (b.finish, b.state, &b.laps, b.place), "Gleiter {k} bei Gast {i}");
        }
        // Jedes entscheidende Ereignis kommt genau einmal an
        let mine = |f: fn(&Event) -> bool| p.events.iter().filter(|e| f(e)).count();
        assert_eq!(mine(|e| matches!(e, Event::Finish(_))), h.ships.iter().filter(|s| s.finish.is_some()).count());
        assert_eq!(mine(|e| matches!(e, Event::Countdown(_))), 4);
    }
    assert!(jolts.iter().all(|j| j[0] < 3.0), "eigener Gleiter springt: {jolts:?}");
}

/// Abweichungen dürfen sich auch bei sehr schlechter Leitung nie aufschaukeln.
#[test]
fn bad_lines_recover_instead_of_drifting() {
    let mut w = World::new(&[LOCAL, Line { way: 0.110, jitter: 0.060, loss: 0.12 }], Settings { track: Some(4), level: 2, ai: true });
    w.start();
    w.until(8.0, &mut pilot, |_| false);
    // Alle zwei Sekunden den gleichen Rechenschritt vergleichen: Host-Stand gegen das, was der Gast dafür hielt
    let mut worst = 0.0f32;
    for _ in 0..15 {
        w.until(2.0, &mut pilot, |_| false);
        let (h, tick) = w.host.race().unwrap();
        let r = w.pcs[1].race.as_ref().unwrap();
        assert!(((h.time - r.time) / DT).abs() < 60.0, "Uhren laufen auseinander, Schritt {tick}");
        let ahead = r.time - h.time;
        // Beide auf denselben Zeitpunkt bringen
        let g = h.ships.iter().zip(&r.ships).filter(|(a, b)| a.state == State::Racing && b.state == State::Racing)
            .map(|(a, b)| (r.track.delta(a.s, b.s) - ahead * a.vs).abs()).fold(0.0, f32::max);
        worst = worst.max(g);
    }
    println!("größter Abstand über 30 s bei 220 ms Ping und 12 % Verlust: {worst:.1} m");
    assert!(worst < 25.0);
}

/// Vom Tastendruck bis zur Wirkung vergeht beim Host genauso viel Zeit wie beim Gast.
#[test]
fn host_has_no_input_advantage() {
    let mut w = World::new(&[LOCAL, Line { way: 0.030, jitter: 0.003, loss: 0.0 }], Settings { track: Some(0), level: 0, ai: false });
    w.start();
    let delay = w.host_delay();
    let mut pressed = [vec![], vec![]];
    let mut seen = [vec![], vec![]];
    let mut last = [0.0f32; 2];
    let mut cam = [0.0f64; 2];
    let end = w.now + 60.0;
    while w.now < end {
        let presses = std::cell::RefCell::new([None, None]);
        w.tick(&mut |i, r, now| {
            let mut q = pilot(i, r, now);
            let me = r.ships.iter().find(|s| s.human == Some(0)).unwrap();
            // Rammstoß als messbarer Tastendruck alle drei Sekunden
            q.boost = false;
            q.ram = 0.0;
            q.spin = false;
            if r.time > 5.0 && now - cam[i] > 3.0 && me.cool <= 0.0 && me.h < 0.1 {
                cam[i] = now;
                q.spin = true;
                presses.borrow_mut()[i] = Some(now);
            }
            q
        });
        for (i, p) in presses.into_inner().into_iter().enumerate() {
            pressed[i].extend(p);
        }
        for i in 0..2 {
            if let Some(r) = &w.pcs[i].race {
                let me = r.ships.iter().find(|s| s.human == Some(0)).unwrap();
                if me.spin_t > last[i] {
                    seen[i].push(w.now);
                }
                last[i] = me.spin_t;
            }
        }
    }
    let mean = |i: usize| pressed[i].iter().zip(&seen[i]).map(|(a, b)| b - a).sum::<f64>() / seen[i].len() as f64 * 1000.0;
    println!("Vorlauf {delay} Schritte, Host {:.1} ms, Gast {:.1} ms, {} / {} Drücke, zu spät {}", mean(0), mean(1), seen[0].len(), seen[1].len(), w.host.late);
    assert_eq!((pressed[0].len(), pressed[1].len()), (seen[0].len(), seen[1].len()), "Tastendruck verloren");
    assert!(seen[0].len() > 8 && (mean(0) - mean(1)).abs() < 9.0);
    assert!(mean(0) > delay as f64 * DT as f64 * 1000.0 - 9.0);
}

impl World {
    fn host_delay(&self) -> u32 {
        self.pcs[0].guest.view.as_ref().unwrap().setup.as_ref().unwrap().delay
    }
}

/// Fällt jemand aus, fährt die KI weiter. Kommt die Verbindung zurück, lenkt wieder der Mensch.
#[test]
fn dropout_is_taken_over_and_can_return() {
    let mut w = World::new(&[LOCAL, WIFI], Settings { track: Some(0), level: 0, ai: false });
    w.start();
    w.until(15.0, &mut pilot, |_| false);
    let seat = w.pcs[1].guest.view.as_ref().unwrap().seat;
    let ship = |w: &World| w.host.race().unwrap().0.ships.iter().find(|s| s.seat == Some(seat)).unwrap().clone();
    w.pcs[1].on = false;
    w.until(4.0, &mut pilot, |_| false);
    assert_eq!(w.host.race().unwrap().0.away, 1 << seat);
    let a = ship(&w);
    w.until(3.0, &mut pilot, |_| false);
    assert!(ship(&w).progress(9000.0) > a.progress(9000.0) + 300.0, "ohne KI stehen geblieben");
    w.pcs[1].on = true;
    w.until(4.0, &mut pilot, |_| false);
    assert_eq!(w.host.race().unwrap().0.away, 0);
    let (h, _) = w.host.race().unwrap();
    let r = w.pcs[1].race.as_ref().unwrap();
    assert!((r.time - h.time).abs() < 0.3 && gap(h, r) < 60.0, "nicht wieder eingeholt: {} s, {} m", r.time - h.time, gap(h, r));
}

/// Nach dem Rennen kommen alle in dieselbe Lobby zurück und können noch einmal starten.
#[test]
fn lobby_survives_two_races_and_rejects_strangers() {
    let mut w = World::new(&[LOCAL, WIFI], Settings { track: Some(0), level: 0, ai: false });
    w.start();
    // Wer mitten im Rennen kommt, wird vertröstet und danach aufgenommen
    let addr = SocketAddr::from(([10, 0, 0, 9], 1));
    w.pcs.push(Pc { guest: Guest::new(555, profile(7), w.now), race: None, line: LOCAL, addr, on: true, phase: 0.0, events: vec![], boosts: vec![] });
    w.until(2.0, &mut pilot, |_| false);
    assert!(w.pcs[2].guest.refuse.as_ref().unwrap().contains("läuft gerade"));
    assert!(w.until(400.0, &mut pilot, |w| w.host.phase() == Phase::Over));
    w.until(1.0, &mut pilot, |_| false);
    for p in &mut w.pcs {
        p.guest.back = 1;
    }
    assert!(w.until(5.0, &mut idle, |w| w.pcs.iter().all(|p| p.guest.view.as_ref().is_some_and(|v| v.phase == Phase::Lobby && v.players.len() == 3))));
    assert!(w.pcs[2].guest.refuse.is_none());
    assert!(!w.pcs[0].guest.view.as_ref().unwrap().players[0].me.ready, "Bereit muss neu bestätigt werden");
    for p in &mut w.pcs {
        p.guest.me.ready = true;
    }
    w.start();
    assert_eq!(w.pcs[2].guest.view.as_ref().unwrap().setup.as_ref().unwrap().id, 2);
    w.until(6.0, &mut pilot, |_| false);
    assert!(gap(w.host.race().unwrap().0, w.pcs[2].race.as_ref().unwrap()) < 30.0);
}

/// Ein kurzer Aussetzer des einzigen Fahrers darf das Rennen nicht beenden, endgültiges Gehen schon.
#[test]
fn short_outage_of_the_last_racer_does_not_end_the_race() {
    let mut w = World::new(&[LOCAL], Settings { track: Some(0), level: 0, ai: false });
    w.start();
    w.until(12.0, &mut pilot, |_| false);
    w.pcs[0].on = false;
    w.until(6.0, &mut pilot, |_| false);
    w.pcs[0].on = true;
    w.until(8.0, &mut pilot, |_| false);
    assert_eq!((w.host.phase(), w.host.race().unwrap().0.away), (Phase::Racing, 0));
    w.pcs[0].on = false;
    assert!(w.until(20.0, &mut pilot, |w| w.host.phase() == Phase::Over), "verlassenes Rennen läuft endlos");
}

/// Nach dem Ende steht bei jedem genau der Stand des Hosts, auch bei fehlerfreier Vorhersage.
#[test]
fn final_state_equals_the_host_state() {
    let mut w = World::new(&[LOCAL, LOCAL], Settings { track: Some(0), level: 0, ai: true });
    w.start();
    assert!(w.until(400.0, &mut pilot, |w| w.host.phase() == Phase::Over));
    w.until(2.0, &mut pilot, |_| false);
    let (h, _) = w.host.race().unwrap();
    for p in &w.pcs {
        let r = p.race.as_ref().unwrap();
        for (i, (a, b)) in h.ships.iter().zip(&r.ships).enumerate() {
            let (a, b) = (a.words(), b.words());
            // Letztes Feld ist der Zufallsgenerator, den der Testfahrer beim Gast selbst weiterdreht
            let odd: Vec<_> = (0..a.len() - 1).filter(|&k| a[k] != b[k]).map(|k| (k, f32::from_bits(a[k]), f32::from_bits(b[k]))).collect();
            assert!(odd.is_empty(), "Gleiter {i}, Host {}, Gast {}: {odd:?}", h.time, r.time);
        }
    }
}

/// Der Host kann starten, obwohl jemand nicht bereit ist, und Störer entfernen.
#[test]
fn nobody_can_block_the_lobby() {
    let mut w = World::new(&[LOCAL, WIFI, WIFI], Settings::default());
    w.pcs[2].guest.me.ready = false;
    w.until(2.0, &mut idle, |w| w.host.players_len() == 3);
    let no = w.pcs[0].guest.view.as_ref().unwrap().players.iter().find(|p| !p.me.ready).unwrap().no;
    w.pcs[0].guest.kick = Some(no);
    w.until(2.0, &mut idle, |_| false);
    assert_eq!(w.host.players_len(), 2);
    assert!(w.pcs[2].guest.view.is_none() && w.pcs[2].guest.refuse.as_ref().unwrap().contains("entfernt"));
    assert_eq!(w.pcs[0].guest.kick, None);
    w.pcs[1].guest.me.ready = false;
    w.until(1.0, &mut idle, |_| false);
    w.pcs[0].guest.start = true;
    assert!(w.until(5.0, &mut idle, |w| w.host.phase() == Phase::Racing));
}

/// Pakete ohne die Kennung des Gasts sind gefälscht und bewirken nichts.
#[test]
fn forged_host_packets_are_ignored() {
    let mut w = World::new(&[LOCAL, WIFI], Settings { track: Some(0), level: 0, ai: false });
    w.start();
    w.until(6.0, &mut pilot, |_| false);
    let now = w.now;
    let g = &mut w.pcs[1].guest;
    g.receive(&talk(&Down { id: 1, closed: true, ..Default::default() }), now);
    let mut b = b"JB\x02".to_vec();
    b.extend_from_slice(&[0; 40]);
    g.receive(&b, now);
    assert!(!g.closed && g.view.is_some());
    // Der Ping darf sich durch das Rennen nicht verändern
    w.until(6.0, &mut pilot, |_| false);
    let v = w.pcs[0].guest.view.as_ref().unwrap();
    let ping = v.players.iter().find(|p| p.me.name == "Pilot 3").unwrap().ping;
    assert!((55..90).contains(&ping), "{ping} ms");
}

#[test]
fn other_versions_and_full_lobbies_get_a_reason() {
    let mut h = Host::new(1);
    let ask = |h: &mut Host, id: u64, version: &str| -> Down {
        let addr = SocketAddr::from(([10, 0, 1, id as u8], 9));
        // Auch eine absichtlich knappe Anfrage bekommt keine größere Antwort
        h.receive(addr, b"JB\0{}", 0.0);
        assert!(h.out.is_empty());
        let mut up = Up { version: version.into(), id, me: profile(1), ..Default::default() };
        h.receive(addr, &talk(&up), 0.0);
        let (_, b) = h.out.pop().unwrap();
        // Vor dem Adressnachweis darf die Antwort nicht größer sein als die Frage
        assert!(b.len() <= talk(&up).len() && h.players_len() <= SEATS);
        up.token = serde_json::from_slice::<Down>(&b[3..]).unwrap().token;
        h.receive(addr, &talk(&up), 0.0);
        h.tick(0.0);
        let r = h.out.iter().rev().find(|(a, _)| *a == addr).map(|(_, b)| serde_json::from_slice(&b[3..]).unwrap());
        h.out.clear();
        r.unwrap()
    };
    assert!(ask(&mut h, 1, "0.0.1").refuse.unwrap().contains("Version"));
    for id in 1..=SEATS as u64 {
        assert!(ask(&mut h, id, VERSION).refuse.is_none(), "{id}");
    }
    assert!(ask(&mut h, 99, VERSION).refuse.unwrap().contains("voll"));
}

/// Beliebiger Müll darf weder Host noch Gast abstürzen lassen.
#[test]
fn garbage_never_panics() {
    let mut w = World::new(&[LOCAL, WIFI], Settings { track: Some(2), level: 1, ai: true });
    w.start();
    let mut seen: Vec<Vec<u8>> = vec![];
    w.until(6.0, &mut pilot, |_| false);
    for _ in 0..400 {
        w.tick(&mut pilot);
        seen.extend(w.wire.iter().map(|x| x.3.clone()).take(4));
    }
    let mut rng = Rng(5);
    let addr = w.pcs[1].addr;
    for k in 0..6000 {
        let mut b = seen[(rng.next() * seen.len() as f32) as usize].clone();
        for _ in 0..1 + k % 6 {
            let i = 2 + (rng.next() * (b.len() - 2) as f32) as usize;
            b[i] = (rng.next() * 256.0) as u8;
        }
        b.truncate(if k % 3 == 0 { (rng.next() * b.len() as f32) as usize } else { b.len() });
        w.host.receive(addr, &b, w.now);
        w.pcs[1].guest.receive(&b, w.now);
        if k % 50 == 0 {
            w.until(0.03, &mut pilot, |_| false);
        }
    }
    let r = w.pcs[1].race.as_ref().unwrap();
    assert!(r.ships.iter().all(|s| s.s.is_finite() && s.x.is_finite()));
}

#[test]
fn inputs_survive_the_wire_and_missing_ones_never_repeat_a_key() {
    let i = Input { steer: -0.5, gas: 1.0, brake: true, boost: true, lean: 1.0, ram: -1.0, spin: true, pitch: 0.25 };
    let o = unpack(pack(&i));
    assert!((o.steer - i.steer).abs() < 0.01 && o.gas == 1.0 && o.brake && o.boost && o.spin && o.ram == -1.0 && o.lean == 1.0);
    let mut l = Lane::default();
    l.0.insert(5, pack(&i));
    let held = unpack(l.get(9));
    assert!(held.brake && !held.boost && !held.spin && held.ram == 0.0 && held.gas == 1.0);
    assert_eq!(l.get(4), Pack::default());
}

#[test]
fn addresses_are_understood() {
    use super::link::literal;
    assert_eq!(literal(" 192.168.1.5 "), Some(SocketAddr::from(([192, 168, 1, 5], PORT))));
    assert_eq!(literal("192.168.1.5:5000"), Some(SocketAddr::from(([192, 168, 1, 5], 5000))));
    assert_eq!(literal("2001:db8::1").map(|a| a.port()), Some(PORT));
    assert_eq!(literal("[2001:db8::1]:77").map(|a| a.port()), Some(77));
    assert_eq!(literal("meinrouter.myfritz.net"), None);
}

/// Einmal über echte Sockets auf diesem Rechner: beitreten, starten, fahren, schließen.
#[test]
fn real_sockets_carry_a_race() {
    use super::link::{Session, Table};
    let table = Table::open(1, 47999).unwrap();
    let mut s: Vec<Session> = (1..=2).map(|id| Session::join(id, profile(id as usize), "127.0.0.1:47999")).collect();
    s[0].guest.settings = Some(Settings { track: Some(0), level: 0, ai: false });
    let mut races: Vec<Option<Race>> = vec![None, None];
    let t = std::time::Instant::now();
    while t.elapsed().as_secs_f32() < 8.0 && !races.iter().flatten().any(|r| r.time > 1.0) {
        for (s, race) in s.iter_mut().zip(&mut races) {
            s.poll();
            let Some(v) = s.guest.view.clone() else { continue };
            s.guest.start |= v.phase == Phase::Lobby && v.players.len() == 2 && v.players.iter().all(|p| p.me.ready);
            if let Some(setup) = v.setup.as_ref().filter(|_| !s.guest.racing()) {
                let mut r = setup.race(Arc::new(setup.track()), &v.players);
                s.guest.begin(setup, v.seat, &mut r);
                *race = Some(r);
            }
            if let Some(r) = race {
                let now = s.now();
                s.guest.advance(r, now, 0.008, Input { gas: 1.0, ..Default::default() });
                s.flush();
            }
        }
        std::thread::sleep(std::time::Duration::from_millis(8));
    }
    assert!(races.iter().flatten().all(|r| r.time > 0.5 && r.ships.iter().any(|s| s.vs > 5.0)));
    drop(table);
    let t = std::time::Instant::now();
    while !s[1].guest.closed && t.elapsed().as_secs_f32() < 2.0 {
        s[1].poll();
    }
    assert!(s[1].guest.closed, "Abschied des Hosts fehlt");
}
