package app.orpheus.player

import android.app.Activity
import androidx.media3.common.AudioAttributes
import androidx.media3.common.C
import androidx.media3.common.MediaItem
import androidx.media3.common.Player
import androidx.media3.exoplayer.ExoPlayer
import app.tauri.annotation.Command
import app.tauri.annotation.InvokeArg
import app.tauri.annotation.TauriPlugin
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
    private val player by lazy {
        val music = AudioAttributes.Builder()
            .setUsage(C.USAGE_MEDIA)
            .setContentType(C.AUDIO_CONTENT_TYPE_MUSIC)
            .build()
        ExoPlayer.Builder(activity.applicationContext)
            .setAudioAttributes(music, true)
            .setHandleAudioBecomingNoisy(true)
            .setWakeMode(C.WAKE_MODE_NETWORK)
            .build()
    }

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
        val url = invoke.parseArgs(PlayArgs::class.java).url
        activity.runOnUiThread {
            player.setMediaItem(MediaItem.fromUri(url))
            player.prepare()
            player.play()
            invoke.resolve(JSObject())
        }
    }

    @Command
    fun togglePause(invoke: Invoke) {
        activity.runOnUiThread {
            if (status() != "playing") {
                invoke.reject("nothing is playing")
                return@runOnUiThread
            }
            player.playWhenReady = !player.playWhenReady
            invoke.resolve(JSObject())
        }
    }

    @Command
    fun stop(invoke: Invoke) {
        activity.runOnUiThread {
            player.stop()
            player.clearMediaItems()
            invoke.resolve(JSObject())
        }
    }

    @Command
    fun status(invoke: Invoke) {
        activity.runOnUiThread {
            invoke.resolve(JSObject().put("status", status()))
        }
    }

    private fun status(): String = when {
        player.mediaItemCount == 0 -> "idle"
        player.playerError != null -> "failed"
        player.playbackState == Player.STATE_ENDED -> "finished"
        else -> "playing"
    }
}
