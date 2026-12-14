package dev.nathanschroeder.overslop;

import android.annotation.SuppressLint;
import android.app.Activity;
import android.content.SharedPreferences;
import android.graphics.Color;
import android.media.AudioAttributes;
import android.media.AudioFormat;
import android.media.AudioTrack;
import android.os.Build;
import android.os.Bundle;
import android.os.Process;
import android.util.Log;
import android.view.Choreographer;
import android.view.DisplayCutout;
import android.view.Gravity;
import android.view.MotionEvent;
import android.view.Surface;
import android.view.SurfaceHolder;
import android.view.SurfaceView;
import android.view.View;
import android.view.WindowInsets;
import android.view.WindowInsetsController;
import android.view.WindowManager;
import android.widget.FrameLayout;
import android.widget.ImageView;
import android.widget.TextView;
import java.nio.ByteBuffer;
import java.nio.ByteOrder;
import java.util.concurrent.ThreadLocalRandom;

/** Android owns the surface, finger IDs and audio device. The game runs in Rust. */
public final class Game extends Activity implements SurfaceHolder.Callback, Choreographer.FrameCallback {
    static { System.loadLibrary("overslop"); }
    private static native long create(int entry, long preferences);
    private static native void viewport(long game, Surface attach, int width, int height,
        int viewWidth, int viewHeight, int left, int top, int right, int bottom);
    private static native void detach(long game);
    private static native void foreground(long game, boolean on);
    private static native void touch(long game, int id, int phase, float x, float y);
    private static native void back(long game);
    private static native void frame(long game, long nanos);
    private static native long settings(long game);
    private static native long frames(long game);
    private static native boolean hasRun(long game);
    private static native int status(long game);
    private static native String message(long game);
    private static native void samples(long game, ByteBuffer pcm);
    private static native void destroy(long game);

    private static final String TAG = "OVERSLOP";
    private static final int BACKGROUND = Color.rgb(16, 24, 34);
    private long game, saved, lastFrames, lastTime;
    private SharedPreferences preferences;
    private FrameLayout root, splash;
    private SurfaceView view;
    private boolean attached, playing, failed;
    private int width, height, left, top, right, bottom;
    private Thread output;
    private volatile boolean sounding;

    @Override protected void onCreate(Bundle state) {
        super.onCreate(state);
        getWindow().addFlags(WindowManager.LayoutParams.FLAG_KEEP_SCREEN_ON);
        if (Build.VERSION.SDK_INT >= 30) getWindow().setDecorFitsSystemWindows(false);
        root = new FrameLayout(this);
        root.setBackgroundColor(BACKGROUND);
        view = new SurfaceView(this) {
            @Override public boolean onTouchEvent(MotionEvent event) { return input(event); }
            @Override public boolean performClick() { return super.performClick(); }
        };
        view.setContentDescription("OVERSLOP game");
        root.addView(view, new FrameLayout.LayoutParams(-1, -1, Gravity.CENTER));
        // A foldable or multi-window desktop may supply a square or portrait
        // window even in a landscape game. Keep every thumb target on screen.
        root.addOnLayoutChangeListener((v, l, t, r, b, pl, pt, pr, pb) -> {
            int h = Math.min(b - t, (r - l) * 3 / 4);
            if (h > 0 && view.getLayoutParams().height != h) {
                view.setLayoutParams(new FrameLayout.LayoutParams(-1, h, Gravity.CENTER));
            }
        });
        // The SurfaceView can present the title before the next UI callback.
        // Reveal it in one step when the native renderer reports its first frame.
        splash = new FrameLayout(this);
        splash.setBackgroundColor(BACKGROUND);
        ImageView badge = new ImageView(this);
        badge.setImageResource(R.drawable.mark);
        int side = Math.round(172 * getResources().getDisplayMetrics().density);
        splash.addView(badge, new FrameLayout.LayoutParams(side, side, Gravity.CENTER));
        root.addView(splash);
        setContentView(root);
        preferences = getSharedPreferences("controls", MODE_PRIVATE);
        saved = preferences.getLong("v1", 0);
        game = create(ThreadLocalRandom.current().nextInt(8), saved);
        if (game == 0) {
            fail("Vulkan unavailable. fix: use a Vulkan device");
            return;
        }
        if (Build.VERSION.SDK_INT >= 33) {
            getOnBackInvokedDispatcher().registerOnBackInvokedCallback(
                android.window.OnBackInvokedDispatcher.PRIORITY_DEFAULT, this::navigateBack);
        }
        view.getHolder().addCallback(this);
        view.addOnLayoutChangeListener((v, l, t, r, b, pl, pt, pr, pb) -> {
            if (r - l != pr - pl || b - t != pb - pt) {
                int w = r - l, h = b - t;
                if (w == 0 || h == 0) return;
                // Only the rendering surface is scaled. Gestures stay in view pixels.
                float cap = getResources().getConfiguration().smallestScreenWidthDp >= 600 ? 1200 : 960;
                float scale = Math.min(1f, Math.min(cap / h, 2304f / w));
                view.getHolder().setFixedSize(Math.round(w * scale), Math.round(h * scale));
                layout(false);
            }
        });
        view.setOnApplyWindowInsetsListener((v, insets) -> {
            DisplayCutout cut = insets.getDisplayCutout();
            int l = cut == null ? 0 : cut.getSafeInsetLeft();
            int t = cut == null ? 0 : cut.getSafeInsetTop();
            int r = cut == null ? 0 : cut.getSafeInsetRight();
            int b = cut == null ? 0 : cut.getSafeInsetBottom();
            if (Build.VERSION.SDK_INT >= 29) b = Math.max(b, insets.getMandatorySystemGestureInsets().bottom);
            if (left != l || top != t || right != r || bottom != b) {
                left = l;
                top = t;
                right = r;
                bottom = b;
                layout(false);
            }
            return insets;
        });
    }

