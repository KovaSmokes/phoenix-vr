package com.kovasmokes.phoenixvr;

import android.bluetooth.BluetoothAdapter;
import android.bluetooth.BluetoothDevice;
import android.bluetooth.BluetoothGatt;
import android.bluetooth.BluetoothGattCallback;
import android.bluetooth.BluetoothGattCharacteristic;
import android.bluetooth.BluetoothGattDescriptor;
import android.bluetooth.BluetoothGattService;
import android.bluetooth.BluetoothManager;
import android.bluetooth.BluetoothProfile;
import android.bluetooth.le.BluetoothLeScanner;
import android.bluetooth.le.ScanCallback;
import android.bluetooth.le.ScanRecord;
import android.bluetooth.le.ScanResult;
import android.bluetooth.le.ScanSettings;
import android.content.BroadcastReceiver;
import android.content.Context;
import android.content.Intent;
import android.content.IntentFilter;
import android.content.SharedPreferences;
import android.location.LocationManager;
import android.os.Build;
import android.os.Handler;
import android.os.Looper;
import android.os.ParcelUuid;
import android.os.SystemClock;
import java.util.HashMap;
import java.util.Map;
import java.util.UUID;
import org.json.JSONArray;
import org.json.JSONObject;

/** Finds and listens to any standard Bluetooth heart rate sensor. Everything here runs on the main thread. */
class Heart {
    private static UUID id(String s) { return UUID.fromString("0000" + s + "-0000-1000-8000-00805f9b34fb"); }
    private static final UUID HEART = id("180d"), MEASURE = id("2a37"), BATTERY = id("180f"), LEVEL = id("2a19"), NOTIFY = id("2902");
    private final Context c;
    private final Handler h = new Handler(Looper.getMainLooper());
    private final Map<String, Long> seen = new HashMap<String, Long>();
    private BluetoothGatt link;
    private BluetoothLeScanner scanner;
    private ScanCallback scanning;
    private String address = "", name = "";
    private boolean seeking;
    private int fails;
    private long lastBeat;
    // Pairing. Only choosing a device in the app may start one: reconnecting on its own must never bring up the headset's pairing window.
    private final Map<String, BluetoothDevice> near = new HashMap<String, BluetoothDevice>();
    private final SharedPreferences memory;
    private BluetoothDevice device;
    private boolean mayPair, held, bonding, sharing, readingBattery, forBattery;
    private long bondingSince;

    Heart(Context c) {
        this.c = c;
        memory = c.getSharedPreferences("heart", Context.MODE_PRIVATE);
        c.registerReceiver(bonds, new IntentFilter(BluetoothDevice.ACTION_BOND_STATE_CHANGED));
    }

    private String key(String what) { return what + ":" + (name.isEmpty() ? address : name); }
    private void keep(String what) { memory.edit().putBoolean(key(what), true).apply(); }
    private boolean kept(String what) { return memory.getBoolean(key(what), false); }
    private static boolean paired(BluetoothDevice d) { return d.getBondState() == BluetoothDevice.BOND_BONDED; }
    private static String end(BluetoothDevice d) { String a = d.getAddress(); return a.substring(Math.max(0, a.length() - 5)); }

    /** The device to connect to. Some sensors change address, so the headset's own list of paired devices decides when reconnecting. */
    private BluetoothDevice pick(String a) {
        BluetoothDevice d = near.get(a);
        if (d == null) d = adapter().getRemoteDevice(a);
        if (paired(d) || mayPair || name.isEmpty()) return d;
        BluetoothDevice same = null;
        int n = 0;
        for (BluetoothDevice b : adapter().getBondedDevices()) if (name.equals(b.getName())) { same = b; n++; }
        return n == 1 ? same : d;
    }

    private void hold() {
        String m = shown() + (device != null && paired(device) ? " has forgotten this headset. Remove it in the headset's Bluetooth settings, then press Find another device and pick it" : " wants to pair again. Press Find another device and pick it when you are ready");
        if (!held) EngineService.note("waiting: " + shown() + " needs pairing, so not connecting by itself");
        held = true;
        say("error", m, false);
        again(15000);
    }

