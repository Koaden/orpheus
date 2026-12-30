package app.orpheus.player

import android.app.Activity
import app.tauri.annotation.Command
import app.tauri.annotation.InvokeArg
import app.tauri.annotation.TauriPlugin
import app.tauri.plugin.Channel
import app.tauri.plugin.Invoke
import app.tauri.plugin.JSObject
import app.tauri.plugin.Plugin
import com.chaquo.python.Python
import com.chaquo.python.android.AndroidPlatform
import java.util.concurrent.Executors

/** Tracks resolved ahead, plus the listener and the radio. */
private const val PYTHON_THREADS = 6

@InvokeArg
class AskArgs {
    lateinit var request: String
}

@InvokeArg
class PlayArgs {
    lateinit var url: String
    lateinit var title: String
    lateinit var artist: String
    var cover: String? = null
    var from: Long = 0
}

@InvokeArg
class SeekArgs {
    var milliseconds: Long = 0
}

@InvokeArg
class WatchSkipsArgs {
    lateinit var onSkip: Channel
}

/** The two things Rust cannot do on Android: run yt-dlp and play audio. */
@TauriPlugin
class OrpheusPlugin(private val activity: Activity) : Plugin(activity) {
    private val python = Executors.newFixedThreadPool(PYTHON_THREADS)

    private val worker by lazy {
        if (!Python.isStarted()) {
            Python.start(AndroidPlatform(activity.applicationContext))
        }
        Python.getInstance().getModule("worker")
    }

    /** Only touched from the main thread. */
    private val music by lazy { Music.of(activity) }

    init {
        // Loads yt-dlp now, so that the first request does not pay for it.
        python.execute { runCatching { worker } }
    }

    @Command
    fun ask(invoke: Invoke) {
        val request = invoke.parseArgs(AskArgs::class.java).request
        python.execute {
            try {
                val answer = worker.callAttr("answer_line", request).toString()
                invoke.resolve(JSObject().put("answer", answer))
            } catch (error: Throwable) {
                invoke.reject("Python failed: ${error.message}")
            }
        }
    }

    @Command
    fun play(invoke: Invoke) {
        val track = invoke.parseArgs(PlayArgs::class.java)
        activity.runOnUiThread {
            music.play(track.url, track.title, track.artist, track.cover, track.from)
            invoke.resolve(JSObject())
        }
    }

    @Command
    fun togglePause(invoke: Invoke) {
        activity.runOnUiThread {
            if (music.togglePause()) {
                invoke.resolve(JSObject())
            } else {
                invoke.reject("nothing is playing")
            }
        }
    }

    @Command
    fun stop(invoke: Invoke) {
        activity.runOnUiThread {
            music.stop()
            invoke.resolve(JSObject())
        }
    }

    @Command
    fun interrupt(invoke: Invoke) {
        activity.runOnUiThread {
            music.interrupt()
            invoke.resolve(JSObject())
        }
    }

    @Command
    fun status(invoke: Invoke) {
        activity.runOnUiThread {
            invoke.resolve(JSObject().put("status", music.status()).put("paused", music.paused()))
        }
    }

    @Command
    fun position(invoke: Invoke) {
        activity.runOnUiThread {
            invoke.resolve(JSObject().put("milliseconds", music.position()))
        }
    }

    @Command
    fun seek(invoke: Invoke) {
        val milliseconds = invoke.parseArgs(SeekArgs::class.java).milliseconds
        activity.runOnUiThread {
            if (music.seek(milliseconds)) {
                invoke.resolve(JSObject())
            } else {
                invoke.reject("nothing is playing")
            }
        }
    }

    @Command
    fun watchSkips(invoke: Invoke) {
        val onSkip = invoke.parseArgs(WatchSkipsArgs::class.java).onSkip
        activity.runOnUiThread {
            music.onSkip = { to -> onSkip.send(JSObject().put("to", to)) }
            invoke.resolve(JSObject())
        }
    }
}
