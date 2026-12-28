package app.orpheus.player

import android.content.Intent
import androidx.media3.session.MediaSession
import androidx.media3.session.MediaSessionService

/** Keeps the app alive while it plays, and puts it in the notification and the lock screen. */
class PlaybackService : MediaSessionService() {
    override fun onCreate() {
        super.onCreate()
        addSession(Music.of(this).session)
    }

    override fun onGetSession(controllerInfo: MediaSession.ControllerInfo): MediaSession =
        Music.of(this).session

    /** The queue goes with the activity: swiping the app away ends the music. */
    override fun onTaskRemoved(rootIntent: Intent?) {
        pauseAllPlayersAndStopSelf()
    }
}
