//! Sockets und Host-Thread. Nur hier kommen echte Uhr und echtes Netzwerk vor.
use super::guest::Guest;
use super::host::Host;
use super::*;
use std::io;
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr, ToSocketAddrs, UdpSocket};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Receiver, channel};
use std::time::{Duration, Instant};

fn drain(s: &UdpSocket, mut f: impl FnMut(SocketAddr, &[u8])) {
    let mut b = [0; 2048];
    // Begrenzt, damit eine Paketflut das Rennen nicht anhält
    for _ in 0..512 {
        match s.recv_from(&mut b) {
            Ok((n, from)) => f(from, &b[..n]),
            Err(e) if e.kind() == io::ErrorKind::WouldBlock => break,
            // Windows und Linux melden hier auch geschlossene Gegenstellen
            Err(_) => {}
        }
    }
}

/// Die eigene Lobby. Beim Fallenlassen verabschiedet sie sich und gibt den Port frei.
pub struct Table {
    stop: Arc<AtomicBool>,
    thread: Option<std::thread::JoinHandle<()>>,
}

impl Table {
    pub fn open(owner: u64, port: u16) -> io::Result<Self> {
        // IPv6 nimmt je nach System IPv4 schon mit an, dann darf der zweite Versuch scheitern.
        let six = UdpSocket::bind((Ipv6Addr::UNSPECIFIED, port));
        let four = UdpSocket::bind((Ipv4Addr::UNSPECIFIED, port));
        let sockets: Vec<UdpSocket> = match (six, four) {
            (Err(_), Err(e)) => return Err(e),
            (a, b) => [a, b].into_iter().flatten().collect(),
        };
        for s in &sockets {
            s.set_nonblocking(true)?;
        }
        let stop = Arc::new(AtomicBool::new(false));
        let flag = stop.clone();
        let thread = std::thread::Builder::new().name("Lobby".into()).spawn(move || {
            let clock = Instant::now();
            let mut host = Host::new(owner);
            let send = |host: &mut Host| {
                for (to, b) in host.out.drain(..) {
                    // Der Socket der falschen Familie lehnt ab, der andere sendet
                    let _ = sockets.iter().any(|s| s.send_to(&b, to).is_ok());
                }
            };
            while !flag.load(Ordering::Relaxed) {
                for s in &sockets {
                    drain(s, |from, b| host.receive(from, b, clock.elapsed().as_secs_f64()));
                }
                host.tick(clock.elapsed().as_secs_f64());
                send(&mut host);
                std::thread::sleep(Duration::from_millis(1));
            }
            for _ in 0..3 {
                host.close();
                send(&mut host);
                std::thread::sleep(Duration::from_millis(5));
            }
        })?;
        Ok(Self { stop, thread: Some(thread) })
    }
}

impl Drop for Table {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
        if let Some(t) = self.thread.take() {
            let _ = t.join();
        }
    }
}

/// Verbindung dieses Spiels zu einer Lobby, auch zur eigenen.
pub struct Session {
    pub guest: Guest,
    socket: Option<(UdpSocket, SocketAddr)>,
    seek: Option<Receiver<Result<Vec<SocketAddr>, String>>>,
    /// weitere Adressen desselben Namens, falls die erste nicht antwortet
    more: Vec<SocketAddr>,
    since: f64,
    clock: Instant,
    pub error: Option<String>,
    pub table: Option<Table>,
}

impl Session {
    pub fn host(id: u64, me: Profile, settings: Settings) -> io::Result<Self> {
        let table = Table::open(id, PORT)?;
        let mut s = Self::new(id, me);
        s.connect(SocketAddr::from((Ipv4Addr::LOCALHOST, PORT)));
        s.guest.settings = Some(settings);
        s.table = Some(table);
        Ok(s)
    }

