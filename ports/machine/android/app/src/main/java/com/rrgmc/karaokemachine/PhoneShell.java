package com.rrgmc.karaokemachine;

import android.annotation.SuppressLint;
import android.app.UiModeManager;
import android.content.Context;
import android.content.Intent;
import android.content.res.Configuration;
import android.graphics.Color;
import android.graphics.drawable.GradientDrawable;
import android.net.Uri;
import android.os.Handler;
import android.os.Looper;
import android.util.Log;
import android.util.TypedValue;
import android.view.Gravity;
import android.view.View;
import android.view.ViewGroup;
import android.webkit.WebResourceError;
import android.webkit.WebResourceRequest;
import android.webkit.WebView;
import android.webkit.WebViewClient;
import android.widget.Button;
import android.widget.FrameLayout;

/**
 * The native shell Android adds over the machine: the embedded WebView for the owner's setup page
 * and the bridge to the system package picker, triggered from the SDL bottom toolbar's Settings
 * cog.
 *
 * <p>Shared by both flavours ({@code flat} on phones and tablets, and {@code headset} on Meta Quest
 * in both immersive panel and 2D window modes). Choosing songs is handled directly by the SDL UI
 * (bottom toolbar Songs button, top-edge swipe down, or the headset's side pill). There is no
 * floating top Menu button.
 */
final class PhoneShell {

    private static final String TAG = "KaraokeMachine";

    /** How long a page that did not load waits before it tries again. */
    private static final long RETRY_MS = 2000L;

    /** How often the shell polls Rust for Settings menu actions (install package / setup). */
    private static final long POLL_MS = 200L;

    private static final int TEXT_SP = 14;
    private static final int PAD_X_DP = 14;
    private static final int PAD_Y_DP = 6;
    private static final int RADIUS_DP = 16;
    private static final int MARGIN_DP = 8;

    /** The strip beside the open setup page that holds Close, so the button covers none of it. */
    private static final int RAIL_DP = 88;

    private static final String BUTTON_COLOR = "#1F6FEB";
    private static final String PAGE_COLOR = "#101418";

    private final MainActivity activity;
    private final FrameLayout layer;
    private final FrameLayout rail;
    private final Handler handler = new Handler(Looper.getMainLooper());
    private final Runnable poll = new Runnable() {
        @Override
        public void run() {
            if (activity.isFinishing() || activity.isDestroyed()) {
                return;
            }
            int action = MainActivity.takeShellAction();
            if (action == 1) {
                activity.choosePackage();
            } else if (action == 2) {
                showSetup();
            }
            handler.postDelayed(this, POLL_MS);
        }
    };

    /** The setup page, built on first use and kept, so it keeps its place between openings. */
    private WebView page;

    /** The setup page address on loopback, kept for retry on startup. */
    private String address;

    private boolean open;

    /**
     * Attaches the shell over the machine on phones, tablets, and headsets, and does nothing on a
     * television.
     *
     * <p>A television has a D-pad remote and never shows the Settings cog. Does not require
     * {@code FEATURE_TOUCHSCREEN} because a Meta Quest headset has no hardware touchscreen — its
     * controller rays and hand tracking drive the SDL toolbar as a pointer. Because the layer draws
     * nothing and takes no input until the setup page is opened, attaching on any non-TV device
     * costs nothing. Answers null where nothing was added, and every caller checks.
     */
    static PhoneShell attach(MainActivity activity) {
        UiModeManager modes = (UiModeManager) activity.getSystemService(Context.UI_MODE_SERVICE);
        if (modes != null
                && modes.getCurrentModeType() == Configuration.UI_MODE_TYPE_TELEVISION) {
            return null;
        }
        return new PhoneShell(activity);
    }

