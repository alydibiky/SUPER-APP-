package app.superapp.sharein

import android.app.Activity
import android.content.Context
import android.content.Intent
import android.net.Uri
import android.os.Build
import android.os.Bundle
import android.provider.OpenableColumns
import org.json.JSONObject
import java.io.File

/**
 * Receives "Share › Super App" (helper Task 26). For each shared photo or PDF it writes, in files/shared_in/:
 *   <stamp>-<k>.bin   the bytes (written as .part first, renamed when complete)
 *   <stamp>-<k>.json  {"name", "mime", "bytes", "too_big"}   — written LAST, so the app only sees finished items
 * Rules (the same numbers as phone_side.rs: MAX_FILE 22 MB, MAX_PHOTOS 60; the app checks them again):
 * only content:// items (never file://, so another app can't make us copy our own private files), at most 60,
 * counting bytes while copying and stopping at 22 MB (then only the .json with "too_big", so the app can say so).
 */
class ShareInActivity : Activity() {
    companion object {
        const val MAX_BYTES: Long = 22L * 1024 * 1024
        const val MAX_ITEMS = 60
        fun inbox(ctx: Context): File = File(ctx.filesDir, "shared_in").also { it.mkdirs() }
    }

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        try { save(intent) } catch (e: Exception) { /* a broken share never crashes the app; nothing half-written is shown */ }
        packageManager.getLaunchIntentForPackage(packageName)?.let {
            it.addFlags(Intent.FLAG_ACTIVITY_NEW_TASK or Intent.FLAG_ACTIVITY_REORDER_TO_FRONT)
            startActivity(it)
        }
        finish()
    }

    @Suppress("DEPRECATION")
    private fun uris(i: Intent): List<Uri> = when (i.action) {
        Intent.ACTION_SEND -> listOfNotNull(
            if (Build.VERSION.SDK_INT >= 33) i.getParcelableExtra(Intent.EXTRA_STREAM, Uri::class.java)
            else i.getParcelableExtra(Intent.EXTRA_STREAM) as? Uri)
        Intent.ACTION_SEND_MULTIPLE ->
            (if (Build.VERSION.SDK_INT >= 33) i.getParcelableArrayListExtra(Intent.EXTRA_STREAM, Uri::class.java)
             else i.getParcelableArrayListExtra<Uri>(Intent.EXTRA_STREAM)) ?: emptyList()
        else -> emptyList()
    }

    private fun save(i: Intent) {
        val all = uris(i).filter { it.scheme == "content" }
        val dir = inbox(this)
        val stamp = System.currentTimeMillis()
        all.take(MAX_ITEMS).forEachIndexed { k, uri -> copy(uri, dir, "$stamp-$k") }
        if (all.size > MAX_ITEMS) {
            File(dir, "$stamp-more.json").writeText(JSONObject().put("skipped", all.size - MAX_ITEMS).toString())
        }
    }

    private fun copy(uri: Uri, dir: File, base: String) {
        var name = "File"
        contentResolver.query(uri, arrayOf(OpenableColumns.DISPLAY_NAME), null, null, null)?.use { c ->
            if (c.moveToFirst() && !c.isNull(0)) name = c.getString(0)
        }
        val mime = contentResolver.getType(uri) ?: ""
        val part = File(dir, "$base.part")
        var n = 0L
        var tooBig = false
        contentResolver.openInputStream(uri)?.use { inp ->
            part.outputStream().use { out ->
                val buf = ByteArray(64 * 1024)
                while (true) {
                    val r = inp.read(buf)
                    if (r < 0) break
                    n += r
                    if (n > MAX_BYTES) { tooBig = true; break }
                    out.write(buf, 0, r)
                }
            }
        } ?: return
        if (tooBig) part.delete() else if (!part.renameTo(File(dir, "$base.bin"))) { part.delete(); return }
        File(dir, "$base.json").writeText(
            JSONObject().put("name", name).put("mime", mime).put("bytes", n).put("too_big", tooBig).toString())
    }
}
