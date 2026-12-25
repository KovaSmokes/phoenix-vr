//! Finds and listens to any standard Bluetooth heart rate sensor.
use crate::engine::Shared;
use crate::live::{parse_hr, Found};
use std::collections::HashMap;
use std::sync::mpsc::{Receiver, RecvTimeoutError};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use windows::core::{Ref, GUID};
use windows::Devices::Bluetooth::Advertisement::*;
use windows::Devices::Bluetooth::GenericAttributeProfile::*;
use windows::Devices::Bluetooth::*;
use windows::Devices::Enumeration::*;
use windows::Devices::Radios::RadioState;
use windows::Foundation::TypedEventHandler;
use windows::Storage::Streams::{DataReader, IBuffer};
pub enum Cmd { Scan, StopScan, Connect(String, String), Forget }
const fn sig(n: u32) -> GUID { GUID::from_values(n, 0, 0x1000, [0x80, 0, 0, 0x80, 0x5f, 0x9b, 0x34, 0xfb]) }
const HEART: GUID = sig(0x180d);
const MEASURE: GUID = sig(0x2a37);
const BATTERY: GUID = sig(0x180f);
const LEVEL: GUID = sig(0x2a19);
pub fn mac(a: u64) -> String { (0..6).rev().map(|i| format!("{:02X}", (a >> (i * 8)) & 255)).collect::<Vec<_>>().join(":") }
pub fn bytes(b: &IBuffer) -> windows::core::Result<Vec<u8>> { let r = DataReader::FromBuffer(b)?; let mut v = vec![0; r.UnconsumedBufferLength()? as usize]; r.ReadBytes(&mut v)?; Ok(v) }
struct Link { device: BluetoothLEDevice, service: GattDeviceService, ch: GattCharacteristic, token: i64 }
impl Drop for Link {
    fn drop(&mut self) {
        let _ = self.ch.RemoveValueChanged(self.token);
        let _ = self.ch.WriteClientCharacteristicConfigurationDescriptorAsync(GattClientCharacteristicConfigurationDescriptorValue::None).and_then(|o| o.get());
        let _ = self.service.Close();
        let _ = self.device.Close();
    }
}
type Kinds = Arc<Mutex<HashMap<u64, BluetoothAddressType>>>;
struct Scan { w: BluetoothLEAdvertisementWatcher }
impl Drop for Scan { fn drop(&mut self) { let _ = self.w.Stop(); } }
impl Scan {
    fn start(sh: &Shared, kinds: &Kinds) -> windows::core::Result<Scan> {
        let w = BluetoothLEAdvertisementWatcher::new()?;
        w.SetScanningMode(BluetoothLEScanningMode::Active)?;
        let (sh, kinds) = (sh.clone(), kinds.clone());
        w.Received(&TypedEventHandler::new(move |_, a: Ref<'_, BluetoothLEAdvertisementReceivedEventArgs>| {
            let Some(a) = a.as_ref() else { return Ok(()) };
            let (addr, ad) = (a.BluetoothAddress()?, a.Advertisement()?);
            let name = ad.LocalName()?.to_string();
            let uuids = ad.ServiceUuids()?;
            let hr = (0..uuids.Size()?).any(|i| uuids.GetAt(i).map(|u| u == HEART).unwrap_or(false));
            kinds.lock().unwrap().insert(addr, a.BluetoothAddressType()?);
            let id = mac(addr);
            let mut l = sh.live.lock().unwrap();
            let f = &mut l.hr.found;
            if let Some(x) = f.iter_mut().find(|x| x.address == id) {
                if !name.is_empty() { x.name = name; }
                x.hr |= hr; x.signal = a.RawSignalStrengthInDBm()?; x.seen = Instant::now();
            } else if hr || !name.is_empty() {
                f.push(Found { address: id, name, hr, signal: a.RawSignalStrengthInDBm()?, seen: Instant::now() });
            }
            Ok(())
        }))?;
        w.Start()?;
        Ok(Scan { w })
    }
}
/// Plain words for why Bluetooth can't be used, if it can't.
pub fn bluetooth_problem() -> Option<String> {
    let a = match BluetoothAdapter::GetDefaultAsync().and_then(|o| o.get()) { Ok(a) => a, Err(_) => return Some("This PC has no Bluetooth. A USB Bluetooth adapter will fix that.".into()) };
    if !a.IsLowEnergySupported().unwrap_or(false) { return Some("This PC's Bluetooth is too old for this. It needs Bluetooth 4 or newer.".into()); }
    match a.GetRadioAsync().and_then(|o| o.get()).and_then(|r| r.State()) { Ok(RadioState::On) | Err(_) => None, Ok(_) => Some("Bluetooth is off. Turn it on in Windows settings.".into()) }
}
pub fn pair(d: &BluetoothLEDevice) -> windows::core::Result<bool> {
    let p = d.DeviceInformation()?.Pairing()?;
    if p.IsPaired()? { return Ok(true); }
    let c = p.Custom()?;
    let t = c.PairingRequested(&TypedEventHandler::new(|_, a: Ref<'_, DevicePairingRequestedEventArgs>| { if let Some(a) = a.as_ref() { a.Accept()?; } Ok(()) }))?;
    let r = c.PairAsync(DevicePairingKinds::ConfirmOnly)?.get()?.Status()?;
    let _ = c.RemovePairingRequested(t);
    crate::log::write(&format!("pairing result {}", r.0));
    Ok(r == DevicePairingResultStatus::Paired || r == DevicePairingResultStatus::AlreadyPaired)
}
fn connect(sh: &Shared, addr: u64, kind: Option<BluetoothAddressType>) -> Result<Link, String> {
    let e = |w: &'static str| move |x: windows::core::Error| format!("{w} ({:08X})", x.code().0);
    let device = match kind { Some(k) => BluetoothLEDevice::FromBluetoothAddressWithBluetoothAddressTypeAsync(addr, k), None => BluetoothLEDevice::FromBluetoothAddressAsync(addr) }.and_then(|o| o.get()).map_err(e("could not reach it"))?;
    let mut last = String::new();
    for attempt in 0..3 {
        match open(sh, &device) {
            Ok((service, ch, token)) => return Ok(Link { device, service, ch, token }),
            Err((why, locked)) => {
                crate::log::write(&format!("connect try {attempt}: {why}"));
                last = why;
                if locked { match pair(&device) { Ok(true) => {} _ => { last = "it refused to pair. Check your phone or watch for a prompt".into(); } } }
                std::thread::sleep(Duration::from_millis(800));
            }
        }
    }
    let _ = device.Close();
    Err(last)
}
type Opened = (GattDeviceService, GattCharacteristic, i64);
fn open(sh: &Shared, d: &BluetoothLEDevice) -> Result<Opened, (String, bool)> {
    let er = |w: &'static str| move |x: windows::core::Error| (format!("{w} ({:08X})", x.code().0), x.code().0 as u32 == 0x80070005 || (x.code().0 as u32) & 0xFFFF0000 == 0x80650000);
    let sv = d.GetGattServicesForUuidWithCacheModeAsync(HEART, BluetoothCacheMode::Uncached).and_then(|o| o.get()).map_err(er("could not read it"))?;
    let st = sv.Status().map_err(er("could not read it"))?;
    if st != GattCommunicationStatus::Success { return Err((if st == GattCommunicationStatus::Unreachable { "it is out of range or busy with another app".into() } else { "it blocked access".into() }, st == GattCommunicationStatus::AccessDenied)); }
    let list = sv.Services().map_err(er("could not read it"))?;
    if list.Size().unwrap_or(0) == 0 { return Err(("it is not sharing heart rate. Turn on heart rate sharing first".into(), false)); }
    let service = list.GetAt(0).map_err(er("could not read it"))?;
    let r = (|| {
        let cs = service.GetCharacteristicsForUuidWithCacheModeAsync(MEASURE, BluetoothCacheMode::Uncached).and_then(|o| o.get()).map_err(er("could not read heart rate"))?;
        let st = cs.Status().map_err(er("could not read heart rate"))?;
        let list = cs.Characteristics().map_err(er("could not read heart rate"))?;
        if st != GattCommunicationStatus::Success || list.Size().unwrap_or(0) == 0 { return Err(("it did not offer a heart rate reading".to_string(), st != GattCommunicationStatus::Success)); }
        let ch = list.GetAt(0).map_err(er("could not read heart rate"))?;
        let s2 = sh.clone();
        let token = ch.ValueChanged(&TypedEventHandler::new(move |_, a: Ref<'_, GattValueChangedEventArgs>| {
            if let Some(a) = a.as_ref() { if let Some(b) = parse_hr(&bytes(&a.CharacteristicValue()?)?) { s2.live.lock().unwrap().hr.push(b, Instant::now(), crate::win::day()); } }
            Ok(())
        })).map_err(er("could not listen"))?;
        let st = ch.WriteClientCharacteristicConfigurationDescriptorAsync(GattClientCharacteristicConfigurationDescriptorValue::Notify).and_then(|o| o.get()).map_err(er("could not start readings"));
        match st { Ok(GattCommunicationStatus::Success) => Ok((ch, token)), Ok(_) => { let _ = ch.RemoveValueChanged(token); Err(("it would not start sending".to_string(), true)) } Err(x) => { let _ = ch.RemoveValueChanged(token); Err(x) } }
    })();
    match r { Ok((ch, token)) => Ok((service, ch, token)), Err(x) => { let _ = service.Close(); Err(x) } }
}
fn battery(d: &BluetoothLEDevice) -> windows::core::Result<u8> {
    let s = d.GetGattServicesForUuidAsync(BATTERY)?.get()?.Services()?.GetAt(0)?;
    let c = s.GetCharacteristicsForUuidAsync(LEVEL)?.get()?.Characteristics()?.GetAt(0)?;
    let v = bytes(&c.ReadValueAsync()?.get()?.Value()?)?;
    let _ = s.Close();
    Ok(v.first().copied().unwrap_or(0))
}
pub fn run(sh: Shared, rx: Receiver<Cmd>) {
    unsafe { let _ = windows::Win32::System::Com::CoInitializeEx(None, windows::Win32::System::Com::COINIT_MULTITHREADED); }
    let kinds: Kinds = Default::default();
    let (mut scan, mut link): (Option<Scan>, Option<Link>) = (None, None);
    let (mut user_scan, mut linked_at, mut next_try) = (None::<Instant>, Instant::now(), Instant::now());
    let set = |s: &str, m: String| { let mut l = sh.live.lock().unwrap(); if l.hr.state != s || l.hr.msg != m { crate::log::write(&format!("heart rate: {s} {m}")); } l.hr.state = s.into(); l.hr.msg = m; };
    let mut want: Option<(String, String)> = { let s = sh.settings.lock().unwrap(); if s.heart.address.is_empty() { None } else { Some((s.heart.address.clone(), s.heart.name.clone())) } };
    loop {
        let mut go: Option<(String, String)> = None;
        match rx.recv_timeout(Duration::from_millis(700)) {
            Ok(Cmd::Scan) => {
                link = None; scan = None; want = None;
                sh.live.lock().unwrap().hr.found.clear();
                if let Some(p) = bluetooth_problem() { set("error", p); continue; }
                match Scan::start(&sh, &kinds) { Ok(s) => { scan = Some(s); user_scan = Some(Instant::now()); set("scanning", String::new()); } Err(e) => set("error", format!("Could not search: {}", e.message())) }
            }
            Ok(Cmd::StopScan) => { scan = None; user_scan = None; set("off", String::new()); }
            Ok(Cmd::Connect(a, n)) => { go = Some((a, n)); }
            Ok(Cmd::Forget) => { link = None; scan = None; want = None; user_scan = None; { let mut l = sh.live.lock().unwrap(); let d = std::mem::take(&mut l.hr.days); l.hr = Default::default(); l.hr.days = d; } set("off", String::new()); }
            Err(RecvTimeoutError::Timeout) => {}
            Err(RecvTimeoutError::Disconnected) => return,
        }
        if user_scan.map(|t| t.elapsed() > Duration::from_secs(120)).unwrap_or(false) { scan = None; user_scan = None; set("off", String::new()); }
        // Lost: Windows says so, or nothing has arrived for a while.
        if let Some(k) = &link {
            let gone = k.device.ConnectionStatus().map(|s| s == BluetoothConnectionStatus::Disconnected).unwrap_or(true);
            let quiet = sh.live.lock().unwrap().hr.samples.back().map(|s| s.0.max(linked_at)).unwrap_or(linked_at).elapsed() > Duration::from_secs(25);
            if gone || quiet { link = None; set("lost", "Signal lost, trying again".into()); next_try = Instant::now() + Duration::from_secs(2); }
        }
        // A saved device: listen for it and connect when it shows up.
        if go.is_none() && link.is_none() && user_scan.is_none() {
            if let Some((a, n)) = &want {
                if Instant::now() >= next_try {
                    if scan.is_none() {
                        if let Some(p) = bluetooth_problem() { set("error", p); next_try = Instant::now() + Duration::from_secs(15); continue; }
                        sh.live.lock().unwrap().hr.found.clear();
                        scan = Scan::start(&sh, &kinds).ok();
                        let was = sh.live.lock().unwrap().hr.state.clone();
                        if was != "lost" { set("waiting", format!("Waiting for {}", if n.is_empty() { "your device" } else { n })); }
                    }
                    // Phones and some bands change address, so the name counts too.
                    go = sh.live.lock().unwrap().hr.found.iter().find(|f| f.address == *a || (f.hr && !n.is_empty() && f.name == *n)).map(|f| (f.address.clone(), n.clone()));
                }
            }
        }
        if let Some((a, n)) = go {
            scan = None; user_scan = None; link = None;
            let addr = u64::from_str_radix(&a.replace(':', ""), 16).unwrap_or(0);
            let shown = if n.is_empty() { a.clone() } else { n.clone() };
            set("connecting", format!("Connecting to {shown}"));
            let k = kinds.lock().unwrap().get(&addr).copied();
            match connect(&sh, addr, k) {
                Ok(l) => {
                    let b = battery(&l.device).ok().filter(|b| (1..=100).contains(b));
                    sh.live.lock().unwrap().hr.battery = b;
                    link = Some(l); linked_at = Instant::now(); want = Some((a.clone(), n.clone()));
                    set("connected", shown);
                    sh.remember_heart(&a, &n);
                }
                Err(e) => { set("lost", format!("Could not connect to {shown}: {e}")); next_try = Instant::now() + Duration::from_secs(8); }
            }
        }
    }
}
