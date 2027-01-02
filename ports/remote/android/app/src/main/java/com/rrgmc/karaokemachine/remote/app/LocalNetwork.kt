package com.rrgmc.karaokemachine.remotenative.app

import android.content.Context
import android.content.pm.PackageManager
import android.net.Uri
import android.net.wifi.WifiManager
import android.os.Build
import android.provider.Settings
import android.content.Intent

/** What the app needs from Android to find a machine: the person's permission and a multicast lock. */
class LocalNetwork(private val context: Context) {
    /**
     * Without it, Android drops every multicast packet that arrives, and a search finds nothing and
     * reports no error. It costs battery, so it is held only while the app is on the screen.
     */
    private val lock = context.getSystemService(WifiManager::class.java)
        .createMulticastLock("km-remote-native").apply { setReferenceCounted(false) }

    fun hear() = lock.acquire()

    fun stopHearing() = lock.release()

    /** Whether the person allows the home network. Android asks since version 17. */
    val isAllowed: Boolean
        get() = Build.VERSION.SDK_INT < FIRST_THAT_ASKS ||
            context.checkSelfPermission(PERMISSION) == PackageManager.PERMISSION_GRANTED

    /** The page of the system's settings where the person turns it on. */
    fun openSettings() = context.startActivity(
        Intent(Settings.ACTION_APPLICATION_DETAILS_SETTINGS, Uri.fromParts("package", context.packageName, null))
            .addFlags(Intent.FLAG_ACTIVITY_NEW_TASK),
    )

    companion object {
        const val PERMISSION = "android.permission.ACCESS_LOCAL_NETWORK"
        private const val FIRST_THAT_ASKS = 37
    }
}
