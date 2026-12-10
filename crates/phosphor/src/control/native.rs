//! MIDI in/out (midir), OSC in (UDP listener thread + Zeroconf) and OSC feedback out.

use std::net::UdpSocket;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, mpsc};
use std::time::Duration;

use phosphor_engine::ControlSource;

use super::Incoming;

#[derive(Default)]
pub struct Backend {
    midi: Vec<midir::MidiInputConnection<()>>,
    /// Outputs of the same devices as the open inputs (controller feedback: motor faders, LED rings).
    midi_out: Vec<midir::MidiOutputConnection>,
    /// Socket feedback goes out from.
    osc_out: Option<UdpSocket>,
    /// Recipients given by name: looked up off the UI thread, kept a minute.
    hosts: crate::net_util::HostCache,
    osc_stop: Option<Arc<AtomicBool>>,
    mdns: Option<mdns_sd::ServiceDaemon>,
}

impl Backend {
    /// Opens every MIDI input except the disabled ones. Returns (all inputs, opened inputs).
    pub fn open_midi(
        &mut self,
        tx: mpsc::Sender<Incoming>,
        clock_tx: mpsc::Sender<(super::ClockEvent, std::time::Instant)>,
        disabled: &std::collections::BTreeSet<String>,
        activity: Arc<std::sync::Mutex<super::Activity>>,
    ) -> (Vec<String>, Vec<String>) {
        // (The old connections close first: a device can't be opened twice.)
        self.midi.clear();
        self.midi_out.clear();
        self.install_midi(connect_midi(tx, clock_tx, disabled, activity))
    }

    /// Puts connections made elsewhere (`connect_midi` on another thread) in place of the old ones.
    pub fn install_midi(&mut self, set: MidiSet) -> (Vec<String>, Vec<String>) {
        self.midi = set.inputs;
        self.midi_out = set.outputs;
        (set.all, set.open)
    }

    pub fn has_midi_out(&self) -> bool {
        !self.midi_out.is_empty()
    }

    pub fn send_midi(&mut self, msg: &[u8]) {
        for c in &mut self.midi_out {
            let _ = c.send(msg);
        }
    }

    /// One float message to every recipient; never blocks (UDP).
    pub fn send_osc(&mut self, ips: &[String], port: u16, address: &str, value: f32) {
        self.send_osc_args(ips, port, address, &[value]);
    }

    /// One message with any number of floats to every recipient; never blocks (UDP).
    pub fn send_osc_args(&mut self, ips: &[String], port: u16, address: &str, values: &[f32]) {
        self.send_osc_message(ips, port, address, values.iter().map(|v| rosc::OscType::Float(*v)).collect());
    }

    /// A query's answer: the value, and a menu item's name after it.
    pub fn send_osc_answer(&mut self, ip: &str, port: u16, address: &str, value: f32, name: Option<String>) {
        let args = std::iter::once(rosc::OscType::Float(value)).chain(name.map(rosc::OscType::String)).collect();
        self.send_osc_message(&[ip.to_string()], port, address, args);
    }

    fn send_osc_message(&mut self, ips: &[String], port: u16, address: &str, args: Vec<rosc::OscType>) {
        if ips.is_empty() {
            return;
        }
        if self.osc_out.is_none() {
            self.osc_out = UdpSocket::bind("0.0.0.0:0").and_then(|s| s.set_nonblocking(true).map(|()| s)).ok();
        }
        let Some(sock) = &self.osc_out else { return };
        let msg = rosc::OscPacket::Message(rosc::OscMessage { addr: address.to_string(), args });
        let Ok(bytes) = rosc::encoder::encode(&msg) else { return };
        for ip in ips {
            // (A name not found yet, or not at all, is skipped: never a lookup per message on the UI thread.)
            if let Some(to) = self.hosts.addr(ip, port).filter(|a| a.is_ipv4()) {
                let _ = sock.send_to(&bytes, to);
            }
        }
    }

