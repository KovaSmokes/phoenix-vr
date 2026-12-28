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
import android.os.Handler;
import android.os.Looper;
import android.os.ParcelUuid;
import android.os.SystemClock;
import java.util.ArrayDeque;
import java.util.HashMap;
import java.util.Map;
import java.util.UUID;
import org.json.JSONObject;

/**
 * The Bluetooth part of a Puffco: finds it, pairs, connects and carries messages. What they mean and when to try again is
 * decided by the engine (puffq.rs). Everything here runs on the main thread, and every connection has a number.
 */
class Puffco {
    private static final UUID SERVICE = UUID.fromString("e276967f-ea8a-478a-a92e-d78f5dd15dd5"), OLD = UUID.fromString("06caf9c0-74d3-454f-9be9-e30cd999c17a"),
        VERSION = UUID.fromString("05434bca-cc7f-4ef6-bbb3-b1c520b9800c"), ASK = UUID.fromString("60133d5c-5727-4f2c-9697-d842c5292a3c"), REPLY = UUID.fromString("8dc5ec05-8f7d-45ad-99db-3fbde65dbd9c"),
        NOTIFY = UUID.fromString("00002902-0000-1000-8000-00805f9b34fb");
    private static final String OFF = "Bluetooth is off. Turn it on in the headset settings.";
    private final Context c;
    private final Handler h = new Handler(Looper.getMainLooper());
    private final Map<String, BluetoothDevice> near = new HashMap<String, BluetoothDevice>();
    private final Map<String, Long> seen = new HashMap<String, Long>();
    private final ArrayDeque<byte[]> waiting = new ArrayDeque<byte[]>();
    private final ArrayDeque<Long> begun = new ArrayDeque<Long>();
    private BluetoothLeScanner scanner;
    private ScanCallback scanning;
    private BluetoothGatt link;
    private BluetoothDevice device;
    private BluetoothGattCharacteristic ask;
    private long number;
    private int size, tries;
    private boolean pairing, ready, agreeing;

    Puffco(Context c) {
        this.c = c;
        IntentFilter f = new IntentFilter(BluetoothDevice.ACTION_BOND_STATE_CHANGED);
        f.addAction(BluetoothAdapter.ACTION_STATE_CHANGED);
        c.registerReceiver(bonds, f);
    }

    private BluetoothAdapter adapter() { BluetoothManager m = (BluetoothManager) c.getSystemService(Context.BLUETOOTH_SERVICE); return m == null ? null : m.getAdapter(); }

    private static JSONObject word(String what) throws Exception { return new JSONObject().put("cmd", "q_puff").put("what", what); }
    static void trouble(String msg) { try { EngineService.send(word("trouble").put("msg", msg)); } catch (Exception e) { EngineService.note("puffco " + e); } }
    private void say(String what, String kind, String msg) { try { EngineService.send(word(what).put("n", number).put("kind", kind).put("msg", msg).put("size", size)); } catch (Exception e) { EngineService.note("puffco " + e); } }
    /** The end of this try. Nothing more is said about it. */
    private void bad(String kind, String msg) { say("bad", kind, msg); drop(); }
    private void gone() { say("gone", "", ""); drop(); }

    void scan(String problem) {
        quiet();
        if (problem != null) { trouble(problem); return; }
        // After five searches in half a minute Android finds nothing and does not say so. The heart rate search counts too.
        long now = SystemClock.elapsedRealtime();
        while (!begun.isEmpty() && now - begun.peek() > 31000) begun.poll();
        if (begun.size() < 4) search.run(); else h.postDelayed(search, 31000 - (now - begun.peek()));
    }

