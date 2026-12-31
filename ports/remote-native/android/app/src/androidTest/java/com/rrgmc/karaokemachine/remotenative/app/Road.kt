package com.rrgmc.karaokemachine.remotenative.app

import java.io.Closeable
import java.io.IOException
import java.net.InetAddress
import java.net.InetSocketAddress
import java.net.ServerSocket
import java.net.Socket
import java.util.concurrent.CopyOnWriteArrayList
import kotlin.concurrent.thread

/**
 * The way from the app to the machine, which a test can cut and mend. It listens on the device's own
 * loopback address and passes every byte on to [machine], such as `10.0.2.2:8251`.
 */
class Road(private val machine: String) : Closeable {
    private val loopback = InetAddress.getByName("127.0.0.1")
    private val open = CopyOnWriteArrayList<Closeable>()
    private var port = 0

    init {
        mend()
    }

    /** What the app is told to connect to. */
    val address get() = "127.0.0.1:$port"

    /** Nobody answers from here on, and every open connection ends, as with a machine that is switched off. */
    fun cut() {
        open.forEach(Closeable::close)
        open.clear()
    }

    fun mend() {
        val door = ServerSocket().apply {
            reuseAddress = true
            bind(InetSocketAddress(loopback, port))
        }
        port = door.localPort
        open += door
        thread(isDaemon = true) {
            untilClosed { while (true) join(door.accept()) }
        }
    }

    override fun close() = cut()

    private fun join(near: Socket) {
        open += near
        thread(isDaemon = true) {
            untilClosed {
                val (host, port) = machine.split(':')
                val far = Socket(host, port.toInt())
                open += far
                thread(isDaemon = true) { pass(far, near) }
                pass(near, far)
            }
        }
    }

    private fun pass(from: Socket, to: Socket) = untilClosed {
        from.use { to.use { from.getInputStream().copyTo(to.getOutputStream()) } }
    }

    private fun untilClosed(work: () -> Unit) {
        try {
            work()
        } catch (_: IOException) {
        }
    }
}
