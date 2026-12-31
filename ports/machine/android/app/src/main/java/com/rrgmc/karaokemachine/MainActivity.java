package com.rrgmc.karaokemachine;

import android.content.ClipData;
import android.content.Intent;
import android.content.pm.PackageManager;
import android.database.Cursor;
import android.media.AudioManager;
import android.net.Uri;
import android.os.Build;
import android.os.Bundle;
import android.provider.OpenableColumns;
import android.util.Log;

import org.libsdl.app.SDLActivity;

import java.io.File;
import java.io.FileOutputStream;
import java.io.IOException;
import java.io.InputStream;
import java.io.OutputStream;
import java.util.ArrayList;
import java.util.Collections;
import java.util.List;

/**
 * The activity Android launches.
 *
 * <p>Everything the machine does is Rust; this exists to tell SDL which libraries to load and to
 * turn a document somebody opened into a file the machine can read. {@link SDLActivity} does the
 * rest — it loads them, sets up JNI, and calls {@code SDL_main}, which {@code km-app}'s library
 * exports.
 */
public class MainActivity extends SDLActivity {

    private static final String TAG = "KaraokeMachine";

    /** What a package must be called to be one. Matched case-insensitively, as the machine does. */
    private static final String PACKAGE_EXTENSION = ".kmpkg";

    /**
     * Where an opened document is copied to, under the app's external files directory.
     *
     * <p>A sibling of {@code packages/} rather than a child of it, so a half-written copy is never
     * in a folder the machine scans. External rather than the cache directory for two reasons: it
     * is the same volume {@code packages/} is on, so the copy the Rust side makes afterwards does
     * not cross one, and the system reclaims a cache directory under pressure, which during a
     * multi-gigabyte copy is the worst moment for it.
     */
    private static final String STAGING_DIR = "incoming";

    /** The name a copy carries until it is whole, which is the rule the Rust side already follows. */
    private static final String PART_SUFFIX = ".part";

    /**
     * Who holds the sound, built once the native libraries are loaded.
     *
     * <p>Null until {@link #onCreate}, and every caller checks, because a machine that crashed
     * rather than played over somebody would be the worse of the two faults.
     */
    private AudioFocus focus;

    /**
     * What Android adds over the machine (embedded setup page and package picker bridge), or null
     * on a television. See {@link PhoneShell}.
     */
    private PhoneShell shell;

    /**
     * The request code for the package picker.
     *
     * <p>SDL's own file dialog arrives at {@link #onActivityResult} too, under a code it numbers
     * from zero. A code far above that keeps the two apart.
     */
    private static final int PICK_PACKAGE = 0x4B4D;

    /**
     * The native libraries to load, in dependency order.
     *
     * <p>Order matters and the defaults are wrong for us. {@code SDLActivity} would load
     * {@code SDL3} then {@code main}; our Rust library is {@code km_app}, because naming it
     * {@code karaokemachine} would collide with the desktop binary's output name and naming it
     * {@code main} says nothing.
     *
     * <p>{@code SDL3} comes first because {@code libkm_app.so} links against it, and
     * {@code SDL3_ttf} before it for the same reason. SDL registers its own JNI methods from
     * {@code JNI_OnLoad} when it loads, which is why the {@code Java_org_libsdl_app_*} symbols do
     * not need to be exported from anything.
     */
    @Override
    protected String[] getLibraries() {
        return new String[] {
            "SDL3",
            "SDL3_ttf",
            "km_app",
        };
    }

    /**
     * Takes the launch intent away from SDL before handing over, and handles it here instead.
     *
     * <p>This looks perverse and is not. {@code SDLActivity.onCreate} reads
     * {@code getIntent().getData().getPath()} and hands the result to {@code onNativeDropFile} by
     * itself. That is right for a {@code file:} URI and wrong for the {@code content:} URI every
     * file manager on this platform sends: the path of one is an opaque provider id such as
     * {@code /document/primary:Download/vol1.kmpkg}, which names nothing on disk, so the machine
     * would answer a successful open with a refusal about a file that is not there. Replacing the
     * intent with a bare {@code MAIN} is what stops that, and it keeps the vendored SDL Java stock,
     * which is what the next SDL upgrade wants.
     */
    @Override
    protected void onCreate(Bundle savedInstanceState) {
        Intent opened = getIntent();
        setIntent(new Intent(Intent.ACTION_MAIN));
        super.onCreate(savedInstanceState);
        // After the libraries are loaded, and before the thread the machine runs on: SDL starts
        // that one when the activity is resumed.
        sayWhoInstalled();
        // The volume keys move the music, not the ringer, whether or not a song is playing.
        setVolumeControlStream(AudioManager.STREAM_MUSIC);
        // After the libraries are loaded, because the listener it builds calls a native.
        focus = new AudioFocus(this);
        // After SDL has built its layout, because the controls go over it.
        shell = PhoneShell.attach(this);
        open(opened);
    }

