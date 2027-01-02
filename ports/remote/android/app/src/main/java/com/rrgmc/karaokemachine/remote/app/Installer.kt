package com.rrgmc.karaokemachine.remotenative.app

import android.content.Context
import android.content.pm.PackageManager
import android.os.Build
import android.util.Log

/**
 * The name of whatever installed this app, or null where Android names nobody. Google Play is
 * `com.android.vending`. Which installers update the app themselves is decided in Rust, by
 * `km_updates::updated_by_store`, where a test covers it.
 */
fun Context.installer(): String? = try {
    if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.R) {
        packageManager.getInstallSourceInfo(packageName).installingPackageName
    } else {
        @Suppress("DEPRECATION")
        packageManager.getInstallerPackageName(packageName)
    }
} catch (unknown: PackageManager.NameNotFoundException) {
    null.also { Log.w("km-native", "Android does not say who installed this app", unknown) }
} catch (unknown: IllegalArgumentException) {
    null.also { Log.w("km-native", "Android does not say who installed this app", unknown) }
}
