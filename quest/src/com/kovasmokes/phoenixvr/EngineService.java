package com.kovasmokes.phoenixvr;

import android.app.ActivityManager;
import android.app.Notification;
import android.app.PendingIntent;
import android.app.Service;
import android.content.Context;
import android.content.Intent;
import android.content.IntentFilter;
import android.content.IntentSender;
import android.content.pm.PackageInstaller;
import android.net.Uri;
import android.os.BatteryManager;
import android.os.Build;
import android.os.Environment;
import android.os.Handler;
import android.os.IBinder;
import android.os.Looper;
import android.os.PowerManager;
import android.os.SystemClock;
import android.util.Log;
import java.io.BufferedReader;
import java.io.BufferedWriter;
import java.io.File;
import java.io.FileInputStream;
import java.io.InputStream;
import java.io.OutputStream;
import java.io.InputStreamReader;
import java.io.OutputStreamWriter;
import java.lang.reflect.Method;
import java.net.InetAddress;
import java.util.Date;
import java.util.Locale;
import java.util.TimeZone;
import java.util.concurrent.ExecutorService;
import java.util.concurrent.Executors;
import org.json.JSONArray;
import org.json.JSONObject;

/** Keeps the engine running while VRChat is open, and passes messages between it, the window and Android. */
public class EngineService extends Service {
    static final String TAG = "PhoenixVR";
    static final String STOP = "com.kovasmokes.phoenixvr.STOP";
    static final String INSTALL = "com.kovasmokes.phoenixvr.INSTALL";
    static EngineService me;

    final Handler main = new Handler(Looper.getMainLooper());
    private final ExecutorService out = Executors.newSingleThreadExecutor();
    private final ExecutorService lookups = Executors.newCachedThreadPool();
    private Process engine;
    private BufferedWriter in;
    private PowerManager.WakeLock awake;
    private Heart heart;
    private Puffco puff;
    private boolean closing, wanted, found;
    private int restarts;
    private long asleepSince;

    static void start(Context c) {
        Intent i = new Intent(c, EngineService.class);
        try {
            if (Build.VERSION.SDK_INT >= 26) Context.class.getMethod("startForegroundService", Intent.class).invoke(c, i);
            else c.startService(i);
        } catch (Exception e) { Log.e(TAG, "could not start", e); }
    }

    static void send(String json) { EngineService s = me; if (s != null) s.write(json); }
    static void send(JSONObject o) { if (me != null && "found".equals(o.optString("what"))) me.found = true; send(o.toString()); }
    static void note(String text) { Log.i(TAG, text); try { send(new JSONObject().put("cmd", "q_log").put("text", text)); } catch (Exception e) { Log.e(TAG, "note", e); } }

    @Override public IBinder onBind(Intent i) { return null; }

    @Override public void onCreate() {
        super.onCreate();
        me = this;
        startForeground(1, notification());
        awake = ((PowerManager) getSystemService(POWER_SERVICE)).newWakeLock(PowerManager.PARTIAL_WAKE_LOCK, "phoenixvr:engine");
        awake.setReferenceCounted(false);
        awake.acquire();
        heart = new Heart(this);
        puff = new Puffco(this);
        launch();
        main.post(minute);
        main.post(second);
    }

    @Override public int onStartCommand(Intent i, int flags, int id) {
        if (i != null && STOP.equals(i.getAction())) quit();
        else if (i != null && INSTALL.equals(i.getAction())) installing(i);
        return START_STICKY;
    }

