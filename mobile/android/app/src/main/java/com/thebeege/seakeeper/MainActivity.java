package com.thebeege.seakeeper;

import android.os.Build;
import android.view.Window;
import android.view.WindowInsets;
import android.view.WindowInsetsController;

import com.google.androidgamesdk.GameActivity;

public class MainActivity extends GameActivity {
    static {
        System.loadLibrary("sea_keeper");
    }

    @Override
    public void onWindowFocusChanged(boolean hasFocus) {
        super.onWindowFocusChanged(hasFocus);

        if (hasFocus) {
            hideSystemUi();
        }
    }

    // Full screen: the game draws under the status and navigation bars, which stay hidden
    // until a swipe from the edge shows them for a moment. WindowInsetsController is in
    // every Android the app runs on (minSdk 31) and replaces the deprecated
    // setSystemUiVisibility flags.
    private void hideSystemUi() {
        Window window = getWindow();
        if (Build.VERSION.SDK_INT < Build.VERSION_CODES.VANILLA_ICE_CREAM) {
            drawUnderSystemBars(window);
        }
        WindowInsetsController controller = window.getInsetsController();
        if (controller != null) {
            controller.hide(WindowInsets.Type.systemBars());
            controller.setSystemBarsBehavior(
                    WindowInsetsController.BEHAVIOR_SHOW_TRANSIENT_BARS_BY_SWIPE);
        }
    }

    // Android 15 and later always draw apps edge to edge (targetSdk 35+), and deprecate this
    // switch; older versions still need it.
    @SuppressWarnings("deprecation")
    private static void drawUnderSystemBars(Window window) {
        window.setDecorFitsSystemWindows(false);
    }
}
