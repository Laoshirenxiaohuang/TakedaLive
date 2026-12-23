package com.takedalive.app.storage

import android.content.ContentUris
import android.content.ContentValues
import android.content.Context
import android.graphics.Bitmap
import android.net.Uri
import android.os.Build
import android.os.Environment
import android.provider.MediaStore
import java.io.File
import java.io.FileOutputStream
import java.text.SimpleDateFormat
import java.util.Date
import java.util.Locale

data class SnapshotItem(
    val uri: Uri,
    val fileName: String,
    val sizeBytes: Long,
    val width: Int,
    val height: Int,
    val modifiedText: String,
    val modifiedMs: Long
)

object SnapshotStore {
    private const val RELATIVE_SUBDIR = "Pictures/TakedaLive"

    fun sanitizeSlug(raw: String): String {
        val s = raw.filter { it.isLetterOrDigit() && it.code < 128 || it == '_' || it == '-' }.take(40)
        return s.ifEmpty { "stream" }
    }

    fun saveBitmapPng(context: Context, channel: String, bitmap: Bitmap): Result<SnapshotItem> = runCatching {
        val ts = SimpleDateFormat("yyyyMMdd_HHmmss", Locale.US).format(Date())
        val fileName = "${sanitizeSlug(channel)}_${ts}.png"
        val nowMs = System.currentTimeMillis()

        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.Q) {
            val resolver = context.contentResolver
            val values = ContentValues().apply {
                put(MediaStore.Images.Media.DISPLAY_NAME, fileName)
                put(MediaStore.Images.Media.MIME_TYPE, "image/png")
                put(MediaStore.Images.Media.RELATIVE_PATH, RELATIVE_SUBDIR)
                put(MediaStore.Images.Media.IS_PENDING, 1)
            }
            val uri = resolver.insert(MediaStore.Images.Media.EXTERNAL_CONTENT_URI, values)
                ?: throw IllegalStateException("MediaStore insert failed")
            var byteCount = 0L
            try {
                resolver.openOutputStream(uri)?.use { out ->
                    if (!bitmap.compress(Bitmap.CompressFormat.PNG, 100, out)) {
                        throw IllegalStateException("PNG compress failed")
                    }
                    out.flush()
                } ?: throw IllegalStateException("Unable to open output stream")

                val doneValues = ContentValues().apply {
                    put(MediaStore.Images.Media.IS_PENDING, 0)
                }
                resolver.update(uri, doneValues, null, null)

                resolver.query(uri, arrayOf(MediaStore.Images.Media.SIZE), null, null, null)?.use { c ->
                    if (c.moveToFirst()) byteCount = c.getLong(0)
                }
            } catch (e: Throwable) {
                resolver.delete(uri, null, null)
                throw e
            }
            SnapshotItem(
                uri = uri,
                fileName = fileName,
                sizeBytes = byteCount,
                width = bitmap.width,
                height = bitmap.height,
                modifiedText = fmtDateTime(nowMs),
                modifiedMs = nowMs
            )
        } else {
            @Suppress("DEPRECATION")
            val dir = File(
                Environment.getExternalStoragePublicDirectory(Environment.DIRECTORY_PICTURES),
                "TakedaLive"
            )
            if (!dir.exists()) dir.mkdirs()
            val file = File(dir, fileName)
            FileOutputStream(file).use { out ->
                if (!bitmap.compress(Bitmap.CompressFormat.PNG, 100, out)) {
                    throw IllegalStateException("PNG compress failed")
                }
                out.flush()
            }
            SnapshotItem(
                uri = Uri.fromFile(file),
                fileName = file.name,
                sizeBytes = file.length(),
                width = bitmap.width,
                height = bitmap.height,
                modifiedText = fmtDateTime(file.lastModified()),
                modifiedMs = file.lastModified()
            )
        }
    }

    fun listSnapshots(context: Context): List<SnapshotItem> {
        val out = mutableListOf<SnapshotItem>()
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.Q) {
            val resolver = context.contentResolver
            val projection = arrayOf(
                MediaStore.Images.Media._ID,
                MediaStore.Images.Media.DISPLAY_NAME,
                MediaStore.Images.Media.SIZE,
                MediaStore.Images.Media.WIDTH,
                MediaStore.Images.Media.HEIGHT,
                MediaStore.Images.Media.DATE_MODIFIED
            )
            val selection = "${MediaStore.Images.Media.RELATIVE_PATH} LIKE ?"
            val args = arrayOf("$RELATIVE_SUBDIR%")
            val sortOrder = "${MediaStore.Images.Media.DATE_MODIFIED} DESC"
            runCatching {
                resolver.query(
                    MediaStore.Images.Media.EXTERNAL_CONTENT_URI,
                    projection,
                    selection,
                    args,
                    sortOrder
                )?.use { c ->
                    val idCol = c.getColumnIndexOrThrow(MediaStore.Images.Media._ID)
                    val nameCol = c.getColumnIndexOrThrow(MediaStore.Images.Media.DISPLAY_NAME)
                    val sizeCol = c.getColumnIndexOrThrow(MediaStore.Images.Media.SIZE)
                    val wCol = c.getColumnIndexOrThrow(MediaStore.Images.Media.WIDTH)
                    val hCol = c.getColumnIndexOrThrow(MediaStore.Images.Media.HEIGHT)
                    val modCol = c.getColumnIndexOrThrow(MediaStore.Images.Media.DATE_MODIFIED)
                    while (c.moveToNext()) {
                        val id = c.getLong(idCol)
                        val name = c.getString(nameCol) ?: continue
                        val size = c.getLong(sizeCol)
                        val w = c.getInt(wCol)
                        val h = c.getInt(hCol)
                        val modMs = c.getLong(modCol) * 1000L
                        val uri = ContentUris.withAppendedId(MediaStore.Images.Media.EXTERNAL_CONTENT_URI, id)
                        out.add(SnapshotItem(uri, name, size, w, h, fmtDateTime(modMs), modMs))
                    }
                }
            }
        } else {
            @Suppress("DEPRECATION")
            val dir = File(
                Environment.getExternalStoragePublicDirectory(Environment.DIRECTORY_PICTURES),
                "TakedaLive"
            )
            if (dir.exists()) {
                dir.listFiles()
                    ?.filter { it.isFile && it.extension.equals("png", ignoreCase = true) }
                    ?.sortedByDescending { it.lastModified() }
                    ?.forEach { f ->
                        val mod = f.lastModified()
                        out.add(SnapshotItem(Uri.fromFile(f), f.name, f.length(), 0, 0, fmtDateTime(mod), mod))
                    }
            }
        }
        return out
    }

    fun deleteSnapshot(context: Context, uri: Uri): Boolean = runCatching {
        if (uri.scheme == "content") {
            context.contentResolver.delete(uri, null, null) > 0
        } else {
            val path = uri.path ?: return false
            File(path).delete()
        }
    }.getOrDefault(false)

    private fun fmtDateTime(ms: Long): String =
        SimpleDateFormat("yyyy-MM-dd HH:mm:ss", Locale.US).format(Date(ms))
}