    private final BroadcastReceiver bonds = new BroadcastReceiver() { @Override public void onReceive(Context x, Intent i) {
        BluetoothDevice d = i.getParcelableExtra(BluetoothDevice.EXTRA_DEVICE);
        if (d == null || device == null || !d.getAddress().equals(device.getAddress())) return;
        int now = i.getIntExtra(BluetoothDevice.EXTRA_BOND_STATE, BluetoothDevice.BOND_NONE);
        EngineService.note("pairing " + (now == BluetoothDevice.BOND_BONDED ? "done" : now == BluetoothDevice.BOND_BONDING ? "started" : "ended") + " with ..." + end(d) + " (reason " + i.getIntExtra("android.bluetooth.device.extra.REASON", -1) + ", chosen " + mayPair + ", sharing " + sharing + ", battery " + readingBattery + ")");
        if (now == BluetoothDevice.BOND_BONDING) {
            bonding = true;
            bondingSince = SystemClock.elapsedRealtime();
            // Some sensors share heart rate freely but want pairing for the battery level. Not worth asking for twice.
            forBattery = readingBattery;
            if (forBattery) keep("nobattery");
            else if (!sharing) say("connecting", "Say yes to pair with " + shown(), false);
        } else if (now == BluetoothDevice.BOND_BONDED) {
            bonding = false; held = false; mayPair = false;
            if (!forBattery) keep("pairs");
            lastBeat = SystemClock.elapsedRealtime();
            final BluetoothGatt g = link;
            if (g == null) again(1000);
            else if (!sharing) post(g, new Runnable() { public void run() { if (!sharing) listen(g); } }, 1500);
        } else {
            boolean was = bonding;
            bonding = false;
            if (was && !sharing) refused();
        }
    } };

    /** Pairing did not work. Wait for the person instead of asking again and again. */
    private void refused() { mayPair = false; keep("pairs"); drop(); if (!address.isEmpty()) hold(); }

    private void say(String state, String msg, boolean fresh) {
        try { EngineService.send(new JSONObject().put("cmd", "q_heart").put("state", state).put("msg", msg).put("fresh", fresh)); } catch (Exception e) { EngineService.note("heart " + e); }
    }

    private BluetoothAdapter adapter() { BluetoothManager m = (BluetoothManager) c.getSystemService(Context.BLUETOOTH_SERVICE); return m == null ? null : m.getAdapter(); }

    /** Plain words for why Bluetooth can't be used, or null when it can. */
    String problem(boolean search) {
        BluetoothAdapter a = adapter();
        if (a == null) return "This headset does not let apps use Bluetooth.";
        if (!a.isEnabled()) return "Bluetooth is off. Turn it on in the headset settings.";
        if (search) {
            if (!MainActivity.allowed(c)) return "Phoenix VR needs the location permission to look for Bluetooth devices. If Android does not ask, allow it in the headset settings. Your location is never used.";
            if (dark()) EngineService.note("location is off, so a search may find nothing");
        }
        return null;
    }

    /** Whether location is switched off for the whole headset. */
    boolean dark() {
        LocationManager l = (LocationManager) c.getSystemService(Context.LOCATION_SERVICE);
        if (l == null) return false;
        // Newer than the kit this is compiled with.
        if (Build.VERSION.SDK_INT >= 28) try { return !(Boolean) LocationManager.class.getMethod("isLocationEnabled").invoke(l); } catch (Exception e) { EngineService.note("location check " + e); }
        try { return !l.isProviderEnabled(LocationManager.GPS_PROVIDER) && !l.isProviderEnabled(LocationManager.NETWORK_PROVIDER); } catch (Exception e) { EngineService.note("location check " + e); return false; }
    }

    void scan() {
        drop();
        address = ""; name = ""; held = false;
        look(false);
    }

    private void look(boolean forSaved) {
        halt();
        String p = problem(true);
        if (p != null) { say(forSaved ? "lost" : "error", p, false); return; }
        seeking = forSaved;
        seen.clear();
        scanner = adapter().getBluetoothLeScanner();
        if (scanner == null) { say("error", "Bluetooth is not ready. Try again in a moment.", false); return; }
        scanning = new ScanCallback() {
            @Override public void onScanResult(int t, final ScanResult r) { h.post(new Runnable() { public void run() { found(r); } }); }
            @Override public void onScanFailed(final int code) { h.post(new Runnable() { public void run() { say("error", "Could not search (code " + code + ").", false); } }); }
        };
        try { scanner.startScan(null, new ScanSettings.Builder().setScanMode(ScanSettings.SCAN_MODE_LOW_LATENCY).build(), scanning); }
        catch (Exception e) { say("error", "Could not search: " + e.getMessage(), false); scanning = null; return; }
        if (!forSaved) say("scanning", "", true);
        h.postDelayed(stopLater, forSaved ? 20000 : 120000);
    }