    /// Listens for OSC on `port` (announced over Zeroconf) and on each of `extra` (other apps that only send to
    /// their own port). Replaces any listeners already open. Returns the extra ports that couldn't open (and why).
    pub fn open_osc(&mut self, port: u16, extra: &[u16], tx: mpsc::Sender<Incoming>, text_tx: mpsc::Sender<(String, String)>, ask_tx: mpsc::Sender<super::ask::OscAsk>, ip: Option<&str>, activity: Arc<std::sync::Mutex<super::Activity>>) -> Result<Vec<String>, String> {
        if let Some(stop) = self.osc_stop.take() {
            stop.store(true, Ordering::Relaxed);
        }
        self.mdns = None;
        let stop = Arc::new(AtomicBool::new(false));
        self.osc_stop = Some(stop.clone());
        listen_osc(port, stop.clone(), tx.clone(), text_tx.clone(), ask_tx.clone(), activity.clone())?;
        let mut failed = Vec::new();
        for &p in extra.iter().filter(|p| **p != port) {
            if let Err(e) = listen_osc(p, stop.clone(), tx.clone(), text_tx.clone(), ask_tx.clone(), activity.clone()) {
                failed.push(format!("{p}: {e}"));
            }
        }
        // Zeroconf, so controllers can pick "Phosphor" from a list instead of typing an IP.
        if let Some(ip) = ip
            && let Ok(daemon) = mdns_sd::ServiceDaemon::new()
        {
            // One name per computer ("Phosphor on Studio Mac"), so several Phosphors on a network can be told apart.
            let (name, host) = super::discovery::identity();
            if let Ok(info) = mdns_sd::ServiceInfo::new("_osc._udp.local.", &name, &host, ip, port, super::discovery::properties())
                && daemon.register(info).is_ok()
            {
                self.mdns = Some(daemon);
            }
        }
        Ok(failed)
    }
}

fn parse_midi(msg: &[u8]) -> Option<Incoming> {
    let (status, channel) = (msg.first()? & 0xF0, msg.first()? & 0x0F);
    match status {
        0xB0 => Some(Incoming { source: ControlSource::MidiCc { channel, cc: *msg.get(1)? }, value: *msg.get(2)? as f32 / 127.0 }),
        0x90 => Some(Incoming { source: ControlSource::MidiNote { channel, note: *msg.get(1)? }, value: *msg.get(2)? as f32 / 127.0 }),
        0x80 => Some(Incoming { source: ControlSource::MidiNote { channel, note: *msg.get(1)? }, value: 0.0 }),
        _ => None,
    }
}

/// One OSC port's listener thread: every message is counted per sender (unless blocked) and delivered.
fn listen_osc(port: u16, stop: Arc<AtomicBool>, tx: mpsc::Sender<Incoming>, text_tx: mpsc::Sender<(String, String)>, ask_tx: mpsc::Sender<super::ask::OscAsk>, activity: Arc<std::sync::Mutex<super::Activity>>) -> Result<(), String> {
    // (The listener being replaced lets go of the port within its read timeout.)
    let socket = crate::net_util::bind_retrying(|| UdpSocket::bind(("0.0.0.0", port))).map_err(|e| e.to_string())?;
    socket.set_read_timeout(Some(Duration::from_millis(200))).map_err(|e| e.to_string())?;
    std::thread::Builder::new()
        .name(format!("phosphor-osc {port}"))
        .spawn(move || {
            let mut buf = [0u8; 65_536];
            while !stop.load(Ordering::Relaxed) {
                let Ok((n, from)) = socket.recv_from(&mut buf) else { continue };
                let Ok((_, packet)) = rosc::decoder::decode_udp(&buf[..n]) else { continue };
                let ip = from.ip().to_string();
                {
                    let mut a = activity.lock().unwrap();
                    if a.osc_blocked.contains(&ip) {
                        continue;
                    }
                    let address = match &packet {
                        rosc::OscPacket::Message(m) => m.addr.clone(),
                        rosc::OscPacket::Bundle(_) => "(bundle)".into(),
                    };
                    let e = a.osc.entry(ip.clone()).or_insert(super::OscSender {
                        ip: ip.clone(),
                        count: 0,
                        last_address: String::new(),
                        last_seen: std::time::Instant::now(),
                        uses_builtin: false,
                    });
                    e.uses_builtin |= address.starts_with("/phosphor/");
                    e.count += 1;
                    e.last_address = address;
                    e.last_seen = std::time::Instant::now();
                }
                deliver(packet, &ip, &tx, &text_tx, &ask_tx);
            }
        })
        .map_err(|e| e.to_string())?;
    Ok(())
}

