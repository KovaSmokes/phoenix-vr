package com.kovasmokes.phoenixvr;

import android.Manifest;
import android.app.Activity;
import android.app.AlertDialog;
import android.content.ClipData;
import android.content.ClipboardManager;
import android.content.Context;
import android.content.DialogInterface;
import android.content.Intent;
import android.content.pm.PackageManager;
import android.graphics.Color;
import android.os.Bundle;
import android.util.Log;
import android.webkit.JavascriptInterface;
import android.webkit.WebSettings;
import android.webkit.WebView;
import android.webkit.WebViewClient;
import android.widget.ScrollView;
import android.widget.TextView;
import android.widget.Toast;
import java.io.File;
import java.io.RandomAccessFile;

/** The window: the same screens as on PC, shown in a panel. */
public class MainActivity extends Activity {
    static volatile MainActivity me;
    private WebView web;
    private volatile boolean visible;

    static boolean allowed(Context c) { return c.checkSelfPermission(Manifest.permission.ACCESS_FINE_LOCATION) == PackageManager.PERMISSION_GRANTED; }

    static boolean reads(Context c) { return c.checkSelfPermission(Manifest.permission.READ_EXTERNAL_STORAGE) == PackageManager.PERMISSION_GRANTED; }

    @Override protected void onCreate(Bundle b) {
        super.onCreate(b);
        me = this;
        getWindow().getDecorView().setBackgroundColor(Color.rgb(23, 24, 27));
        EngineService.start(this);
        try {
            web = new WebView(this);
            WebSettings s = web.getSettings();
            s.setJavaScriptEnabled(true);
            s.setDomStorageEnabled(true);
            s.setAllowContentAccess(false);
            s.setTextZoom(100);
            web.setBackgroundColor(Color.rgb(23, 24, 27));
            web.setWebViewClient(new WebViewClient() {
                // Only the app's own page ever loads in here.
                @SuppressWarnings("deprecation") @Override public boolean shouldOverrideUrlLoading(WebView v, String u) { return true; }
            });
            web.addJavascriptInterface(new Bridge(), "ipc");
            setContentView(web);
            web.loadUrl("file:///android_asset/ui/index.html");
        } catch (Exception e) {
            Log.e(EngineService.TAG, "window", e);
            web = null;
            message("Phoenix VR could not open its window. The headset's web view is missing or switched off.\n\n" + e.getMessage());
        }
    }

    @Override protected void onResume() { super.onResume(); visible = true; if (web != null) web.onResume(); EngineService.send("{\"cmd\":\"ready\"}"); if (EngineService.me != null) EngineService.me.files(); }
    @Override protected void onPause() { visible = false; if (web != null) web.onPause(); super.onPause(); }
    @Override protected void onDestroy() { if (me == this) me = null; if (web != null) web.destroy(); super.onDestroy(); }
    @Override public void onBackPressed() { moveTaskToBack(true); }

    @Override protected void onStop() { super.onStop(); if (!keeps() && !isChangingConfigurations() && EngineService.me != null) EngineService.me.quit(); }
    boolean keeps() { return getSharedPreferences("app", MODE_PRIVATE).getBoolean("keep", true); }

    class Bridge {
        @JavascriptInterface public boolean keeps() { return MainActivity.this.keeps(); }
        @JavascriptInterface public void keep(boolean on) { getSharedPreferences("app", MODE_PRIVATE).edit().putBoolean("keep", on).apply(); }
        @JavascriptInterface public void postMessage(String m) { EngineService.send(m); }
        @JavascriptInterface public void copy(final String t) { runOnUiThread(new Runnable() { public void run() { ((ClipboardManager) getSystemService(CLIPBOARD_SERVICE)).setPrimaryClip(ClipData.newPlainText("Phoenix VR", t)); } }); }
    }

    /** Hands the newest state to the page. */
    static void show(final String json) {
        final MainActivity a = me;
        if (a == null || !a.visible) return;
        a.runOnUiThread(new Runnable() { public void run() { if (a.web != null && !a.isDestroyed()) a.web.evaluateJavascript("window.phx&&window.phx(" + json + ")", null); } });
    }

    static void problem(final String t) {
        final MainActivity a = me;
        if (a != null) a.runOnUiThread(new Runnable() { public void run() { if (!a.isDestroyed()) a.message(t); } });
    }

    private void message(String t) { new AlertDialog.Builder(this).setTitle("Phoenix VR").setMessage(t).setPositiveButton("OK", null).show(); }
    void say(String t) { Toast.makeText(this, t, Toast.LENGTH_LONG).show(); }

    /** 7 asks for a heart rate search, 8 for a Puffco and 9 for VRChat's log. */
    void ask(int why) { requestPermissions(new String[] { Manifest.permission.ACCESS_FINE_LOCATION, Manifest.permission.ACCESS_COARSE_LOCATION }, why); }
    void askFiles() { requestPermissions(new String[] { Manifest.permission.READ_EXTERNAL_STORAGE }, 9); }
    @Override public void onRequestPermissionsResult(int code, String[] p, int[] r) { if (EngineService.me == null) return; if (code == 7) EngineService.me.scan(); else if (code == 8) EngineService.me.puffScan(); else if (code == 9) { EngineService.me.files(); if (!reads(this) && !shouldShowRequestPermissionRationale(Manifest.permission.READ_EXTERNAL_STORAGE)) say("Turn on files for Phoenix VR in the headset settings, under Apps."); } }

    void musicAccess() {
        try { startActivity(new Intent("android.settings.ACTION_NOTIFICATION_LISTENER_SETTINGS")); }
        catch (Exception e) { message("This headset does not show that setting.\n\nYou can still turn it on from a PC with SideQuest or adb:\n\nadb shell cmd notification allow_listener com.kovasmokes.phoenixvr/.MusicService"); }
    }

    void showLog(File f) {
        String t;
        try { RandomAccessFile r = new RandomAccessFile(f, "r"); int n = (int) Math.min(r.length(), 24000); byte[] b = new byte[n]; r.seek(r.length() - n); r.readFully(b); r.close(); t = new String(b, "UTF-8"); }
        catch (Exception e) { t = "No log yet."; }
        final String text = t;
        TextView v = new TextView(this);
        v.setText(text); v.setTextSize(13); v.setTextIsSelectable(true); v.setPadding(48, 24, 48, 24);
        final ScrollView s = new ScrollView(this);
        s.addView(v);
        new AlertDialog.Builder(this).setTitle("Log").setView(s).setPositiveButton("Close", null).setNeutralButton("Copy", new DialogInterface.OnClickListener() { public void onClick(DialogInterface d, int w) { new Bridge().copy(text); } }).show();
        s.post(new Runnable() { public void run() { s.fullScroll(ScrollView.FOCUS_DOWN); } });
    }
}