    @Override public void onDestroy() {
        closing = true;
        main.removeCallbacksAndMessages(null);
        heart.stop();
        puff.end();
        final BufferedWriter w = in;
        final Process p = engine;
        // The engine saves and clears the chatbox when its input ends.
        out.execute(new Runnable() { public void run() {
            try { if (w != null) w.close(); } catch (Exception e) { Log.w(TAG, "close", e); }
            // It ends by itself as soon as it is done, usually right away.
            for (int i = 0; i < 45 && p != null; i++) {
                try { p.exitValue(); return; } catch (IllegalThreadStateException e) { /* still busy */ }
                try { Thread.sleep(100); } catch (InterruptedException e) { Thread.currentThread().interrupt(); break; }
            }
            if (p != null) p.destroy();
        } });
        out.shutdown();
        if (awake.isHeld()) awake.release();
        if (me == this) me = null;
        super.onDestroy();
    }

    void quit() {
        MainActivity a = MainActivity.me;
        if (a != null) a.finishAndRemoveTask();
        stopForeground(true);
        stopSelf();
    }

    /** Built with reflection because notification channels are newer than the kit this is compiled with. */
    private Notification notification() {
        Notification.Builder b;
        try {
            if (Build.VERSION.SDK_INT >= 26) {
                Class<?> ch = Class.forName("android.app.NotificationChannel");
                Object c = ch.getConstructor(String.class, CharSequence.class, int.class).newInstance("run", "Running", 2);
                Object nm = getSystemService(NOTIFICATION_SERVICE);
                nm.getClass().getMethod("createNotificationChannel", ch).invoke(nm, c);
                b = Notification.Builder.class.getConstructor(Context.class, String.class).newInstance(this, "run");
            } else b = new Notification.Builder(this);
        } catch (Exception e) { Log.e(TAG, "channel", e); b = new Notification.Builder(this); }
        PendingIntent open = PendingIntent.getActivity(this, 0, new Intent(this, MainActivity.class), 0x04000000);
        PendingIntent stop = PendingIntent.getService(this, 1, new Intent(this, EngineService.class).setAction(STOP), 0x04000000);
        return b.setSmallIcon(R.drawable.icon).setContentTitle("Phoenix VR is running").setContentText("Sending to your VRChat chatbox").setContentIntent(open).setOngoing(true).addAction(new Notification.Action.Builder(null, "Stop", stop).build()).build();
    }

    private void launch() {
        try {
            File data = new File(getFilesDir(), "phoenix");
            data.mkdirs();
            ProcessBuilder pb = new ProcessBuilder(getApplicationInfo().nativeLibraryDir + "/libphoenix.so");
            pb.environment().put("PHOENIX_DATA", data.getAbsolutePath());
            pb.environment().put("PHOENIX_SHARED", Environment.getExternalStorageDirectory().getAbsolutePath());
            final Process p = pb.start();
            engine = p;
            in = new BufferedWriter(new OutputStreamWriter(p.getOutputStream(), "UTF-8"));
            zones();
            gear();
            files();
            Thread t = new Thread(new Runnable() { public void run() { listen(p); } }, "engine");
            t.start();
            new Thread(new Runnable() { public void run() {
                try { BufferedReader r = new BufferedReader(new InputStreamReader(p.getErrorStream(), "UTF-8")); String l; while ((l = r.readLine()) != null) note("engine: " + l); } catch (Exception e) { Log.w(TAG, "errors", e); }
            } }, "engine-errors").start();
        } catch (Exception e) {
            Log.e(TAG, "engine did not start", e);
            MainActivity.problem("The part of Phoenix VR that talks to VRChat did not start.\n\n" + e.getMessage());
        }
    }

    private void listen(Process p) {
        try {
            BufferedReader r = new BufferedReader(new InputStreamReader(p.getInputStream(), "UTF-8"));
            String l;
            while ((l = r.readLine()) != null) {
                if (l.startsWith("{\"act\"")) { final JSONObject o = new JSONObject(l); if ("dns".equals(o.optString("act"))) lookup(o.optString("host")); else main.post(new Runnable() { public void run() { act(o); } }); }
                else MainActivity.show(l);
            }
        } catch (Exception e) { Log.w(TAG, "engine stopped talking", e); }
        int code = -1;
        try { code = p.waitFor(); } catch (InterruptedException e) { Thread.currentThread().interrupt(); }
        if (closing) return;
        Log.e(TAG, "engine ended with " + code);
        final int c = code;
        main.post(new Runnable() { public void run() {
            // Nobody is left to use the Puffco, and a new engine knows nothing about it.
            calm(); puff.stop();
            if (++restarts > 3) { MainActivity.problem("Phoenix VR stopped working (code " + c + ").\n\nClose it and open it again."); return; }
            main.postDelayed(new Runnable() { public void run() { launch(); send("{\"cmd\":\"ready\"}"); } }, 1000);
        } });
    }