fn deliver(packet: rosc::OscPacket, from: &str, tx: &mpsc::Sender<Incoming>, text_tx: &mpsc::Sender<(String, String)>, ask_tx: &mpsc::Sender<super::ask::OscAsk>) {
    use super::ask::Arg;
    match packet {
        rosc::OscPacket::Message(m) => {
            // A built-in address asked something ("?", "+" 0.1, a menu item by number or name).
            let args: Vec<Arg> = m
                .args
                .iter()
                .filter_map(|a| match a {
                    rosc::OscType::String(s) => Some(Arg::Text(s.clone())),
                    rosc::OscType::Int(i) => Some(Arg::Whole(*i as i64)),
                    rosc::OscType::Long(i) => Some(Arg::Whole(*i)),
                    rosc::OscType::Float(f) => Some(Arg::Number(*f)),
                    rosc::OscType::Double(d) => Some(Arg::Number(*d as f32)),
                    _ => None,
                })
                .collect();
            if let Some((kind, quiet)) = super::ask::parse(&m.addr, &args) {
                let _ = ask_tx.send(super::ask::OscAsk { address: m.addr.clone(), from: from.to_string(), kind });
                if quiet {
                    return;
                }
            }
            // Words (for text layers) go their own way, as well as counting as a press.
            if let Some(words) = m.args.iter().find_map(|a| if let rosc::OscType::String(s) = a { Some(s.clone()) } else { None }) {
                let _ = text_tx.send((m.addr.clone(), words));
            }
            let value = m.args.iter().find_map(|a| match a {
                rosc::OscType::Float(f) => Some(*f),
                rosc::OscType::Double(d) => Some(*d as f32),
                rosc::OscType::Int(i) => Some(*i as f32),
                rosc::OscType::Long(i) => Some(*i as f32),
                rosc::OscType::Bool(b) => Some(if *b { 1.0 } else { 0.0 }),
                _ => None,
            });
            // Several numbers (or an OSC color): each also on `<address>/<k>`, so one message can set a color.
            let values: Vec<f32> = m
                .args
                .iter()
                .flat_map(|a| match a {
                    rosc::OscType::Float(f) => vec![*f],
                    rosc::OscType::Double(d) => vec![*d as f32],
                    rosc::OscType::Int(i) => vec![*i as f32],
                    rosc::OscType::Color(c) => [c.red, c.green, c.blue, c.alpha].map(|v| v as f32 / 255.0).to_vec(),
                    _ => Vec::new(),
                })
                .collect();
            let first = values.first().copied().or(value).unwrap_or(1.0);
            let _ = tx.send(Incoming { source: ControlSource::Osc { address: m.addr.clone() }, value: first });
            if values.len() > 1 {
                for (k, v) in values.iter().enumerate() {
                    let _ = tx.send(Incoming { source: ControlSource::Osc { address: format!("{}/{k}", m.addr) }, value: *v });
                }
            }
        }
        rosc::OscPacket::Bundle(b) => {
            for p in b.content {
                deliver(p, from, tx, text_tx, ask_tx);
            }
        }
    }
}

/// The LAN address other devices should talk to.
pub fn local_ip() -> Option<String> {
    // PHOSPHOR_BENCH_ADDRESS=192.168.1.20: a made-up address shown in place of this computer's own (pictures for the
    // website and the manual must not show a real network's addresses).
    if let Ok(made_up) = std::env::var("PHOSPHOR_BENCH_ADDRESS") {
        return Some(made_up);
    }
    // Asked a few times every frame while the Session panel shows its links: a socket each time was wasted work.
    // Kept a few seconds (a new Wi-Fi shows up soon after).
    static KEPT: std::sync::Mutex<Option<(std::time::Instant, Option<String>)>> = std::sync::Mutex::new(None);
    let mut kept = KEPT.lock().unwrap_or_else(|e| e.into_inner());
    if let Some((at, ip)) = kept.as_ref()
        && at.elapsed() < std::time::Duration::from_secs(3)
    {
        return ip.clone();
    }
    let ip = ask_local_ip();
    *kept = Some((std::time::Instant::now(), ip.clone()));
    ip
}

fn ask_local_ip() -> Option<String> {
    let s = UdpSocket::bind("0.0.0.0:0").ok()?;
    s.connect("8.8.8.8:80").ok()?;
    Some(s.local_addr().ok()?.ip().to_string())
}

