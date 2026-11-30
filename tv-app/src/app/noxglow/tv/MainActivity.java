package app.noxglow.tv;

import android.app.Activity;
import android.content.Intent;
import android.content.SharedPreferences;
import android.graphics.Color;
import android.os.Bundle;
import android.view.View;
import android.view.WindowManager;
import android.webkit.WebResourceError;
import android.webkit.WebResourceRequest;
import android.webkit.WebSettings;
import android.webkit.WebView;
import android.webkit.WebViewClient;

public class MainActivity extends Activity {
    private static final String PREFS = "noxglow";
    private static final String KEY_URL = "url";
    private static final long RETRY_MS = 4000;
    private static final String WAITING_PAGE =
            "<html><body style=\"margin:0;background:#05040a;color:#f4f1ff;font-family:sans-serif;"
                    + "display:flex;align-items:center;justify-content:center;height:100vh\">"
                    + "<div style=\"text-align:center\"><h1 style=\"letter-spacing:.3em;font-weight:300\">NOXGLOW</h1>"
                    + "<p style=\"opacity:.7\">Elegí esta TV desde Noxglow en tu PC.</p></div></body></html>";

    private WebView web;
    private final Runnable reopen =
            new Runnable() {
                @Override
                public void run() {
                    open();
                }
            };

    @Override
    protected void onCreate(Bundle state) {
        super.onCreate(state);
        getWindow().addFlags(WindowManager.LayoutParams.FLAG_KEEP_SCREEN_ON);
        web = new WebView(this);
        web.setBackgroundColor(Color.BLACK);
        WebSettings settings = web.getSettings();
        settings.setJavaScriptEnabled(true);
        settings.setDomStorageEnabled(true);
        settings.setMediaPlaybackRequiresUserGesture(false);
        settings.setMixedContentMode(WebSettings.MIXED_CONTENT_ALWAYS_ALLOW);
        web.setWebViewClient(
                new WebViewClient() {
                    @Override
                    public void onReceivedError(
                            WebView view, WebResourceRequest request, WebResourceError error) {
                        if (request.isForMainFrame()) {
                            view.removeCallbacks(reopen);
                            view.postDelayed(reopen, RETRY_MS);
                        }
                    }
                });
        setContentView(web);
        web.setSystemUiVisibility(
                View.SYSTEM_UI_FLAG_FULLSCREEN
                        | View.SYSTEM_UI_FLAG_HIDE_NAVIGATION
                        | View.SYSTEM_UI_FLAG_IMMERSIVE_STICKY);
        web.requestFocus();
        remember(getIntent());
        open();
    }

    @Override
    protected void onNewIntent(Intent intent) {
        super.onNewIntent(intent);
        remember(intent);
        open();
    }

    @Override
    protected void onDestroy() {
        web.removeCallbacks(reopen);
        web.destroy();
        super.onDestroy();
    }

    private SharedPreferences prefs() {
        return getSharedPreferences(PREFS, MODE_PRIVATE);
    }

    private void remember(Intent intent) {
        String url = intent == null ? null : intent.getStringExtra(KEY_URL);
        if (url != null && !url.isEmpty()) {
            prefs().edit().putString(KEY_URL, url).apply();
        }
    }

    private void open() {
        String url = prefs().getString(KEY_URL, null);
        if (url == null) {
            web.loadDataWithBaseURL(null, WAITING_PAGE, "text/html", "utf-8", null);
            return;
        }
        web.loadUrl(url);
    }
}
