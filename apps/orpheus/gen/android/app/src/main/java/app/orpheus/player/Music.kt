package app.orpheus.player

import android.net.Uri
import android.app.PendingIntent
import android.content.Context
import android.content.Intent
import android.os.PowerManager
import android.util.Log
import androidx.media3.common.AudioAttributes
import androidx.media3.common.C
import androidx.media3.common.ForwardingSimpleBasePlayer
import androidx.media3.common.MediaItem
import androidx.media3.common.MediaMetadata
import androidx.media3.common.Player
import androidx.media3.exoplayer.ExoPlayer
import androidx.media3.session.MediaSession
import com.google.common.util.concurrent.Futures
import com.google.common.util.concurrent.ListenableFuture

/** Longest the phone is kept awake for the stream of the next track. */
private const val NEXT_TRACK_MS = 60_000L

/**
 * The one player of the app, driven by the page, the notification and the lock screen.
 * Only touched from the main thread.
 */
class Music private constructor(private val context: Context) {
    /** The queue is in Rust: skipping is asked there. */
    var onSkip: (String) -> Unit = {}

    private val player = ExoPlayer.Builder(context)
        .setAudioAttributes(
            AudioAttributes.Builder()
                .setUsage(C.USAGE_MEDIA)
                .setContentType(C.AUDIO_CONTENT_TYPE_MUSIC)
                .build(),
            true,
        )
        .setHandleAudioBecomingNoisy(true)
        .setWakeMode(C.WAKE_MODE_NETWORK)
        .build()

    val session = MediaSession.Builder(context, Skipping(player))
        .setSessionActivity(openApp())
        .build()

    /** The player lets the phone sleep between two tracks: this does not. */
    private val betweenTracks = context.getSystemService(PowerManager::class.java)
        .newWakeLock(PowerManager.PARTIAL_WAKE_LOCK, "orpheus:next-track")
        .apply { setReferenceCounted(false) }

    private var interrupted = false

    fun play(url: String, title: String, artist: String, cover: String?, from: Long) {
        resume()
        val shown = MediaMetadata.Builder()
            .setTitle(title)
            .setArtist(artist)
            .setArtworkUri(cover?.let(Uri::parse))
            .build()
        val item = MediaItem.Builder().setUri(url).setMediaMetadata(shown).build()
        player.setMediaItem(item, from)
        player.prepare()
        player.play()
        try {
            context.startService(Intent(context, PlaybackService::class.java))
        } catch (refused: IllegalStateException) {
            // Android refuses it in the background: the music plays, without controls.
            Log.w("orpheus", "no media service", refused)
        }
    }

    /**
     * Keeps the item while the next one loads: dropping it would take the
     * notification and the foreground service down with it.
     */
    fun interrupt() {
        if (player.mediaItemCount == 0) return
        interrupted = true
        player.pause()
        betweenTracks.acquire(NEXT_TRACK_MS)
    }

    fun stop() {
        resume()
        player.stop()
        player.clearMediaItems()
    }

    fun togglePause(): Boolean {
        if (status() != "playing") return false
        player.playWhenReady = !player.playWhenReady
        return true
    }

    fun paused(): Boolean = !player.playWhenReady

    fun position(): Long? =
        if (interrupted || player.mediaItemCount == 0) null else player.currentPosition

    fun seek(milliseconds: Long): Boolean {
        if (status() != "playing") return false
        player.seekTo(milliseconds)
        return true
    }

    fun status(): String = when {
        interrupted || player.mediaItemCount == 0 -> "idle"
        player.playerError != null -> "failed"
        player.playbackState == Player.STATE_ENDED -> "finished"
        else -> "playing"
    }

    private fun resume() {
        interrupted = false
        if (betweenTracks.isHeld) betweenTracks.release()
    }

    private fun openApp(): PendingIntent = PendingIntent.getActivity(
        context,
        0,
        Intent(context, MainActivity::class.java),
        PendingIntent.FLAG_IMMUTABLE,
    )

    /** Offers next and previous, which a player holding a single track would not. */
    private inner class Skipping(player: Player) : ForwardingSimpleBasePlayer(player) {
        override fun getState(): State {
            val state = super.getState()
            val commands = state.availableCommands.buildUpon()
                .addAll(Player.COMMAND_SEEK_TO_NEXT, Player.COMMAND_SEEK_TO_PREVIOUS)
                .build()
            return state.buildUpon().setAvailableCommands(commands).build()
        }

        /** A dropped track must not come back from the notification. */
        override fun handleSetPlayWhenReady(playWhenReady: Boolean): ListenableFuture<*> =
            if (interrupted) Futures.immediateVoidFuture()
            else super.handleSetPlayWhenReady(playWhenReady)

        override fun handleSeek(
            mediaItemIndex: Int,
            positionMs: Long,
            seekCommand: Int,
        ): ListenableFuture<*> {
            when (seekCommand) {
                Player.COMMAND_SEEK_TO_NEXT, Player.COMMAND_SEEK_TO_NEXT_MEDIA_ITEM ->
                    onSkip("next")
                Player.COMMAND_SEEK_TO_PREVIOUS, Player.COMMAND_SEEK_TO_PREVIOUS_MEDIA_ITEM ->
                    onSkip("previous")
                else -> return super.handleSeek(mediaItemIndex, positionMs, seekCommand)
            }
            return Futures.immediateVoidFuture()
        }
    }

    companion object {
        private var instance: Music? = null

        fun of(context: Context): Music =
            instance ?: Music(context.applicationContext).also { instance = it }
    }
}