/// Game controllers (gilrs): one thread for as long as Phosphor runs, sending each button / stick / trigger change
/// as an `Incoming` (buttons press 1 / release 0; sticks -1..1 and triggers 0..1 as 0..1).
pub fn start_gamepads(tx: mpsc::Sender<super::Incoming>) {
    static STARTED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
    if STARTED.swap(true, std::sync::atomic::Ordering::Relaxed) {
        return;
    }
    let _ = std::thread::Builder::new().name("phosphor-gamepads".into()).spawn(move || {
        let Ok(mut g) = gilrs::Gilrs::new() else {
            log::info!("gamepads: not available");
            return;
        };
        loop {
            while let Some(ev) = g.next_event() {
                let (input, value) = match ev.event {
                    gilrs::EventType::ButtonChanged(b, v, _) => (format!("{b:?}"), v),
                    gilrs::EventType::AxisChanged(a, v, _) => (format!("{a:?}"), (v + 1.0) * 0.5),
                    _ => continue,
                };
                if input == "Unknown" {
                    continue;
                }
                let source = phosphor_engine::ControlSource::Gamepad { input };
                if tx.send(super::Incoming { source, value: value.clamp(0.0, 1.0) }).is_err() {
                    return;
                }
            }
            std::thread::sleep(std::time::Duration::from_millis(4));
        }
    });
}

/// MIDI connections made in one go (can be made off the UI thread, then `Backend::install_midi`).
pub struct MidiSet {
inputs: Vec<midir::MidiInputConnection<()>>,
outputs: Vec<midir::MidiOutputConnection>,
/// Every input, and the ones opened.
pub all: Vec<String>,
pub open: Vec<String>,
}

/// Opens every MIDI input except the disabled ones, and the outputs of the same devices (feedback).
pub fn connect_midi(
    tx: mpsc::Sender<Incoming>,
    clock_tx: mpsc::Sender<(super::ClockEvent, std::time::Instant)>,
    disabled: &std::collections::BTreeSet<String>,
    activity: Arc<std::sync::Mutex<super::Activity>>,
) -> MidiSet {
    let (mut inputs, mut outputs) = (Vec::new(), Vec::new());
    let mut all = Vec::new();
    let mut open = Vec::new();
    let Ok(probe) = midir::MidiInput::new("Phosphor") else { return MidiSet { inputs, outputs, all, open } };
    for port in probe.ports() {
        let name = probe.port_name(&port).unwrap_or_else(|_| "MIDI".into());
        all.push(name.clone());
        if disabled.contains(&name) {
            continue;
        }
        let Ok(mut input) = midir::MidiInput::new("Phosphor") else { continue };
        // Keep clock and Start/Stop (MIDI clock sync); drop SysEx and active sensing.
        input.ignore(midir::Ignore::SysexAndActiveSense);
        let tx = tx.clone();
        let clock_tx = clock_tx.clone();
        let activity = activity.clone();
        let seen_name = name.clone();
        let conn = input.connect(
            &port,
            "phosphor-in",
            move |_, msg, _| {
                activity.lock().unwrap().midi_seen.insert(seen_name.clone(), std::time::Instant::now());
                let clock = match msg.first() {
                    Some(0xF1) => Some(super::ClockEvent::Quarter(msg.get(1).copied().unwrap_or(0))),
                    Some(0xF8) => Some(super::ClockEvent::Tick),
                    Some(0xFA) => Some(super::ClockEvent::Start),
                    Some(0xFB) => Some(super::ClockEvent::Continue),
                    Some(0xFC) => Some(super::ClockEvent::Stop),
                    _ => None,
                };
                if let Some(e) = clock {
                    let _ = clock_tx.send((e, std::time::Instant::now()));
                    return;
                }
                if let Some(incoming) = parse_midi(msg) {
                    let _ = tx.send(incoming);
                }
            },
            (),
        );
        if let Ok(conn) = conn {
            inputs.push(conn);
            open.push(name);
        }
    }
    // Feedback goes to the outputs whose names match an open input (one device, two directions).
    if let Ok(probe) = midir::MidiOutput::new("Phosphor") {
        for port in probe.ports() {
            let name = probe.port_name(&port).unwrap_or_default();
            if !open.contains(&name) {
                continue;
            }
            if let Ok(output) = midir::MidiOutput::new("Phosphor")
                && let Ok(conn) = output.connect(&port, "phosphor-out")
            {
                outputs.push(conn);
            }
        }
    }
    MidiSet { inputs, outputs, all, open }
}

