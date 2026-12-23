package com.kovasmokes.phoenixvr;

import android.content.ComponentName;
import android.content.Context;
import android.media.MediaMetadata;
import android.media.session.MediaController;
import android.media.session.MediaSessionManager;
import android.media.session.PlaybackState;
import android.os.SystemClock;
import android.provider.Settings;
import android.service.notification.NotificationListenerService;
import java.util.List;
import org.json.JSONObject;

/** Android only shares what is playing with apps that have notification access. Notifications themselves are never read. */
public class MusicService extends NotificationListenerService {
    private static String last = "";
    private static MediaController spot, other;

    static boolean allowed(Context c) {
        String l = Settings.Secure.getString(c.getContentResolver(), "enabled_notification_listeners");
        return l != null && l.contains(c.getPackageName() + "/");
    }

    static void report(Context c) throws Exception {
        boolean ok = allowed(c);
        spot = null; other = null;
        if (ok) {
            try {
                List<MediaController> all = ((MediaSessionManager) c.getSystemService(Context.MEDIA_SESSION_SERVICE)).getActiveSessions(new ComponentName(c, MusicService.class));
                for (MediaController m : all) {
                    if (m.getMetadata() == null) continue;
                    if (m.getPackageName().contains("spotify")) { if (spot == null) spot = m; }
                    else if (other == null || (!playing(other) && playing(m))) other = m;
                }
            } catch (SecurityException e) { ok = false; }
        }
        // Media player shows Spotify too when nothing else is playing. The engine sorts out doubles.
        MediaController first = other != null && (playing(other) || spot == null) ? other : spot;
        String now = new JSONObject().put("cmd", "test_song").put("access", ok).put("main", song(first)).put("spot", song(spot)).toString();
        if (!now.equals(last) || playing(first)) { last = now; EngineService.send(now); }
    }

    private static boolean playing(MediaController m) { return m != null && m.getPlaybackState() != null && m.getPlaybackState().getState() == PlaybackState.STATE_PLAYING; }

    private static Object song(MediaController m) throws Exception {
        if (m == null) return JSONObject.NULL;
        MediaMetadata d = m.getMetadata();
        if (d == null) return JSONObject.NULL;
        String title = text(d, MediaMetadata.METADATA_KEY_TITLE, MediaMetadata.METADATA_KEY_DISPLAY_TITLE);
        if (title.isEmpty()) return JSONObject.NULL;
        PlaybackState p = m.getPlaybackState();
        double pos = 0;
        if (p != null) { pos = p.getPosition() / 1000.0; if (playing(m) && p.getLastPositionUpdateTime() > 0) pos += (SystemClock.elapsedRealtime() - p.getLastPositionUpdateTime()) / 1000.0 * p.getPlaybackSpeed(); }
        double dur = Math.max(0, d.getLong(MediaMetadata.METADATA_KEY_DURATION) / 1000.0);
        return new JSONObject().put("title", title).put("artist", text(d, MediaMetadata.METADATA_KEY_ARTIST, MediaMetadata.METADATA_KEY_ALBUM_ARTIST)).put("album", text(d, MediaMetadata.METADATA_KEY_ALBUM, MediaMetadata.METADATA_KEY_ALBUM)).put("playing", playing(m)).put("pos", Math.max(0, dur > 1 ? Math.min(pos, dur) : pos)).put("dur", dur);
    }

    private static String text(MediaMetadata d, String a, String b) { CharSequence t = d.getText(a); if (t == null || t.length() == 0) t = d.getText(b); return t == null ? "" : t.toString(); }

    static void press(String what, boolean spotify) {
        MediaController m = spotify || other == null ? spot : other;
        if (m == null) return;
        MediaController.TransportControls t = m.getTransportControls();
        if (what.equals("next")) t.skipToNext(); else if (what.equals("prev")) t.skipToPrevious(); else if (playing(m)) t.pause(); else t.play();
    }
}
