package app.superapp.sharein

import android.app.Activity
import app.tauri.annotation.Command
import app.tauri.annotation.TauriPlugin
import app.tauri.plugin.Invoke
import app.tauri.plugin.JSObject
import app.tauri.plugin.Plugin

/** Tells the Rust side where the share activity writes (files/shared_in), so neither side guesses the path. */
@TauriPlugin
class ShareInPlugin(private val activity: Activity) : Plugin(activity) {
    @Command
    fun inboxDir(invoke: Invoke) {
        val r = JSObject()
        r.put("path", ShareInActivity.inbox(activity).absolutePath)
        invoke.resolve(r)
    }
}