    private final Runnable stopLater = new Runnable() { public void run() { boolean s = seeking; stopScan(!s); if (s && link == null) again(15000); } };

    private void halt() {
        h.removeCallbacks(stopLater);
        if (scanner != null && scanning != null) try { scanner.stopScan(scanning); } catch (Exception e) { EngineService.note("stop scan " + e); }
        scanning = null;
    }

    void stopScan(boolean tell) { boolean was = scanning != null; halt(); if (tell && was) say("off", "", false); }

    private void found(ScanResult r) {
        if (scanning == null) return;
        near.put(r.getDevice().getAddress(), r.getDevice());
        ScanRecord rec = r.getScanRecord();
        String a = r.getDevice().getAddress(), n = rec == null || rec.getDeviceName() == null ? "" : rec.getDeviceName();
        boolean hr = rec != null && rec.getServiceUuids() != null && rec.getServiceUuids().contains(new ParcelUuid(HEART));
        if (seeking) {
            // Phones and some bands change address, so the name counts too.
            if (a.equals(address) || (hr && !name.isEmpty() && n.equals(name))) { halt(); open(a); }
            return;
        }
        if (!hr && n.isEmpty()) return;
        Long t = seen.get(a);
        long now = SystemClock.elapsedRealtime();
        if (t != null && now - t < 1000) return;
        seen.put(a, now);
        try { EngineService.send(new JSONObject().put("cmd", "q_found").put("address", a).put("name", n).put("hr", hr).put("signal", r.getRssi())); } catch (Exception e) { EngineService.note("found " + e); }
    }

    /** auto: the saved device, when the app starts. Otherwise the person just chose it. */
    void connect(String a, String n, boolean auto) {
        halt(); drop();
        address = a; name = n; fails = 0; mayPair = !auto; held = false; bonding = false;
        String p = problem(false);
        if (p != null) { say("error", p, false); again(15000); return; }
        open(a);
    }

    private String shown() { return name.isEmpty() ? address : name; }

    private void open(String a) {
        device = pick(a);
        boolean ok = paired(device);
        if (ok && !kept("nobattery")) keep("pairs");
        if (!mayPair && (ok ? held : held || kept("pairs"))) { hold(); return; }
        sharing = false; readingBattery = false; forBattery = false; bonding = false;
        EngineService.note("connecting to ..." + end(device) + (ok ? ", paired" : ", not paired"));
        say("connecting", "Connecting to " + shown(), false);
        lastBeat = SystemClock.elapsedRealtime();
        try { link = device.connectGatt(c, false, events, BluetoothDevice.TRANSPORT_LE); }
        catch (Exception e) { EngineService.note("connect " + e); }
        h.removeCallbacks(watch);
        h.postDelayed(watch, 5000);
        if (link == null) lost("could not reach it");
    }

    /** Lost when nothing has arrived for a while. */
    private final Runnable watch = new Runnable() { public void run() {
        if (link == null) return;
        // The pairing window is open: give the person time to answer.
        if (bonding && SystemClock.elapsedRealtime() - bondingSince < 60000) lastBeat = SystemClock.elapsedRealtime();
        if (SystemClock.elapsedRealtime() - lastBeat > 25000) lost("no readings are coming in");
        else h.postDelayed(this, 5000);
    } };

    private void lost(String why) {
        drop();
        if (address.isEmpty()) return;
        fails++;
        say("lost", (fails > 1 ? "Could not connect to " + shown() + ": " + why : "Signal lost, trying again"), false);
        again(fails > 3 ? 15000 : 3000);
    }

    private void again(long ms) { h.removeCallbacks(retry); h.postDelayed(retry, ms); }

    private final Runnable retry = new Runnable() { public void run() {
        if (address.isEmpty() || link != null || scanning != null) return;
        if (fails > 1 && fails % 2 == 0 && MainActivity.allowed(c)) look(true);
        else if (problem(false) == null) open(address);
        else again(15000);
    } };

    private void drop() {
        h.removeCallbacks(watch); h.removeCallbacks(retry);
        if (link != null) { try { link.disconnect(); link.close(); } catch (Exception e) { EngineService.note("drop " + e); } }
        link = null;
    }