    private final Runnable search = new Runnable() { public void run() {
        seen.clear();
        BluetoothAdapter a = adapter();
        scanner = a == null ? null : a.getBluetoothLeScanner();
        if (scanner == null) { trouble("Bluetooth is not ready. Try again in a moment."); return; }
        begun.add(SystemClock.elapsedRealtime());
        if (begun.size() > 4) begun.poll();
        scanning = new ScanCallback() {
            @Override public void onScanResult(int t, final ScanResult r) { h.post(new Runnable() { public void run() { found(r); } }); }
            @Override public void onScanFailed(final int code) { final ScanCallback me = this; h.post(new Runnable() { public void run() { if (scanning != me) return; quiet(); trouble("Could not search (code " + code + "). Turn Bluetooth off and on in the headset settings, then try again."); } }); }
        };
        try { scanner.startScan(null, new ScanSettings.Builder().setScanMode(ScanSettings.SCAN_MODE_LOW_LATENCY).build(), scanning); }
        catch (Exception e) { scanning = null; trouble("Could not search: " + e.getMessage()); }
    } };

    void quiet() {
        h.removeCallbacks(search);
        if (scanner != null && scanning != null) try { scanner.stopScan(scanning); } catch (Exception e) { EngineService.note("puffco stop scan " + e); }
        scanning = null;
    }

    private void found(ScanResult r) {
        if (scanning == null) return;
        ScanRecord rec = r.getScanRecord();
        String a = r.getDevice().getAddress(), n = rec == null || rec.getDeviceName() == null ? "" : rec.getDeviceName();
        near.put(a, r.getDevice());
        boolean ours = rec != null && rec.getServiceUuids() != null && (rec.getServiceUuids().contains(new ParcelUuid(SERVICE)) || rec.getServiceUuids().contains(new ParcelUuid(OLD)));
        // The name and the rest can come apart, so a name always goes through.
        String k = a + (n.isEmpty() ? "" : "+") + ours;
        Long t = seen.get(k);
        long now = SystemClock.elapsedRealtime();
        if (t != null && now - t < 1000) return;
        seen.put(k, now);
        try { EngineService.send(word("found").put("address", a).put("name", n).put("ours", ours).put("signal", r.getRssi())); } catch (Exception e) { EngineService.note("puffco found " + e); }
    }

    void open(long n, String address) {
        quiet(); drop();
        number = n; size = 23;
        BluetoothAdapter a = adapter();
        if (a == null || !a.isEnabled()) { bad("final", a == null ? "This headset does not let apps use Bluetooth." : OFF); return; }
        try {
            device = near.get(address);
            if (device == null) device = a.getRemoteDevice(address);
            link = device.connectGatt(c, false, new Talk(n), BluetoothDevice.TRANSPORT_LE);
        } catch (Exception e) { EngineService.note("puffco connect " + e); }
        if (link == null) { bad("again", "could not reach it"); return; }
        h.postDelayed(late, 20000);
    }

    private final Runnable late = new Runnable() { public void run() { if (link == null || ready) return; if (pairing) bad("pair", "nobody said yes in time"); else bad("again", "it is out of range, asleep, or busy with another app"); } };

    /** The person gets a while to say yes, and it ends before the engine stops waiting (60 seconds). */
    private void asking() { pairing = true; h.removeCallbacks(late); h.postDelayed(late, 55000); say("bad", "pairing", ""); }

    void close(long n) { if (n == number) drop(); }

    private void drop() {
        h.removeCallbacks(late); h.removeCallbacks(pump);
        waiting.clear(); tries = 0; ask = null; ready = false; pairing = false; agreeing = false;
        if (link != null) { try { link.disconnect(); link.close(); } catch (Exception e) { EngineService.note("puffco drop " + e); } }
        link = null;
    }

    void stop() { quiet(); drop(); }
    void end() { stop(); try { c.unregisterReceiver(bonds); } catch (Exception e) { EngineService.note("puffco stop " + e); } h.removeCallbacksAndMessages(null); }

    /** Android has no official way for this, but the usual one works. When it does not, the headset's own settings can. */
    void unpair(String address) {
        try {
            BluetoothDevice d = near.get(address);
            if (d == null) d = adapter().getRemoteDevice(address);
            if (d.getBondState() != BluetoothDevice.BOND_NONE) EngineService.note("puffco: unpaired " + BluetoothDevice.class.getMethod("removeBond").invoke(d));
        } catch (Exception e) { EngineService.note("puffco unpair " + e); }
    }

