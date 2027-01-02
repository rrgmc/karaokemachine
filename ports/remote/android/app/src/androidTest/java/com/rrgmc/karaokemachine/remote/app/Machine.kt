package com.rrgmc.karaokemachine.remotenative.app

import java.net.Socket
import java.util.UUID
import org.json.JSONArray
import org.json.JSONObject

/**
 * The karaoke machine of a test, asked over its API as another phone does. [place] is `host:port`.
 *
 * It writes to the socket itself: Android lets no app call plain HTTP through its own classes unless the
 * manifest allows it, and the app's calls are the Rust core's.
 */
class Machine(private val place: String) {
    /**
     * Gives the machine the [HOST_CODE], and a venue's queue: one song for each singer, and the rest wait.
     * A real machine in a trial has both already, and another owner's password.
     */
    fun takeHostCode() {
        val hasCode = call("GET", "/access").optBoolean("host_code")
        if (hasCode && call("GET", "/singers/rules").optString("queue_order") == "turns") return
        call("PUT", "/admin/access/host-code", JSONObject(mapOf("code" to HOST_CODE)), owner())
        queueSongs("turns")
    }

    /** Empties the evening, and queues each song at once again, because the next test has the same machine. */
    fun endTheEvening() {
        call("POST", "/evening/reset", token = logIn("/login", HOST_CODE))
        queueSongs("arrival")
    }

    /** An evening with a queue, two guests, and requests that wait for a turn. */
    fun startAnEvening() {
        takeHostCode()
        val songs = call("GET", "/songs?limit=20").getJSONArray("songs")
        for ((name, first) in listOf("Ana" to 0, "Beto" to 3)) {
            // The guest is there already when another look is pictured.
            val guest = try {
                guest(name)
            } catch (_: Refused) {
                continue
            }
            for (index in first until first + 3) ask(guest, songs.getJSONObject(index).getString("number"))
        }
    }

    /** A guest on another phone. */
    data class Guest(val id: Long, val token: String)

    fun guest(name: String): Guest {
        val device = UUID.randomUUID().toString()
        val answer = call("POST", "/singers", JSONObject(mapOf("device" to device, "name" to name)))
        return Guest(answer.getJSONObject("singer").getLong("id"), answer.getString("token"))
    }

    fun ask(guest: Guest, number: String) {
        val request = mapOf("singer" to guest.id, "token" to guest.token, "number" to number)
        call("POST", "/requests", JSONObject(request))
    }

    class Refused(message: String) : Exception(message)

    fun call(method: String, path: String, body: JSONObject? = null, token: String? = null): JSONObject {
        val sent = body?.toString().orEmpty().encodeToByteArray()
        val head = buildString {
            // Version 1.0, so that the answer comes in one piece and ends with the connection.
            append("$method /api/v1$path HTTP/1.0\r\nHost: $place\r\nContent-Length: ${sent.size}\r\n")
            if (body != null) append("Content-Type: application/json\r\n")
            if (token != null) append("Authorization: Bearer $token\r\n")
            append("\r\n")
        }
        val (host, port) = place.split(':')
        val answer = Socket(host, port.toInt()).use { socket ->
            socket.soTimeout = 10_000
            socket.getOutputStream().apply {
                write(head.encodeToByteArray() + sent)
                flush()
            }
            socket.getInputStream().readBytes().decodeToString()
        }
        val status = answer.substringAfter(' ').substringBefore(' ').toIntOrNull() ?: 0
        val text = answer.substringAfter("\r\n\r\n").trim()
        if (status !in 200..299) throw Refused("$method $path: $status $text")
        return when {
            text.startsWith("{") -> JSONObject(text)
            text.startsWith("[") -> JSONObject().put("items", JSONArray(text))
            else -> JSONObject()
        }
    }

    private fun queueSongs(order: String) {
        val rules = call("GET", "/singers/rules").put("queue_order", order)
        call("PUT", "/admin/singers/rules", rules, owner())
    }

    /** The password of `km-api`'s double. */
    private fun owner() = logIn("/admin/login", "test-owner")

    private fun logIn(path: String, password: String): String =
        call("POST", path, JSONObject(mapOf("password" to password))).getString("token")

    companion object {
        const val HOST_CODE = "for-one-night"
    }
}