    @Override public void onWindowFocusChanged(boolean focused) {
        super.onWindowFocusChanged(focused);
        if (!focused) return;
        if (Build.VERSION.SDK_INT >= 30) {
            WindowInsetsController bars = getWindow().getInsetsController();
            bars.setSystemBarsBehavior(WindowInsetsController.BEHAVIOR_SHOW_TRANSIENT_BARS_BY_SWIPE);
            bars.hide(WindowInsets.Type.systemBars());
        } else {
            getWindow().getDecorView().setSystemUiVisibility(View.SYSTEM_UI_FLAG_IMMERSIVE_STICKY
                | View.SYSTEM_UI_FLAG_FULLSCREEN | View.SYSTEM_UI_FLAG_HIDE_NAVIGATION
                | View.SYSTEM_UI_FLAG_LAYOUT_STABLE | View.SYSTEM_UI_FLAG_LAYOUT_FULLSCREEN
                | View.SYSTEM_UI_FLAG_LAYOUT_HIDE_NAVIGATION);
        }
    }

    @Override public void surfaceCreated(SurfaceHolder holder) {}
    @Override public void surfaceChanged(SurfaceHolder holder, int format, int w, int h) {
        width = w;
        height = h;
        layout(!attached);
    }
    private void layout(boolean renew) {
        if (failed || game == 0 || width <= 0 || height <= 0 ||
                view.getWidth() <= 0 || view.getHeight() <= 0) return;
        Surface surface = view.getHolder().getSurface();
        if (!surface.isValid()) return;
        viewport(game, renew || !attached ? surface : null, width, height,
            view.getWidth(), view.getHeight(), left, top, right, bottom);
        attached = true;
    }
    @Override public void surfaceDestroyed(SurfaceHolder holder) {
        if (attached) detach(game);
        attached = false;
        width = height = 0;
    }

    private boolean input(MotionEvent e) {
        if (!playing || !attached || failed) return false;
        int action = e.getActionMasked();
        int p = e.getActionIndex();
        switch (action) {
            case MotionEvent.ACTION_DOWN:
            case MotionEvent.ACTION_POINTER_DOWN:
                touch(game, e.getPointerId(p), 0, e.getX(p), e.getY(p));
                break;
            case MotionEvent.ACTION_MOVE:
            case MotionEvent.ACTION_CANCEL:
                for (int i = 0; i < e.getPointerCount(); i++) {
                    touch(game, e.getPointerId(i), action == MotionEvent.ACTION_MOVE ? 1 : 3, e.getX(i), e.getY(i));
                }
                break;
            case MotionEvent.ACTION_UP:
            case MotionEvent.ACTION_POINTER_UP:
                // Palm rejection can cancel one finger while the others stay down.
                boolean canceled = (e.getFlags() & MotionEvent.FLAG_CANCELED) != 0;
                touch(game, e.getPointerId(p), canceled ? 3 : 2, e.getX(p), e.getY(p));
                break;
        }
        return true;
    }

