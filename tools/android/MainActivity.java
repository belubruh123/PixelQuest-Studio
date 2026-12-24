package pixelquest.player;

import android.app.Activity;
import android.os.Build;
import android.os.Bundle;
import android.view.KeyEvent;
import android.view.MotionEvent;
import android.view.WindowManager;
import android.webkit.WebSettings;
import android.webkit.WebView;

/** The Android app around a game: the page of the website export in full screen, plus gamepads and the back button. */
public class MainActivity extends Activity {
    private WebView web;
    /** Buttons of a gamepad that are down, and where its stick points: the same numbers as KEYS in player.html. */
    private int buttons, stick, sent;

    @Override
    protected void onCreate(Bundle state) {
        super.onCreate(state);
        getWindow().addFlags(0x80 | 0x400); // the screen stays on, full screen
        if (Build.VERSION.SDK_INT >= 28) {
            WindowManager.LayoutParams p = getWindow().getAttributes();
            p.layoutInDisplayCutoutMode = 1; // also next to the camera
            getWindow().setAttributes(p);
        }
        web = new WebView(this);
        WebSettings s = web.getSettings();
        s.setJavaScriptEnabled(true);
        s.setDomStorageEnabled(true); // saved games
        s.setMediaPlaybackRequiresUserGesture(false);
        web.setBackgroundColor(0xff0c0a12);
        web.setOverScrollMode(2);
        setContentView(web);
        web.loadUrl("file:///android_asset/index.html");
        full();
    }

    private void full() {
        web.setSystemUiVisibility(0x1706);
    }

    @Override
    public void onWindowFocusChanged(boolean on) {
        super.onWindowFocusChanged(on);
        if (on) full();
    }

    @Override
    protected void onPause() {
        super.onPause();
        web.onPause();
        buttons = stick = 0;
        send();
    }

    @Override
    protected void onResume() {
        super.onResume();
        web.onResume();
    }

    /** Back opens the menu of the game. */
    @Override
    public void onBackPressed() {
        web.evaluateJavascript("window.pqBack && pqBack()", null);
    }

    private void send() {
        int now = buttons | stick;
        if (now != sent) {
            sent = now;
            web.evaluateJavascript("window.pqPad && pqPad(" + now + ")", null);
        }
    }

    private static int button(int code) {
        switch (code) {
            case 19: return 1;
            case 20: return 2;
            case 21: return 4;
            case 22: return 8;
            case 96: return 16;                      // A
            case 97: case 108: case 109: return 32;  // B, start, select
            case 99: return 64;                      // X
            case 100: return 128;                    // Y
            case 102: case 103: case 104: case 105: return 256;
            default: return 0;
        }
    }

    @Override
    public boolean dispatchKeyEvent(KeyEvent e) {
        int from = e.getSource(), b = button(e.getKeyCode());
        if (b != 0 && ((from & 0x401) == 0x401 || (from & 0x1000010) == 0x1000010 || e.getKeyCode() >= 96)) {
            if (e.getAction() == 0) buttons |= b;
            else if (e.getAction() == 1) buttons &= ~b;
            send();
            return true;
        }
        return super.dispatchKeyEvent(e);
    }

    @Override
    public boolean dispatchGenericMotionEvent(MotionEvent e) {
        if ((e.getSource() & 0x1000010) == 0x1000010 && e.getAction() == 2) {
            float x = e.getAxisValue(0) + e.getAxisValue(15), y = e.getAxisValue(1) + e.getAxisValue(16);
            stick = (y < -0.4f ? 1 : 0) | (y > 0.4f ? 2 : 0) | (x < -0.4f ? 4 : 0) | (x > 0.4f ? 8 : 0);
            send();
            return true;
        }
        return super.dispatchGenericMotionEvent(e);
    }
}