    /**
     * Tells the machine who installed the app, so a copy from Google Play leaves updates to it.
     *
     * <p>A library that failed to load leaves SDL showing its own error, and the native is then
     * missing; that is logged rather than allowed to end the activity.
     */
    private void sayWhoInstalled() {
        try {
            nativeInstalledBy(installer());
        } catch (UnsatisfiedLinkError error) {
            Log.e(TAG, "the machine's library is not loaded; it was not told who installed it", error);
        }
    }

    /** Takes an installer's package name, or null. In {@code libkm_app.so}, {@code updates.rs}. */
    private static native void nativeInstalledBy(String installer);

    /**
     * The package name of whoever installed this app, or null where Android names nobody.
     *
     * <p>Google Play is {@code com.android.vending}. Which installers update the app themselves is
     * decided in Rust, by {@code km_updates::updated_by_store}, where a test covers it.
     */
    private String installer() {
        try {
            PackageManager packages = getPackageManager();
            if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.R) {
                return packages.getInstallSourceInfo(getPackageName()).getInstallingPackageName();
            }
            return packages.getInstallerPackageName(getPackageName());
        } catch (PackageManager.NameNotFoundException | IllegalArgumentException error) {
            Log.w(TAG, "Android does not say who installed this app", error);
            return null;
        }
    }

    /**
     * Closes the embedded setup page before Back leaves the machine.
     *
     * <p>Leaving takes the screen away, and the machine pauses its song when that happens. A singer
     * pressing Back on the setup page means "close this", and never "pause the song".
     */
    @Override
    public void onBackPressed() {
        if (shell != null && shell.back()) {
            return;
        }
        super.onBackPressed();
    }

    /**
     * Opens the system's file browser to choose a package. Called from {@link PhoneShell}.
     *
     * <p>The type is every type, because Android has no MIME entry for {@code .kmpkg}. The
     * extension check in {@link #stage} refuses anything else, as it does for a file opened from a
     * file manager.
     *
     * <p>The browser is an activity of its own, so the machine leaves the screen and pauses its
     * song while it is open. That is the rule for every trip away, and this one is no exception.
     */
    void choosePackage() {
        Intent intent = new Intent(Intent.ACTION_OPEN_DOCUMENT);
        intent.addCategory(Intent.CATEGORY_OPENABLE);
        intent.setType("*/*");
        intent.putExtra(Intent.EXTRA_ALLOW_MULTIPLE, true);
        try {
            startActivityForResult(intent, PICK_PACKAGE);
        } catch (RuntimeException error) {
            Log.e(TAG, "no file browser answers on this device", error);
        }
    }

    /**
     * The packages chosen in the file browser, staged as an opened document is.
     *
     * <p>A choice of several files arrives as clip data, and a choice of one may arrive as either.
     */
    @Override
    protected void onActivityResult(int requestCode, int resultCode, Intent data) {
        if (requestCode != PICK_PACKAGE) {
            super.onActivityResult(requestCode, resultCode, data);
            return;
        }
        if (resultCode != RESULT_OK || data == null) {
            return;
        }
        final List<Uri> uris = new ArrayList<>();
        ClipData clip = data.getClipData();
        if (clip != null) {
            for (int i = 0; i < clip.getItemCount(); i++) {
                Uri uri = clip.getItemAt(i).getUri();
                if (uri != null) {
                    uris.add(uri);
                }
            }
        } else if (data.getData() != null) {
            uris.add(data.getData());
        }
        if (uris.isEmpty()) {
            return;
        }
        new Thread(() -> stage(uris), "km-stage-package").start();
    }

    /**
     * Gives the sound back on the way out.
     *
     * <p>The system reclaims focus from a dead process anyway. Doing it here is what makes the next
     * application's turn immediate rather than a moment later.
     */
    @Override
    protected void onDestroy() {
        if (focus != null) {
            focus.abandon();
        }
        super.onDestroy();
    }

    /**
     * Asks Android for the sound. Called from Rust, on the machine's watchdog thread.
     *
     * <p>Named without a prefix because {@link android.app.Activity} has nothing of the name, and
     * called by name from JNI: the Rust side looks the method up on this object rather than on a
     * class it found, because {@code FindClass} on a thread the JVM did not start cannot see an
     * application's own classes.
     */
    public boolean requestAudioFocus() {
        return focus != null && focus.request();
    }

    /**
     * Gives the sound back. Called from Rust, on the machine's watchdog thread.
     *
     * <p>Answers a boolean it always sets true, so that one helper on the Rust side calls both this
     * and {@link #requestAudioFocus()}.
     */
    public boolean abandonAudioFocus() {
        if (focus != null) {
            focus.abandon();
        }
        return true;
    }

    /**
     * A second package opened while the machine is already running.
     *
     * <p>The activity is {@code singleInstance}, so this is where that arrives rather than at a new
     * {@code onCreate}, and SDL overrides nothing here — without this the machine would answer the
     * second document by coming to the front and doing nothing.
     */
    @Override
    protected void onNewIntent(Intent intent) {
        super.onNewIntent(intent);
        open(intent);
    }

    /** Stages the document an intent names, if it names one, on a thread of its own. */
    private void open(Intent intent) {
        if (intent == null || !Intent.ACTION_VIEW.equals(intent.getAction())) {
            return;
        }
        final Uri uri = intent.getData();
        if (uri == null) {
            return;
        }
        // Copying a package is seconds at best and minutes at worst, and the main thread is the one
        // drawing the machine.
        new Thread(() -> stage(Collections.singletonList(uri)), "km-stage-package").start();
    }

    /**
     * Copies opened documents somewhere the machine can read, then hands each over.
     *
     * <p>Through {@link #nativeOpen}, not SDL's drop event: SDL discards a drop sent before
     * {@code SDL_Init}, and on a cold start from a file manager this runs while the machine is still
     * starting. The Rust side queues the path and its display loop takes it the way it takes a
     * dropped file: copied into the packages folder under the name its manifest implies, installed,
     * and said on the screen.
     *
     * <p>The folder is swept once for the whole choice. A sweep before each file would delete the
     * copy before it, which the machine's installer may not have reached yet.
     */
    private void stage(List<Uri> uris) {
        File dir = getExternalFilesDir(STAGING_DIR);
        if (dir == null) {
            Log.e(TAG, "no external files directory; a package cannot be staged");
            return;
        }
        sweep(dir);
        for (Uri uri : uris) {
            stageOne(dir, uri);
        }
    }

    /** Copies one document into the swept staging folder and hands it over. */
    private void stageOne(File dir, Uri uri) {
        String name = displayName(uri);
        File staged = new File(dir, name);
        // Two chosen files can share a name in two folders. The second copy takes a numbered name,
        // so it does not replace the first before the machine has read it.
        for (int n = 2; staged.exists(); n++) {
            staged = new File(dir, n + "-" + name);
        }
        // Refused on its name, before a byte is read, which is what the machine does with a dropped
        // file that is not a package anywhere else. The filter above is broad enough to be offered
        // any unknown binary, so this is the ordinary case and not the odd one, and copying a
        // gigabyte to find out is the thing worth not doing. The path handed over does not exist,
        // and needs not: the refusal is on the extension and never opens it.
        if (!name.toLowerCase().endsWith(PACKAGE_EXTENSION)) {
            handOver(staged);
            return;
        }

        File part = new File(dir, staged.getName() + PART_SUFFIX);
        try (InputStream in = getContentResolver().openInputStream(uri);
                OutputStream out = new FileOutputStream(part)) {
            if (in == null) {
                Log.e(TAG, "the provider gave nothing to read for " + uri);
                return;
            }
            byte[] buffer = new byte[64 * 1024];
            int read;
            while ((read = in.read(buffer)) > 0) {
                out.write(buffer, 0, read);
            }
        } catch (IOException | SecurityException | IllegalArgumentException error) {
            Log.e(TAG, "a package could not be read out of " + uri, error);
            part.delete();
            return;
        }
        if (!part.renameTo(staged)) {
            Log.e(TAG, "a staged package could not be named " + staged);
            part.delete();
            return;
        }
        handOver(staged);
    }

    /**
     * Gives the machine a staged path, on any thread.
     *
     * <p>A library that failed to load leaves SDL showing its own error, and the native is then
     * missing; that is logged rather than allowed to take the staging thread down with the app.
     */
    private static void handOver(File staged) {
        try {
            nativeOpen(staged.getAbsolutePath());
        } catch (UnsatisfiedLinkError error) {
            Log.e(TAG, "the machine's library is not loaded; " + staged + " was not handed over", error);
        }
    }

    /** Queues a path for the machine's display loop. In {@code libkm_app.so}, {@code opened.rs}. */
    private static native void nativeOpen(String path);

    /**
     * Asks the machine's display loop to open the native Songs panel, on any thread.
     *
     * <p>Called by {@code ImmersiveActivity} on headsets. Safe if {@code libkm_app.so} has not
     * finished loading yet.
     */
    static void openSongs() {
        try {
            nativeOpenSongs();
        } catch (UnsatisfiedLinkError error) {
            Log.e(TAG, "the machine's library is not loaded; Songs panel was not opened", error);
        }
    }

    /** Asks the display loop to open the Songs panel. In {@code libkm_app.so}, {@code opened.rs}. */
    private static native void nativeOpenSongs();

    /**
     * Takes the next pending shell action requested by the SDL bottom toolbar Settings menu:
     * {@code 0} = none, {@code 1} = install package, {@code 2} = open setup page.
     */
    static int takeShellAction() {
        try {
            return nativeTakeShellAction();
        } catch (UnsatisfiedLinkError error) {
            return 0;
        }
    }

    /** Polls the next pending shell action. In {@code libkm_app.so}, {@code opened.rs}. */
    private static native int nativeTakeShellAction();

    /**
     * Empties the staging folder.
     *
     * <p>The side that makes this copy is the side that removes it: the machine never deletes a
     * dropped file, because a file somebody dragged belongs to them, and a copy made here belongs
     * to nobody. Run before each stage rather than after, so a file left behind by an install that
     * did not finish goes at the next one instead of sitting on the volume until the app is
     * uninstalled.
     */
    private void sweep(File dir) {
        File[] leftovers = dir.listFiles();
        if (leftovers == null) {
            return;
        }
        for (File leftover : leftovers) {
            if (leftover.isFile() && !leftover.delete()) {
                Log.w(TAG, "a staged file could not be removed: " + leftover);
            }
        }
    }

    /**
     * What the document is called, as its provider says.
     *
     * <p>The name matters twice: the machine refuses anything not ending in {@code .kmpkg} before
     * reading it, and the band it draws names the file. A provider that answers nothing leaves the
     * URI's last segment, which for a {@code content:} URI is usually an id and will be refused —
     * correctly, since a document with no name is not a package anybody chose.
     *
     * <p>Separators are taken out rather than escaped. A display name is a string a provider hands
     * over, and one carrying a {@code /} would put the copy somewhere this method did not choose.
     */
    private String displayName(Uri uri) {
        String name = null;
        try (Cursor cursor = getContentResolver().query(uri, null, null, null, null)) {
            if (cursor != null && cursor.moveToFirst()) {
                int column = cursor.getColumnIndex(OpenableColumns.DISPLAY_NAME);
                if (column >= 0 && !cursor.isNull(column)) {
                    name = cursor.getString(column);
                }
            }
        } catch (RuntimeException error) {
            Log.w(TAG, "the provider would not say what " + uri + " is called", error);
        }
        if (name == null) {
            name = uri.getLastPathSegment();
        }
        if (name == null || name.isEmpty()) {
            return "package";
        }
        return name.replace('/', '_').replace('\\', '_');
    }
}
