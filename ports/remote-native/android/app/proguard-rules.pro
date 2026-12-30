# JNA finds its own classes by name from native code, and its archive brings no rules.
-keep class com.sun.jna.** { *; }
-dontwarn java.awt.**

# The bindings are called from native code, and JNA reads their fields and methods by name.
-keep class com.rrgmc.karaokemachine.remotenative.core.** { *; }