    void send(long n, String hex) {
        if (n != number || ask == null) return;
        byte[] b = new byte[hex.length() / 2];
        for (int i = 0; i < b.length; i++) b[i] = (byte) Integer.parseInt(hex.substring(i * 2, i * 2 + 2), 16);
        waiting.add(b);
        h.removeCallbacks(pump);
        pump.run();
    }

    /** Android takes one message at a time and says no while it is busy with the last one. */
    private final Runnable pump = new Runnable() { public void run() {
        byte[] b = waiting.peek();
        if (b == null || link == null || ask == null) return;
        ask.setWriteType(BluetoothGattCharacteristic.WRITE_TYPE_NO_RESPONSE);
        ask.setValue(b);
        if (link.writeCharacteristic(ask)) { waiting.poll(); tries = 0; }
        else if (++tries > 300) { waiting.poll(); tries = 0; EngineService.note("puffco: a message could not be sent"); }
        if (!waiting.isEmpty()) h.postDelayed(this, 8);
    } };

    private final BroadcastReceiver bonds = new BroadcastReceiver() { @Override public void onReceive(Context x, Intent i) {
        if (BluetoothAdapter.ACTION_STATE_CHANGED.equals(i.getAction())) {
            int s = i.getIntExtra(BluetoothAdapter.EXTRA_STATE, BluetoothAdapter.STATE_ON);
            if (s != BluetoothAdapter.STATE_TURNING_OFF && s != BluetoothAdapter.STATE_OFF) return;
            // Android does not always end what was open or searching.
            if (scanning != null) { quiet(); trouble(OFF); }
            if (link != null) { if (ready) gone(); else bad("final", OFF); }
            return;
        }
        BluetoothDevice d = i.getParcelableExtra(BluetoothDevice.EXTRA_DEVICE);
        if (d == null || device == null || link == null || !d.getAddress().equals(device.getAddress())) return;
        int now = i.getIntExtra(BluetoothDevice.EXTRA_BOND_STATE, BluetoothDevice.BOND_NONE);
        EngineService.note("puffco: pairing " + (now == BluetoothDevice.BOND_BONDED ? "done" : now == BluetoothDevice.BOND_BONDING ? "started" : "ended") + " (reason " + i.getIntExtra("android.bluetooth.device.extra.REASON", -1) + ")");
        if (ready) return;
        if (now == BluetoothDevice.BOND_BONDING) { if (!pairing) asking(); }
        else if (now == BluetoothDevice.BOND_BONDED) bad("again", "paired, connecting again");
        else if (pairing) bad("pair", "it did not pair");
    } };

    private void read(BluetoothGatt g) {
        BluetoothGattService s = g.getService(SERVICE);
        StringBuilder all = new StringBuilder();
        for (BluetoothGattService x : g.getServices()) all.append(' ').append(x.getUuid());
        boolean paired = device.getBondState() == BluetoothDevice.BOND_BONDED;
        EngineService.note("puffco: services" + all + ", paired " + paired);
        if (s == null) {
            if (g.getService(OLD) != null) bad("final", "Your Peak's software is too old for this. Update it once in the Puffco app, then connect again.");
            else if (all.length() == 0) bad("again", "it did not share anything");
            else bad("final", "That device is not a Peak Pro or a New Proxy.");
            return;
        }
        if (!paired) {
            if (pairing) return;
            asking();
            if (device.getBondState() != BluetoothDevice.BOND_BONDING && !device.createBond()) bad("pair", "the headset would not start pairing");
            return;
        }
        // It only answers over a protected connection, and reading this is what makes Android protect it.
        BluetoothGattCharacteristic v = s.getCharacteristic(VERSION);
        if (v == null || s.getCharacteristic(ASK) == null || s.getCharacteristic(REPLY) == null) bad("again", "it did not share everything");
        else if (!g.readCharacteristic(v)) bad("again", "could not read it");
    }