    private void write(final String s) {
        if (closing || out.isShutdown()) return;
        final BufferedWriter w = in;
        if (w == null) return;
        out.execute(new Runnable() { public void run() { try { w.write(s.replace('\n', ' ')); w.write('\n'); w.flush(); } catch (Exception e) { Log.w(TAG, "write", e); } } });
    }

    private void lookup(final String host) {
        lookups.execute(new Runnable() { public void run() {
            JSONArray a = new JSONArray();
            try { for (InetAddress i : InetAddress.getAllByName(host)) { String t = i.getHostAddress(); int z = t.indexOf('%'); a.put(z < 0 ? t : t.substring(0, z)); } } catch (Exception e) { Log.w(TAG, "no address for " + host); }
            try { send(new JSONObject().put("cmd", "q_dns").put("host", host).put("ips", a)); } catch (Exception e) { Log.e(TAG, "lookup", e); }
        } });
    }

    private void act(JSONObject o) {
        if (closing) return;
        String a = o.optString("act");
        try {
            if (a.equals("open")) startActivity(new Intent(Intent.ACTION_VIEW, Uri.parse(o.getString("url"))).addFlags(Intent.FLAG_ACTIVITY_NEW_TASK));
            else if (a.equals("scan")) { if (MainActivity.allowed(this)) heart.scan(); else if (MainActivity.me != null) MainActivity.me.ask(7); }
            else if (a.equals("stop_scan")) heart.stopScan(true);
            else if (a.equals("connect")) heart.connect(o.getString("address"), o.optString("name"), o.optBoolean("auto"));
            else if (a.equals("forget")) heart.forget();
            else if (a.equals("puff")) puff(o);
            else if (a.equals("media")) MusicService.press(o.optString("do"), o.optBoolean("spot"));
            else if (a.equals("music_access")) { if (MainActivity.me != null) MainActivity.me.musicAccess(); }
            else if (a.equals("install")) install(new File(o.getString("file")));
            else if (a.equals("files")) { if (MainActivity.reads(this) || MainActivity.me == null) files(); else MainActivity.me.askFiles(); }
            else if (a.equals("open_file")) { if (MainActivity.me != null) MainActivity.me.openFile(); }
            else if (a.equals("save_file")) { if (MainActivity.me != null) MainActivity.me.saveFile(new File(o.getString("file")), o.getString("name")); }
            else if (a.equals("logs")) { if (MainActivity.me != null) MainActivity.me.showLog(new File(getFilesDir(), "phoenix/log.txt")); }
            else if (a.equals("quit")) quit();
        } catch (Exception e) {
            note("could not do " + a + ": " + e);
            if (a.equals("open") && MainActivity.me != null) MainActivity.me.say("There is no browser to open this page with.");
        }
    }

