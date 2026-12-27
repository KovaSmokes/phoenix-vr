//! Finds a Puffco over Windows Bluetooth, pairs with it and carries questions to it. What they mean is in peak.rs.
use crate::engine::Shared;
use crate::hr::{bluetooth_problem, bytes, mac};
use crate::peak::{answer, frame, set, visit, Do, End, Fail, Wire};
use std::collections::HashMap;
use std::sync::mpsc::{channel, Receiver, RecvTimeoutError};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use windows::core::{Error, Ref, Result as Win, GUID};
use windows::Devices::Bluetooth::Advertisement::*;
use windows::Devices::Bluetooth::GenericAttributeProfile::*;
use windows::Devices::Bluetooth::*;
use windows::Devices::Enumeration::*;
use windows::Foundation::TypedEventHandler;
use windows::Storage::Streams::DataWriter;
const SERVICE: GUID = GUID::from_u128(0xe276967f_ea8a_478a_a92e_d78f5dd15dd5);
const OLD: GUID = GUID::from_u128(0x06caf9c0_74d3_454f_9be9_e30cd999c17a);
const VERSION: GUID = GUID::from_u128(0x05434bca_cc7f_4ef6_bbb3_b1c520b9800c);
const ASK: GUID = GUID::from_u128(0x60133d5c_5727_4f2c_9697_d842c5292a3c);
const REPLY: GUID = GUID::from_u128(0x8dc5ec05_8f7d_45ad_99db_3fbde65dbd9c);
struct Seen { name: String, ours: bool, kind: BluetoothAddressType, signal: i16 }
type List = Arc<Mutex<HashMap<u64, Seen>>>;
struct Scan(BluetoothLEAdvertisementWatcher);
impl Drop for Scan { fn drop(&mut self) { let _ = self.0.Stop(); } }
fn looks(name: &str) -> bool { let n = name.to_lowercase(); !n.contains("pivot") && ["puffco", "proxy", "peak"].iter().any(|x| n.contains(x)) }
fn scan(list: &List) -> Win<Scan> {
    let w = BluetoothLEAdvertisementWatcher::new()?; w.SetScanningMode(BluetoothLEScanningMode::Active)?; let list = list.clone();
    w.Received(&TypedEventHandler::new(move |_, a: Ref<'_, BluetoothLEAdvertisementReceivedEventArgs>| {
        let Some(a) = a.as_ref() else { return Ok(()) }; let ad = a.Advertisement()?; let (name, ids) = (ad.LocalName()?.to_string(), ad.ServiceUuids()?);
        let ours = looks(&name) || (0..ids.Size()?).any(|i| ids.GetAt(i).map(|u| u == SERVICE || u == OLD).unwrap_or(false));
        let mut l = list.lock().unwrap(); let e = l.entry(a.BluetoothAddress()?).or_insert(Seen { name: String::new(), ours: false, kind: a.BluetoothAddressType()?, signal: -127 });
        if !name.is_empty() { e.name = name; } e.ours |= ours; e.signal = a.RawSignalStrengthInDBm()?; Ok(())
    }))?;
    w.Start()?; Ok(Scan(w))
}
struct Link { device: BluetoothLEDevice, session: Option<GattSession>, service: Option<GattDeviceService>, ask: Option<GattCharacteristic>, reply: Option<(GattCharacteristic, i64)>, rx: Receiver<Vec<u8>>, seq: u16, size: usize }
impl Drop for Link {
    fn drop(&mut self) {
        if let Some((c, t)) = &self.reply { let _ = c.RemoveValueChanged(*t); let _ = c.WriteClientCharacteristicConfigurationDescriptorAsync(GattClientCharacteristicConfigurationDescriptorValue::None).and_then(|o| o.get()); }
        if let Some(s) = &self.service { let _ = s.Close(); }
        if let Some(s) = &self.session { let _ = s.SetMaintainConnection(false); let _ = s.Close(); }
        let _ = self.device.Close();
    }
}
impl Wire for Link {
    fn most(&self) -> usize { self.size.saturating_sub(3).max(20) }
    fn alive(&self) -> bool { self.device.ConnectionStatus().map(|s| s == BluetoothConnectionStatus::Connected).unwrap_or(false) }
    fn call(&mut self, op: u8, body: &[u8]) -> Result<Vec<u8>, Fail> {
        let gone = |w: &str| Fail::Gone(w.into()); let Some(ask) = &self.ask else { return Err(gone("it is not connected")) };
        self.seq = if self.seq == u16::MAX { 1 } else { self.seq + 1 }; while self.rx.try_recv().is_ok() {}
        let send = || -> Win<GattCommunicationStatus> { let w = DataWriter::new()?; w.WriteBytes(&frame(self.seq, op, body))?; ask.WriteValueWithOptionAsync(&w.DetachBuffer()?, GattWriteOption::WriteWithoutResponse)?.get() };
        match send() { Ok(GattCommunicationStatus::Success) => {} Ok(s) => { crate::log::write(&format!("puffco: send {}", s.0)); return Err(gone("the connection dropped")); } Err(e) => { crate::log::write(&format!("puffco: send {:08X}", e.code().0)); return Err(gone("the connection dropped")); } }
        let end = Instant::now() + Duration::from_secs(4);
        loop {
            let Ok(b) = self.rx.recv_timeout(end.saturating_duration_since(Instant::now())) else { return Err(gone(if self.alive() { "it stopped answering" } else { "the connection dropped" })) };
            match answer(&b) { Some((s, 0, v)) if s == self.seq => return Ok(v), Some((s, c, _)) if s == self.seq => return Err(Fail::No(c)), _ => {} }
        }
    }
}
/// Pairing with the button is the one step the person has to help with, so its failures say what to do.
enum Bad { Pair(i32), Stale, Final(String), Again(String) }
fn said(w: &'static str) -> impl Fn(Error) -> Bad { move |e| Bad::Again(format!("{w} ({:08X})", e.code().0)) }
/// Pairs once. Some PCs refuse the usual way, so later tries only ask for encryption. The number says why it failed.
fn bond(d: &BluetoothLEDevice, go: u32) -> Result<(), i32> {
    let r = (|| -> Win<DevicePairingResultStatus> {
        let c = d.DeviceInformation()?.Pairing()?.Custom()?; let t = c.PairingRequested(&TypedEventHandler::new(|_, a: Ref<'_, DevicePairingRequestedEventArgs>| { if let Some(a) = a.as_ref() { a.Accept()?; } Ok(()) }))?;
        let r = if go == 0 { c.PairAsync(DevicePairingKinds::ConfirmOnly) } else { c.PairWithProtectionLevelAsync(DevicePairingKinds::ConfirmOnly, DevicePairingProtectionLevel::Encryption) }.and_then(|o| o.get()).and_then(|r| r.Status()); let _ = c.RemovePairingRequested(t); r
    })();
    crate::log::write(&format!("puffco: pairing try {go}: {}", match &r { Ok(s) => format!("result {}", s.0), Err(e) => format!("{:08X} {}", e.code().0, e.message()) }));
    match r { Ok(DevicePairingResultStatus::Paired | DevicePairingResultStatus::AlreadyPaired) => Ok(()), Ok(s) => Err(s.0), Err(e) => Err(e.code().0) }
}
fn paired(d: &BluetoothLEDevice) -> bool { d.DeviceInformation().and_then(|i| i.Pairing()).and_then(|p| p.IsPaired()).unwrap_or(false) }
fn find(s: &GattDeviceService, id: GUID) -> Result<GattCharacteristic, Bad> {
    let r = s.GetCharacteristicsForUuidWithCacheModeAsync(id, BluetoothCacheMode::Uncached).and_then(|o| o.get()).map_err(said("could not read it"))?; let st = r.Status().map_err(said("could not read it"))?;
    let l = r.Characteristics().map_err(said("could not read it"))?; if st != GattCommunicationStatus::Success || l.Size().unwrap_or(0) == 0 { return Err(Bad::Again(format!("it did not share everything ({})", st.0))); } l.GetAt(0).map_err(said("could not read it"))
}
/// Gets as far as the Peak being ready for questions. What was opened is kept in `k`, so it is closed again whatever happens.
fn ready(k: &mut Link, tx: &std::sync::mpsc::Sender<Vec<u8>>, sh: &Shared, tries: u32) -> Result<(), Bad> {
    let all = k.device.GetGattServicesWithCacheModeAsync(BluetoothCacheMode::Uncached).and_then(|o| o.get()).map_err(said("could not reach it"))?; let st = all.Status().map_err(said("could not reach it"))?;
    if st != GattCommunicationStatus::Success { return Err(Bad::Again("it is out of range, asleep, or busy with another app".into())); }
    let l = all.Services().map_err(said("could not read it"))?; let mut ids = vec![];
    for i in 0..l.Size().unwrap_or(0) { let Ok(s) = l.GetAt(i) else { continue }; let id = s.Uuid().unwrap_or_default(); ids.push(id); if id == SERVICE && k.service.is_none() { k.service = Some(s); } else { let _ = s.Close(); } }
    crate::log::write(&format!("puffco: services {ids:?}, paired {}", paired(&k.device)));
    if k.service.is_none() { return Err(if ids.contains(&OLD) { Bad::Final("Your Peak's software is too old for this. Update it once in the Puffco app, then connect again.".into()) } else if ids.is_empty() { Bad::Again("it did not share anything".into()) } else { Bad::Final("That device is not a Peak Pro or a New Proxy.".into()) }); }
    if !paired(&k.device) {
        set(sh, "connecting", if tries == 0 { "Pairing with your Peak" } else { "Pairing again. Keep the logo glowing blue" });
        if tries > 0 { if let Some(s) = k.service.take() { let _ = s.Close(); } }
        match bond(&k.device, tries) { Ok(()) => { // Windows starts over after pairing, so what was opened before is no use any more.
            if let Some(s) = k.service.take() { let _ = s.Close(); } std::thread::sleep(Duration::from_millis(1200)); return Err(Bad::Again("paired, connecting again".into())); }
            Err(c) => return Err(Bad::Pair(c)) }
    }
    let s = k.service.clone().unwrap();
    // The Peak only answers over a protected connection, and reading this is what makes Windows protect it.
    let v = find(&s, VERSION)?.ReadValueWithCacheModeAsync(BluetoothCacheMode::Uncached).and_then(|o| o.get()).map_err(said("could not read it"))?; let st = v.Status().map_err(said("could not read it"))?;
    crate::log::write(&format!("puffco: version read {} {:?}", st.0, v.Value().and_then(|b| bytes(&b)).ok())); if st != GattCommunicationStatus::Success { return Err(Bad::Stale); }
    let ask = find(&s, ASK)?; let reply = find(&s, REPLY)?; let tx = tx.clone();
    let t = reply.ValueChanged(&TypedEventHandler::new(move |_, a: Ref<'_, GattValueChangedEventArgs>| { if let Some(a) = a.as_ref() { let _ = tx.send(bytes(&a.CharacteristicValue()?)?); } Ok(()) })).map_err(said("could not listen"))?;
    let st = reply.WriteClientCharacteristicConfigurationDescriptorAsync(GattClientCharacteristicConfigurationDescriptorValue::Notify).and_then(|o| o.get()); k.reply = Some((reply, t));
    match st { Ok(GattCommunicationStatus::Success) => {} Ok(x) => return Err(if x == GattCommunicationStatus::AccessDenied || x == GattCommunicationStatus::ProtocolError { Bad::Stale } else { Bad::Again("it would not start answering".into()) }), Err(e) => return Err(said("it would not start answering")(e)) }
    // Long answers only fit once both sides have agreed on bigger pieces, which takes a moment.
    let end = Instant::now() + Duration::from_secs(3); let mut size = 23;
    while Instant::now() < end { size = k.session.as_ref().and_then(|s| s.MaxPduSize().ok()).unwrap_or(size); if size > 60 { break; } std::thread::sleep(Duration::from_millis(100)); }
    crate::log::write(&format!("puffco: piece size {size}")); k.size = size as usize; k.ask = Some(ask); Ok(())
}
/// When it fails, it says why, and whether Pair again is what helps.
fn open(sh: &Shared, a: u64, kind: Option<BluetoothAddressType>) -> Result<Link, (String, bool)> {
    let mut last = String::new(); let (mut tries, began) = (0, Instant::now());
    for go in 0..8 {
        let dev = match kind { Some(k) => BluetoothLEDevice::FromBluetoothAddressWithBluetoothAddressTypeAsync(a, k), None => BluetoothLEDevice::FromBluetoothAddressAsync(a) }.and_then(|o| o.get());
        let device = match dev { Ok(d) => d, Err(e) => { last = format!("could not reach it ({:08X})", e.code().0); std::thread::sleep(Duration::from_secs(1)); continue; } };
        let session = device.BluetoothDeviceId().and_then(|i| GattSession::FromDeviceIdAsync(&i)).and_then(|o| o.get()).ok(); if let Some(s) = &session { let _ = s.SetMaintainConnection(true); }
        let (tx, rx) = channel(); let mut k = Link { device, session, service: None, ask: None, reply: None, rx, seq: 0, size: 23 };
        match ready(&mut k, &tx, sh, tries) {
            Ok(()) => return Ok(k),
            Err(Bad::Final(w)) => return Err((w, false)),
            Err(Bad::Pair(c)) => {
                tries += 1; if tries > 2 || began.elapsed() > Duration::from_secs(45) { drop(k); unpair(a, kind); return Err((crate::peak::unpaired(c), false)); }
                // Windows can keep half of a failed pairing, and then every next one fails too.
                drop(k); unpair(a, kind); std::thread::sleep(Duration::from_millis(1500)); continue;
            }
            Err(Bad::Stale) => { crate::log::write("puffco: the pairing was not accepted"); last = "stale".into(); }
            Err(Bad::Again(w)) => { crate::log::write(&format!("puffco: try {go}: {w}")); last = w; }
        }
        drop(k); set(sh, "connecting", "Connecting to your Peak"); std::thread::sleep(Duration::from_millis(900));
    }
    let stale = last == "stale"; Err((if stale { "Windows is using an old pairing that your Peak no longer accepts. Press Pair again.".into() } else { format!("Could not connect: {last}. Tap your Peak's button to wake it, close the Puffco app on your phone, and try again.") }, stale))
}
fn unpair(a: u64, kind: Option<BluetoothAddressType>) { let r = match kind { Some(k) => BluetoothLEDevice::FromBluetoothAddressWithBluetoothAddressTypeAsync(a, k), None => BluetoothLEDevice::FromBluetoothAddressAsync(a) }.and_then(|o| o.get()).and_then(|d| d.DeviceInformation()?.Pairing()?.UnpairAsync()?.get()?.Status()); crate::log::write(&format!("puffco: unpaired {}", r.map(|s| s == DeviceUnpairingResultStatus::Unpaired || s == DeviceUnpairingResultStatus::AlreadyUnpaired).unwrap_or(false))); }
fn number(a: &str) -> u64 { u64::from_str_radix(&a.replace(':', ""), 16).unwrap_or(0) }
/// Looks around until there is one Peak to connect to, or somebody picks from the list. With `skip` it is for another Peak: those are
/// left out, and somebody always picks, because it could be a friend's.
fn look(sh: &Shared, rx: &Receiver<Do>, list: &List, want: &str, skip: Option<&[u64]>, wrong: &[u64]) -> Result<(u64, String), Option<Do>> {
    if let Some(p) = bluetooth_problem() { set(sh, "error", p); return Err(None); }
    list.lock().unwrap().clear(); sh.live.lock().unwrap().peak.found.clear(); set(sh, "scanning", "");
    let _s = match scan(list) { Ok(s) => s, Err(e) => { set(sh, "error", format!("Could not search: {}", e.message())); return Err(None); } }; let (began, mut first, mut wide) = (Instant::now(), None::<Instant>, false);
    loop {
        match rx.recv_timeout(Duration::from_millis(400)) { Ok(Do::Pick(a, n)) => return Ok((number(&a), n)), Ok(Do::Act(v)) if v["do"] == "stop" => sh.live.lock().unwrap().peak.owe_stop(), Ok(Do::Connect | Do::Add) | Ok(Do::Read) | Ok(Do::Act(_)) | Err(RecvTimeoutError::Timeout) => {} Ok(d) => return Err(Some(d)), Err(RecvTimeoutError::Disconnected) => return Err(Some(Do::Off)) }
        let l = list.lock().unwrap(); if let Some(x) = l.get(&number(want)).filter(|_| !want.is_empty()) { return Ok((number(want), x.name.clone())); }
        let mut ours: Vec<_> = l.iter().filter(|x| x.1.ours && !skip.is_some_and(|s| s.contains(x.0))).collect(); ours.sort_by_key(|x| -x.1.signal); if !ours.is_empty() && first.is_none() { first = Some(Instant::now()); }
        if skip.is_none() && want.is_empty() && ours.len() == 1 && !wrong.contains(ours[0].0) && first.map(|t| t.elapsed() > Duration::from_secs(3)).unwrap_or(false) { return Ok((*ours[0].0, ours[0].1.name.clone())); }
        // A renamed Peak does not say what it is, so everything nearby with a name is offered: right away when it is a new one, and after a while when it is about the one from last time.
        wide |= want.is_empty() || began.elapsed() > Duration::from_secs(12); let mut show: Vec<_> = l.iter().filter(|x| (x.1.ours || wide && !x.1.name.is_empty()) && !skip.is_some_and(|s| s.contains(x.0))).collect(); show.sort_by_key(|x| -x.1.signal);
        let f: Vec<_> = show.iter().map(|(a, x)| (mac(**a), if x.name.is_empty() { "Puffco".into() } else { x.name.clone() }, x.ours || crate::peak::peakish(&x.name))).collect(); drop(l);
        let some = { let mut l = sh.live.lock().unwrap(); crate::peak::line_up(&mut l.peak.found, f); !l.peak.found.is_empty() };
        if began.elapsed() > Duration::from_secs(if some { 300 } else { 90 }) { set(sh, "error", "No Peak found. Hold its button until the logo glows blue, keep it close to this PC, and close the Puffco app on your phone."); return Err(None); }
    }
}
pub fn run(sh: Shared, rx: Receiver<Do>) {
    unsafe { let _ = windows::Win32::System::Com::CoInitializeEx(None, windows::Win32::System::Com::COINIT_MULTITHREADED); }
    let list: List = Default::default(); let mut next: Option<Do> = None; let mut wrong: Vec<u64> = vec![];
    // It only ever connects because somebody pressed Connect, never when the app opens. The Peak takes one connection at a time.
    loop {
        let d = match next.take() { Some(d) => d, None => match rx.recv() { Ok(d) => d, Err(_) => return } };
        if !matches!(d, Do::Act(_)) { sh.live.lock().unwrap().peak.adding = matches!(d, Do::Add); }
        if matches!(d, Do::Connect | Do::Pick(..) | Do::Repair) { sh.live.lock().unwrap().peak.anew(); } let saved = sh.settings.lock().unwrap().peak.address.clone();
        let (mut a, mut n) = match d {
            Do::Act(v) => { let mut l = sh.live.lock().unwrap(); let hot = v["do"] == "stop" && l.peak.lost_hot(); if hot { l.peak.owe_stop(); } drop(l); crate::peak::say(&sh, if hot { "!Press Connect, and it stops as soon as your Peak is back. To stop it now, use the button on the Peak." } else { "!Connect your Peak first." }); continue; }
            Do::Off | Do::Read => { sh.live.lock().unwrap().peak.stop = None; set(&sh, "off", ""); continue; }
            Do::Repair => { if !saved.is_empty() { let a = number(&saved); let kind = list.lock().unwrap().get(&a).map(|x| x.kind); unpair(a, kind); std::thread::sleep(Duration::from_secs(1)); } match look(&sh, &rx, &list, &saved, None, &wrong) { Ok(x) => x, Err(d) => { next = d; continue; } } }
            // One that never connected was a wrong pick, so it is not waited for.
            Do::Connect => match look(&sh, &rx, &list, if crate::peak::met(&sh.live.lock().unwrap().peak.known.clone(), &saved) { &saved } else { "" }, None, &wrong) { Ok(x) => x, Err(d) => { next = d; continue; } },
            Do::Add => { let known: Vec<u64> = sh.live.lock().unwrap().peak.known.iter().map(|k| number(&k.address)).collect(); match look(&sh, &rx, &list, "", Some(&known), &wrong) { Ok(x) => { let mut l = sh.live.lock().unwrap(); l.peak.anew(); l.peak.stop = None; l.peak.hot_at = None; x } Err(d) => { next = d; continue; } } }
            Do::Pick(a, n) => (number(&a), n),
        };
        sh.live.lock().unwrap().peak.adding = false; let mut again = 0;
        loop {
            set(&sh, "connecting", "Connecting to your Peak"); let kind = list.lock().unwrap().get(&a).map(|x| x.kind);
            // Kept before connecting too, so Pair again knows which one it is about.
            let was = { let mut s = sh.settings.lock().unwrap(); let was = (s.peak.address.clone(), s.peak.name.clone()); s.peak.address = mac(a); s.peak.name = n.clone(); s.save(); was }; crate::peak::turn_to(&sh, &mac(a));
            let mut k = match open(&sh, a, kind) { Ok(k) => k, Err((w, stale)) => { let met = crate::peak::met(&sh.live.lock().unwrap().peak.known, &mac(a)); if met || stale { set(&sh, "error", w); } else { crate::log::write("puffco: never connected, so not kept"); wrong.push(a); crate::peak::unpick(&sh, was, &n, &w); } break; } }; wrong.retain(|x| *x != a);
            let end = crate::peak::sift(&sh, &rx, Duration::ZERO); let began = Instant::now(); let end = match end { Err(()) => End::Closing, Ok(Some(d)) => End::Asked(d), Ok(None) => visit(&sh, &mut k, &rx) }; drop(k);
            match end {
                End::Closing => return,
                End::Asked(Do::Pick(x, y)) => { { let mut l = sh.live.lock().unwrap(); l.peak.anew(); l.peak.stop = None; l.peak.hot_at = None; } a = number(&x); n = y; again = 0; }
                End::Asked(d) => { next = Some(d); break; }
                End::Lost(w) => { crate::log::write(&format!("puffco: lost, {w}")); if began.elapsed() > Duration::from_secs(60) { again = 0; } again += 1; if again > 3 { set(&sh, "error", format!("Lost your Peak: {w}. Press Connect to try again.")); break; }
                    { let mut l = sh.live.lock().unwrap(); l.peak.back = l.peak.whole; } set(&sh, "connecting", "Signal lost, trying again");
                    match crate::peak::sift(&sh, &rx, Duration::from_secs(2)) { Err(()) => return, Ok(Some(Do::Pick(x, y))) => { { let mut l = sh.live.lock().unwrap(); l.peak.anew(); l.peak.stop = None; l.peak.hot_at = None; } a = number(&x); n = y; again = 0; } Ok(Some(d)) => { next = Some(d); break; } Ok(None) => {} } }
            }
        }
    }
}