    pub fn join(id: u64, me: Profile, address: &str) -> Self {
        let mut s = Self::new(id, me);
        match literal(address) {
            Some(a) => s.connect(a),
            None => {
                // Namen wie „meinrouter.myfritz.net“ nachschlagen, ohne das Bild anzuhalten
                let (tx, rx) = channel();
                let name = address.trim().to_string();
                std::thread::spawn(move || {
                    let full = if name.contains(':') { name.clone() } else { format!("{name}:{PORT}") };
                    // Freigaben gelten meist für IPv4, deshalb zuerst dort versuchen
                    let mut found: Vec<_> = full.to_socket_addrs().map(|a| a.collect()).unwrap_or_default();
                    found.sort_by_key(|a| a.is_ipv4());
                    let _ = tx.send(if found.is_empty() { Err(format!("„{name}“ wurde nicht gefunden.")) } else { Ok(found) });
                });
                s.seek = Some(rx);
            }
        }
        s
    }

    fn new(id: u64, me: Profile) -> Self {
        Self { guest: Guest::new(id, me, 0.0), socket: None, seek: None, more: vec![], since: 0.0, clock: Instant::now(), error: None, table: None }
    }

    fn connect(&mut self, to: SocketAddr) {
        let any = if to.is_ipv4() { IpAddr::from(Ipv4Addr::UNSPECIFIED) } else { Ipv6Addr::UNSPECIFIED.into() };
        let open = || -> io::Result<UdpSocket> {
            let s = UdpSocket::bind((any, 0))?;
            s.set_nonblocking(true)?;
            // Nicht fest verbinden: Über IPv6 antwortet der Host womöglich von einer zweiten Adresse.
            // Echte Antworten erkennt der Gast an seiner Kennung.
            Ok(s)
        };
        self.since = self.now();
        self.guest.retry(self.since);
        match open() {
            Ok(s) => self.socket = Some((s, to)),
            Err(_) if !self.more.is_empty() => self.socket = None,
            Err(_) => self.error = Some("Diese Adresse ist von hier nicht erreichbar.".into()),
        }
    }

    pub fn now(&self) -> f64 {
        self.clock.elapsed().as_secs_f64()
    }

    pub fn poll(&mut self) {
        let now = self.now();
        if self.seek.is_some() {
            self.guest.retry(now);
        }
        if let Some(r) = self.seek.as_ref().and_then(|rx| rx.try_recv().ok()) {
            self.seek = None;
            match r {
                Ok(a) => (self.more, self.since) = (a, -9.0),
                Err(e) => self.error = Some(e),
            }
        }
        let silent = self.guest.view.is_none() && self.guest.refuse.is_none();
        if silent && now - self.since > 2.5 && let Some(a) = self.more.pop() {
            self.connect(a);
        }
        if let Some((s, _)) = &self.socket {
            drain(s, |_, b| self.guest.receive(b, now));
        }
        self.guest.tick(now);
        self.flush();
    }

    pub fn flush(&mut self) {
        for b in self.guest.out.drain(..) {
            if let Some((s, to)) = &self.socket {
                let _ = s.send_to(&b, to);
            }
        }
    }
}

impl Drop for Session {
    fn drop(&mut self) {
        self.guest.leave();
        self.flush();
    }
}

/// IPv4 oder IPv6, mit oder ohne Port.
pub fn literal(s: &str) -> Option<SocketAddr> {
    let s = s.trim();
    s.parse().ok().or_else(|| s.trim_matches(['[', ']']).parse::<IpAddr>().ok().map(|ip| SocketAddr::new(ip, PORT)))
}

/// Adressen dieses Rechners. Dafür wird nichts gesendet, das System nennt nur den Weg nach draußen.
pub fn addresses() -> [Option<IpAddr>; 2] {
    let ask = |from: IpAddr, to: IpAddr| {
        let s = UdpSocket::bind((from, 0)).ok()?;
        s.connect((to, 9)).ok()?;
        Some(s.local_addr().ok()?.ip()).filter(|ip| !ip.is_unspecified() && !ip.is_loopback())
    };
    [
        ask(Ipv4Addr::UNSPECIFIED.into(), Ipv4Addr::new(192, 0, 2, 1).into()),
        ask(Ipv6Addr::UNSPECIFIED.into(), Ipv6Addr::new(0x2001, 0xdb8, 0, 0, 0, 0, 0, 1).into()),
    ]
}