    private PhoneShell(MainActivity activity) {
        this.activity = activity;

        // One layer over the SDL surface, holding the setup page and its Close rail. It handles
        // no touch itself, so every touch reaches the SDL machine below until setup is opened.
        layer = new FrameLayout(activity);

        // The setup page's own controls fill its edges, so Close stands beside the page and not
        // on it. A phone held sideways has width to spare and little height.
        rail = new FrameLayout(activity);
        rail.setBackgroundColor(Color.parseColor(PAGE_COLOR));
        Button close = button(R.string.phone_close);
        close.setOnClickListener(v -> close());
        FrameLayout.LayoutParams inRail = new FrameLayout.LayoutParams(
                ViewGroup.LayoutParams.WRAP_CONTENT,
                ViewGroup.LayoutParams.WRAP_CONTENT,
                Gravity.TOP | Gravity.CENTER_HORIZONTAL);
        inRail.topMargin = dp(MARGIN_DP);
        rail.addView(close, inRail);
        rail.setVisibility(View.GONE);
        layer.addView(rail, new FrameLayout.LayoutParams(
                dp(RAIL_DP), ViewGroup.LayoutParams.MATCH_PARENT, Gravity.END));

        activity.addContentView(layer, new ViewGroup.LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.MATCH_PARENT));
        handler.postDelayed(poll, POLL_MS);
    }

    /**
     * Closes the embedded setup page if open, and answers whether it was.
     *
     * <p>Back closes setup before it leaves the machine, because leaving pauses the song.
     */
    boolean back() {
        if (open) {
            close();
            return true;
        }
        return false;
    }

    /** Shows the owner's setup page over the screen in the embedded WebView. */
    private void showSetup() {
        String target = Loopback.root(activity) + "admin";
        if (page == null) {
            address = target;
            page = page();
            FrameLayout.LayoutParams beside = new FrameLayout.LayoutParams(
                    ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.MATCH_PARENT);
            beside.rightMargin = dp(RAIL_DP);
            layer.addView(page, 0, beside);
        } else if (!target.equals(address)) {
            address = target;
            page.loadUrl(address);
        }
        page.setVisibility(View.VISIBLE);
        rail.setVisibility(View.VISIBLE);
        open = true;
    }

    private void close() {
        if (page != null) {
            page.setVisibility(View.GONE);
        }
        rail.setVisibility(View.GONE);
        open = false;
    }

    /**
     * The page at {@link #address}, retrying until the machine answers.
     *
     * <p>A link that leaves loopback opens in the browser, as it does in the remote's application.
     */
    @SuppressLint("SetJavaScriptEnabled")
    private WebView page() {
        WebView web = new WebView(activity);
        web.setBackgroundColor(Color.parseColor(PAGE_COLOR));
        // The setup page is htmx: it swaps fragments with script and keeps its preferences in storage.
        web.getSettings().setJavaScriptEnabled(true);
        web.getSettings().setDomStorageEnabled(true);
        web.setWebViewClient(new WebViewClient() {
            @Override
            public boolean shouldOverrideUrlLoading(WebView view, WebResourceRequest request) {
                Uri url = request == null ? null : request.getUrl();
                if (url == null || staysInside(url)) {
                    return false;
                }
                try {
                    activity.startActivity(new Intent(Intent.ACTION_VIEW, url));
                    return true;
                } catch (RuntimeException e) {
                    Log.w(TAG, "nothing can open " + url + "; loading it here instead", e);
                    return false;
                }
            }

            @Override
            public void onReceivedError(
                    WebView view, WebResourceRequest request, WebResourceError error) {
                if (request.isForMainFrame()) {
                    view.postDelayed(() -> view.loadUrl(address), RETRY_MS);
                }
            }
        });
        web.loadUrl(address);
        return web;
    }

    /** Whether a navigation belongs in the page: loopback, or a scheme with no host to judge. */
    private static boolean staysInside(Uri url) {
        String scheme = url.getScheme();
        if (!"http".equals(scheme) && !"https".equals(scheme)) {
            return true;
        }
        String host = url.getHost();
        return "127.0.0.1".equals(host) || "localhost".equals(host);
    }

    private Button button(int text) {
        Button button = new Button(activity);
        button.setText(text);
        button.setAllCaps(false);
        button.setTextSize(TypedValue.COMPLEX_UNIT_SP, TEXT_SP);
        button.setTextColor(Color.WHITE);
        button.setPadding(dp(PAD_X_DP), dp(PAD_Y_DP), dp(PAD_X_DP), dp(PAD_Y_DP));
        button.setMinHeight(0);
        button.setMinimumHeight(0);
        GradientDrawable shape = new GradientDrawable();
        shape.setCornerRadius(dp(RADIUS_DP));
        shape.setColor(Color.parseColor(BUTTON_COLOR));
        button.setBackground(shape);
        // A button takes focus from a D-pad or a keyboard by default, and the arrow keys then move
        // between buttons instead of reaching the machine's keypad.
        button.setFocusable(false);
        return button;
    }

    private int dp(int value) {
        return (int) TypedValue.applyDimension(
                TypedValue.COMPLEX_UNIT_DIP, value, activity.getResources().getDisplayMetrics());
    }
}