    /** Whether VRChat's log can be read, which is how the app knows who is in the same lobby. */
    void files() { send("{\"cmd\":\"q_files\",\"ok\":" + MainActivity.reads(this) + "}"); }
    void scan() { heart.scan(); }
    /** The answer about location can come after the search is over, and then nothing starts. */
    void puffScan() {
        if (!wanted) return;
        calm(); found = false;
        String p = heart.problem(true);
        puff.scan(p);
        if (p == null && heart.dark()) main.postDelayed(blind, 10000);
    }
    private void calm() { wanted = false; main.removeCallbacks(blind); }
    private final Runnable blind = new Runnable() { public void run() { if (!found && heart.dark()) Puffco.trouble("Location is off in the headset settings, and Android finds no Bluetooth devices without it. Turn it on, then search again. Your location is never used."); } };
    private void puff(JSONObject o) throws Exception {
        String d = o.optString("do");
        if (d.equals("send")) puff.send(o.getLong("n"), o.getString("hex"));
        else if (d.equals("scan")) { wanted = true; if (MainActivity.allowed(this) || MainActivity.me == null) puffScan(); else MainActivity.me.ask(8); }
        else if (d.equals("quiet")) { calm(); puff.quiet(); }
        else if (d.equals("open")) puff.open(o.getLong("n"), o.getString("address"));
        else if (d.equals("close")) puff.close(o.getLong("n"));
        else if (d.equals("unpair")) puff.unpair(o.getString("address"));
    }

    private static void update(String msg) { try { send(new JSONObject().put("cmd", "q_update").put("msg", msg)); } catch (Exception e) { Log.e(TAG, "update", e); } }

    /** Hands the downloaded version to Android, which checks that it was signed with the same key and asks the person. */
    private void install(final File f) {
        lookups.execute(new Runnable() { public void run() {
            PackageInstaller.Session s = null;
            try {
                PackageInstaller p = getPackageManager().getPackageInstaller();
                for (PackageInstaller.SessionInfo x : p.getMySessions()) try { p.abandonSession(x.getSessionId()); } catch (Exception e) { Log.w(TAG, "old session", e); }
                PackageInstaller.SessionParams how = new PackageInstaller.SessionParams(PackageInstaller.SessionParams.MODE_FULL_INSTALL);
                how.setAppPackageName(getPackageName());
                int id = p.createSession(how);
                s = p.openSession(id);
                InputStream r = new FileInputStream(f);
                OutputStream w = s.openWrite("app", 0, f.length());
                byte[] b = new byte[65536];
                int n;
                while ((n = r.read(b)) > 0) w.write(b, 0, n);
                s.fsync(w);
                w.close();
                r.close();
                // Android fills in the answer, so this one has to stay changeable.
                IntentSender back = PendingIntent.getService(EngineService.this, id, new Intent(EngineService.this, EngineService.class).setAction(INSTALL), PendingIntent.FLAG_UPDATE_CURRENT | 0x02000000).getIntentSender();
                s.commit(back);
                s.close();
            } catch (Exception e) {
                if (s != null) s.abandon();
                note("install " + e);
                update("Your headset did not accept the update. You can download it from the Phoenix VR page on GitHub instead.");
            }
        } });
    }

    private void installing(Intent i) {
        int st = i.getIntExtra(PackageInstaller.EXTRA_STATUS, PackageInstaller.STATUS_FAILURE);
        if (st == PackageInstaller.STATUS_PENDING_USER_ACTION) {
            Intent ask = i.getParcelableExtra(Intent.EXTRA_INTENT);
            try { if (MainActivity.me != null) MainActivity.me.startActivity(ask); else startActivity(ask.addFlags(Intent.FLAG_ACTIVITY_NEW_TASK)); }
            catch (Exception e) { note("install window " + e); update("Your headset could not show the install window. You can download the update from the Phoenix VR page on GitHub instead."); }
        } else if (st != PackageInstaller.STATUS_SUCCESS) {
            note("install answered " + st + " " + i.getStringExtra(PackageInstaller.EXTRA_STATUS_MESSAGE));
            update(st == PackageInstaller.STATUS_FAILURE_ABORTED ? "The update was not installed. Press Install to try again." : st == PackageInstaller.STATUS_FAILURE_STORAGE ? "There is not enough space on your headset for the update." : "Your headset did not accept the update. You can download it from the Phoenix VR page on GitHub instead.");
        }
    }