    @Override public void doFrame(long now) {
        if (!playing) return;
        if (attached) {
            int state = status(game);
            if (state < 0) {
                fail(message(game));
                return;
            } else if (state == 2) {
                layout(true);
            } else if (state == 1 && splash != null) {
                Log.i(TAG, message(game) + " " + width + "x" + height);
                root.removeView(splash);
                splash = null;
            }
            frame(game, now);
            save();
            if (BuildConfig.DEBUG && now - lastTime >= 2_000_000_000L) {
                long current = frames(game);
                if (lastTime != 0 && current > lastFrames + 1)
                    Log.d(TAG, Math.round((current - lastFrames) * 1e9 / (now - lastTime)) + " fps");
                lastFrames = current;
                lastTime = now;
            }
        }
        Choreographer.getInstance().postFrameCallback(this);
    }

    private void fail(String reason) {
        failed = true;
        stop();
        Log.e(TAG, reason);
        TextView error = new TextView(this);
        error.setTextColor(Color.WHITE);
        error.setBackgroundColor(BACKGROUND);
        error.setGravity(Gravity.CENTER);
        error.setText(reason);
        root.addView(error);
    }

    private void navigateBack() {
        if (game == 0 || failed || !hasRun(game)) finish();
        else back(game);
    }
    // API 33+ registers the platform dispatcher in onCreate. Earlier Android
    // versions still dispatch the hardware button through this method.
    @SuppressLint("GestureBackNavigation")
    @Override public void onBackPressed() { navigateBack(); }
    @Override protected void onResume() {
        super.onResume();
        if (game == 0 || playing || failed) return;
        playing = sounding = true;
        lastTime = 0;
        foreground(game, true);
        Choreographer.getInstance().postFrameCallback(this);
        output = new Thread(this::audio, "OVERSLOP audio");
        output.start();
    }

    private void save() {
        long prefs = settings(game);
        if (prefs != saved) {
            preferences.edit().putLong("v1", prefs).apply();
            saved = prefs;
        }
    }
    private void stop() {
        if (!playing) return;
        playing = sounding = false;
        Choreographer.getInstance().removeFrameCallback(this);
        foreground(game, false);
        save();
        // Never release the Rust object until the last audio callback has finished.
        boolean interrupted = false;
        while (output.isAlive()) {
            try { output.join(); }
            catch (InterruptedException e) { interrupted = true; }
        }
        if (interrupted) Thread.currentThread().interrupt();
        output = null;
    }
    @Override protected void onPause() {
        stop();
        super.onPause();
    }
    @Override protected void onDestroy() {
        stop();
        view.getHolder().removeCallback(this);
        if (attached) surfaceDestroyed(view.getHolder());
        destroy(game);
        game = 0;
        super.onDestroy();
    }

    private void audio() {
        Process.setThreadPriority(Process.THREAD_PRIORITY_AUDIO);
        int stereo = AudioFormat.CHANNEL_OUT_STEREO;
        int format = AudioFormat.ENCODING_PCM_FLOAT;
        int size = AudioTrack.getMinBufferSize(48000, stereo, format);
        AudioTrack track = null;
        try {
            track = new AudioTrack.Builder()
                .setAudioAttributes(new AudioAttributes.Builder().setUsage(AudioAttributes.USAGE_GAME).build())
                .setAudioFormat(new AudioFormat.Builder().setEncoding(format).setSampleRate(48000)
                    .setChannelMask(stereo).build())
                .setPerformanceMode(AudioTrack.PERFORMANCE_MODE_LOW_LATENCY)
                .setBufferSizeInBytes(Math.max(size, 800 * 8 * 2))
                .build();
            ByteBuffer pcm = ByteBuffer.allocateDirect(400 * 8).order(ByteOrder.nativeOrder());
            track.play();
            Log.i(TAG, "48 kHz stereo");
            while (sounding) {
                pcm.clear();
                samples(game, pcm);
                while (sounding && pcm.hasRemaining()) {
                    if (track.write(pcm, pcm.remaining(), AudioTrack.WRITE_BLOCKING) < 0) return;
                }
            }
        } catch (IllegalArgumentException | IllegalStateException | UnsupportedOperationException error) {
            Log.w(TAG, "Audio output unavailable", error);
        } finally {
            if (track != null) track.release();
        }
    }
}
