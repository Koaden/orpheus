package app.orpheus.player

import android.os.Bundle
import android.view.View
import android.webkit.WebView
import androidx.activity.OnBackPressedCallback
import androidx.activity.enableEdgeToEdge
import androidx.core.view.ViewCompat
import androidx.core.view.WindowInsetsCompat

class MainActivity : TauriActivity() {
  private var page: WebView? = null

  override fun onWebViewCreate(webView: WebView) {
    super.onWebViewCreate(webView)
    page = webView
  }

  override fun onCreate(savedInstanceState: Bundle?) {
    enableEdgeToEdge()
    super.onCreate(savedInstanceState)
    keepClearOfSystemBars(findViewById(android.R.id.content))
    keepPlayingOnBack()
  }

  /** Closing the activity would end the process, and the music with it. */
  private fun keepPlayingOnBack() {
    onBackPressedDispatcher.addCallback(
      this,
      object : OnBackPressedCallback(true) {
        override fun handleOnBackPressed() {
          closeScreenOrLeave()
        }
      },
    )
  }

  /** Back closes the screen on top, and leaves the app without stopping it otherwise. */
  private fun closeScreenOrLeave() {
    val webView = page
    if (webView == null) {
      moveTaskToBack(true)
      return
    }
    webView.evaluateJavascript("window.closeTopScreen?.()") { closed ->
      if (closed != "true") moveTaskToBack(true)
    }
  }

  /** The page must not slide under the status bar, the navigation bar or the keyboard. */
  private fun keepClearOfSystemBars(content: View) {
    val covered = WindowInsetsCompat.Type.systemBars() or
      WindowInsetsCompat.Type.displayCutout() or
      WindowInsetsCompat.Type.ime()
    ViewCompat.setOnApplyWindowInsetsListener(content) { view, insets ->
      val edges = insets.getInsets(covered)
      view.setPadding(edges.left, edges.top, edges.right, edges.bottom)
      tellKeyboard(insets.isVisible(WindowInsetsCompat.Type.ime()))
      WindowInsetsCompat.CONSUMED
    }
  }

  private fun tellKeyboard(open: Boolean) {
    page?.evaluateJavascript("document.body?.classList.toggle('keyboard', $open)", null)
  }
}