    private static final String[][] CITIES = { {"Los Angeles", "America/Los_Angeles", "PT"}, {"Denver", "America/Denver", "MT"}, {"Chicago", "America/Chicago", "CT"}, {"New York", "America/New_York", "ET"}, {"London", "Europe/London", "UK"}, {"Paris", "Europe/Paris", "CET"}, {"Tokyo", "Asia/Tokyo", "JST"}, {"Sydney", "Australia/Sydney", "AET"} };

    private void zones() {
        try {
            long now = System.currentTimeMillis();
            JSONObject z = new JSONObject();
            TimeZone here = TimeZone.getDefault();
            z.put("", new JSONArray().put(here.getOffset(now) / 60000).put(here.getDisplayName(here.inDaylightTime(new Date(now)), TimeZone.SHORT, Locale.US)));
            for (String[] c : CITIES) z.put(c[0], new JSONArray().put(TimeZone.getTimeZone(c[1]).getOffset(now) / 60000).put(c[2]));
            send(new JSONObject().put("cmd", "q_zones").put("zones", z));
        } catch (Exception e) { Log.e(TAG, "zones", e); }
    }

    private void gear() {
        try {
            Intent b = registerReceiver(null, new IntentFilter(Intent.ACTION_BATTERY_CHANGED));
            if (b == null) return;
            int l = b.getIntExtra(BatteryManager.EXTRA_LEVEL, -1), m = b.getIntExtra(BatteryManager.EXTRA_SCALE, 100);
            if (l < 0 || m <= 0) return;
            send(new JSONObject().put("cmd", "q_gear").put("list", new JSONArray().put(new JSONArray().put("h").put("headset").put(Math.round(l * 100f / m)))));
        } catch (Exception e) { Log.e(TAG, "battery", e); }
    }

    /** What Android tells any app about the headset. The answers it does not have are left out. */
    private void perf() {
        try {
            JSONObject o = new JSONObject().put("cmd", "q_perf");
            Intent b = registerReceiver(null, new IntentFilter(Intent.ACTION_BATTERY_CHANGED));
            int t = b == null ? 0 : b.getIntExtra(BatteryManager.EXTRA_TEMPERATURE, 0);
            if (t > 0) o.put("temp", t / 10.0);
            ActivityManager.MemoryInfo m = new ActivityManager.MemoryInfo();
            ((ActivityManager) getSystemService(ACTIVITY_SERVICE)).getMemoryInfo(m);
            if (m.totalMem > 0) o.put("mem", (m.totalMem - m.availMem) / 1073741824.0);
            // Newer than the kit this is compiled with.
            int h = 0;
            if (Build.VERSION.SDK_INT >= 29) try { h = (Integer) PowerManager.class.getMethod("getCurrentThermalStatus").invoke(getSystemService(POWER_SERVICE)); } catch (Exception e) { Log.w(TAG, "heat", e); }
            o.put("heat", h);
            if (!told) { told = true; note("headset: " + o); }
            send(o);
        } catch (Exception e) { Log.e(TAG, "performance", e); }
    }
    private boolean told;
    private int beat;

    private final Runnable minute = new Runnable() { public void run() { zones(); gear(); main.postDelayed(this, 60000); } };

    private final Runnable second = new Runnable() { public void run() {
        try {
            // A sleeping headset means nobody is wearing it.
            boolean on = ((PowerManager) getSystemService(POWER_SERVICE)).isInteractive();
            if (on) asleepSince = 0; else if (asleepSince == 0) asleepSince = SystemClock.elapsedRealtime();
            send(new JSONObject().put("cmd", "q_still").put("secs", on ? 0 : (SystemClock.elapsedRealtime() - asleepSince) / 1000));
            if (beat++ % 5 == 0) perf();
            MusicService.report(EngineService.this);
        } catch (Exception e) { Log.e(TAG, "second", e); }
        main.postDelayed(this, 1000);
    } };
}