    void forget() { halt(); drop(); address = ""; name = ""; device = null; held = false; mayPair = false; }
    void stop() { forget(); try { c.unregisterReceiver(bonds); } catch (Exception e) { EngineService.note("stop " + e); } h.removeCallbacksAndMessages(null); }

    private void listen(BluetoothGatt g) {
        BluetoothGattService s = g.getService(HEART);
        BluetoothGattCharacteristic m = s == null ? null : s.getCharacteristic(MEASURE);
        if (m == null) { lost("it is not sharing heart rate. Turn on heart rate sharing first"); return; }
        g.setCharacteristicNotification(m, true);
        BluetoothGattDescriptor d = m.getDescriptor(NOTIFY);
        if (d == null) { lost("it would not start sending"); return; }
        d.setValue(BluetoothGattDescriptor.ENABLE_NOTIFICATION_VALUE);
        if (!g.writeDescriptor(d)) lost("it would not start sending");
    }

    private void post(final BluetoothGatt g, final Runnable r, long ms) { h.postDelayed(new Runnable() { public void run() { if (g == link) r.run(); } }, ms); }

    private final BluetoothGattCallback events = new BluetoothGattCallback() {
        @Override public void onConnectionStateChange(final BluetoothGatt g, final int status, final int state) {
            post(g, new Runnable() { public void run() {
                if (state == BluetoothProfile.STATE_CONNECTED) post(g, new Runnable() { public void run() { if (!g.discoverServices()) lost("could not read it"); } }, 400);
                else if (state == BluetoothProfile.STATE_DISCONNECTED && bonding && !sharing) refused();
                else if (state == BluetoothProfile.STATE_DISCONNECTED) lost("it is out of range or busy with another app (" + status + ")");
            } }, 0);
        }
        @Override public void onServicesDiscovered(final BluetoothGatt g, final int status) { post(g, new Runnable() { public void run() { if (status == BluetoothGatt.GATT_SUCCESS) listen(g); else lost("could not read it (" + status + ")"); } }, 0); }
        @Override public void onDescriptorWrite(final BluetoothGatt g, BluetoothGattDescriptor d, final int status) {
            post(g, new Runnable() { public void run() {
                if (status == BluetoothGatt.GATT_SUCCESS) {
                    if (sharing) return;
                    fails = 0; sharing = true; mayPair = false;
                    try { EngineService.send(new JSONObject().put("cmd", "q_heart").put("state", "connected").put("msg", shown()).put("address", address).put("name", name)); } catch (Exception e) { EngineService.note("connected " + e); }
                    BluetoothGattService s = g.getService(BATTERY);
                    BluetoothGattCharacteristic l = s == null ? null : s.getCharacteristic(LEVEL);
                    if (l != null && (paired(g.getDevice()) || !kept("nobattery"))) readingBattery = g.readCharacteristic(l);
                } else if (bonding) {
                    // The headset is already asking. The answer arrives in bonds.
                    lastBeat = SystemClock.elapsedRealtime();
                } else if (status == 5 || status == 15 || status == 137) {
                    // It only shares after pairing. Ask once, and only when the person just chose it.
                    keep("pairs");
                    if (paired(g.getDevice()) && fails < 1) lost("it would not start sending (" + status + ")");
                    else if (mayPair && !paired(g.getDevice())) { mayPair = false; if (!g.getDevice().createBond()) refused(); }
                    else refused();
                } else lost("it would not start sending (" + status + ")");
            } }, 0);
        }
        @Override public void onCharacteristicRead(BluetoothGatt g, BluetoothGattCharacteristic ch, int status) {
            readingBattery = false;
            byte[] v = ch.getValue();
            if (status == BluetoothGatt.GATT_SUCCESS && LEVEL.equals(ch.getUuid()) && v != null && v.length > 0) try { EngineService.send(new JSONObject().put("cmd", "q_heart").put("state", "connected").put("msg", shown()).put("battery", v[0] & 255)); } catch (Exception e) { EngineService.note("battery " + e); }
        }
        @Override public void onCharacteristicChanged(BluetoothGatt g, BluetoothGattCharacteristic ch) {
            byte[] v = ch.getValue();
            if (v == null || !MEASURE.equals(ch.getUuid())) return;
            lastBeat = SystemClock.elapsedRealtime();
            JSONArray a = new JSONArray();
            for (byte b : v) a.put(b & 255);
            try { EngineService.send(new JSONObject().put("cmd", "q_beat").put("bytes", a)); } catch (Exception e) { EngineService.note("beat " + e); }
        }
    };
}