    private void listen(BluetoothGatt g) {
        BluetoothGattCharacteristic r = g.getService(SERVICE).getCharacteristic(REPLY);
        BluetoothGattDescriptor d = r.getDescriptor(NOTIFY);
        if (d == null || !g.setCharacteristicNotification(r, true)) { bad("again", "it would not start answering"); return; }
        d.setValue(BluetoothGattDescriptor.ENABLE_NOTIFICATION_VALUE);
        if (!g.writeDescriptor(d)) bad("again", "it would not start answering");
    }

    private class Talk extends BluetoothGattCallback {
        private final long n;
        Talk(long n) { this.n = n; }

        private void post(final Runnable r, long ms) { h.postDelayed(new Runnable() { public void run() { if (n == number && link != null) r.run(); } }, ms); }

        @Override public void onConnectionStateChange(final BluetoothGatt g, final int status, final int state) {
            post(new Runnable() { public void run() {
                if (state == BluetoothProfile.STATE_CONNECTED) post(new Runnable() { public void run() { if (!g.discoverServices()) bad("again", "could not read it"); } }, 400);
                else if (state == BluetoothProfile.STATE_DISCONNECTED) {
                    EngineService.note("puffco: disconnected " + status);
                    if (ready) gone();
                    else if (pairing && device.getBondState() == BluetoothDevice.BOND_BONDED) bad("again", "paired, connecting again");
                    else if (pairing) bad("pair", "it ended the pairing (" + status + ")");
                    else if (status == 5 || status == 61 || status == 137) bad("stale", "it did not accept the pairing (" + status + ")");
                    else bad("again", "it is out of range, asleep, or busy with another app (" + status + ")");
                }
            } }, 0);
        }
        @Override public void onServicesDiscovered(final BluetoothGatt g, final int status) { post(new Runnable() { public void run() { if (status == BluetoothGatt.GATT_SUCCESS) read(g); else bad("again", "could not read it (" + status + ")"); } }, 0); }
        @Override public void onCharacteristicRead(final BluetoothGatt g, BluetoothGattCharacteristic ch, final int status) {
            if (!VERSION.equals(ch.getUuid())) return;
            post(new Runnable() { public void run() {
                EngineService.note("puffco: version read " + status);
                if (status != BluetoothGatt.GATT_SUCCESS) bad(status == 5 || status == 8 || status == 15 || status == 137 ? "stale" : "again", "could not read it (" + status + ")");
                // Long answers only fit once both sides have agreed on bigger pieces.
                else { agreeing = true; if (!g.requestMtu(247)) { agreeing = false; listen(g); } }
            } }, 0);
        }
        @Override public void onMtuChanged(final BluetoothGatt g, final int mtu, final int status) { post(new Runnable() { public void run() { if (status == BluetoothGatt.GATT_SUCCESS) size = mtu; if (agreeing) { agreeing = false; listen(g); } } }, 0); }
        @Override public void onDescriptorWrite(final BluetoothGatt g, BluetoothGattDescriptor d, final int status) {
            post(new Runnable() { public void run() {
                if (ready) return;
                if (status != BluetoothGatt.GATT_SUCCESS) { bad(status == 5 || status == 8 || status == 15 || status == 137 ? "stale" : "again", "it would not start answering (" + status + ")"); return; }
                h.removeCallbacks(late);
                ask = g.getService(SERVICE).getCharacteristic(ASK);
                ready = true;
                say("ready", "", "");
            } }, 0);
        }
        @Override public void onCharacteristicChanged(BluetoothGatt g, BluetoothGattCharacteristic ch) {
            byte[] v = ch.getValue();
            if (v == null || !REPLY.equals(ch.getUuid())) return;
            StringBuilder t = new StringBuilder("{\"cmd\":\"q_puff\",\"what\":\"data\",\"n\":").append(n).append(",\"hex\":\"");
            for (byte b : v) t.append(Character.forDigit((b >> 4) & 15, 16)).append(Character.forDigit(b & 15, 16));
            EngineService.send(t.append("\"}").toString());
        }
    }
}
