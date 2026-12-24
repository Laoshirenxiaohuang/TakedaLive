package com.takedalive.app.ui

import android.media.AudioAttributes
import android.media.AudioFormat
import android.media.AudioTrack
import java.util.concurrent.Executors
import kotlin.math.PI
import kotlin.math.exp
import kotlin.math.sin

object HostChimePlayer {
    private const val SAMPLE_RATE = 44100
    private const val DEBOUNCE_MS = 1200L

    @Volatile
    private var lastPlayedAt = 0L

    private val executor = Executors.newSingleThreadExecutor { r ->
        Thread(r, "HostChimePlayer").apply { isDaemon = true }
    }

    private val chimePcm: ShortArray by lazy { synthesizeChime() }
    private var sharedTrack: AudioTrack? = null

    private fun synthesizeChime(): ShortArray {
        val totalSamples = (SAMPLE_RATE * 0.36).toInt()
        val out = ShortArray(totalSamples)
        for (i in 0 until totalSamples) {
            val t = i.toDouble() / SAMPLE_RATE
            var sample = 0.0
            if (t < 0.19) {
                val env = minOf(1.0, t / 0.012) * exp(-t * 18.0)
                sample += 0.42 * env * sin(2.0 * PI * 1318.51 * t)
            }
            if (t >= 0.095) {
                val dt = t - 0.095
                val env = minOf(1.0, dt / 0.012) * exp(-dt * 12.5)
                sample += 0.48 * env * sin(2.0 * PI * 1760.0 * dt)
                sample += 0.08 * env * sin(2.0 * PI * 2637.02 * dt)
            }
            val clamped = sample.coerceIn(-1.0, 1.0)
            out[i] = (clamped * Short.MAX_VALUE).toInt().toShort()
        }
        return out
    }

    private fun ensureTrack(): AudioTrack {
        sharedTrack?.let { if (it.state == AudioTrack.STATE_INITIALIZED) return it }
        val pcm = chimePcm
        val track = AudioTrack.Builder()
            .setAudioAttributes(
                AudioAttributes.Builder()
                    .setUsage(AudioAttributes.USAGE_MEDIA)
                    .setContentType(AudioAttributes.CONTENT_TYPE_SONIFICATION)
                    .build()
            )
            .setAudioFormat(
                AudioFormat.Builder()
                    .setEncoding(AudioFormat.ENCODING_PCM_16BIT)
                    .setSampleRate(SAMPLE_RATE)
                    .setChannelMask(AudioFormat.CHANNEL_OUT_MONO)
                    .build()
            )
            .setBufferSizeInBytes(pcm.size * 2)
            .setTransferMode(AudioTrack.MODE_STATIC)
            .build()
        track.write(pcm, 0, pcm.size)
        sharedTrack = track
        return track
    }

    fun play(force: Boolean = false) {
        val now = System.currentTimeMillis()
        if (!force && now - lastPlayedAt < DEBOUNCE_MS) return
        lastPlayedAt = now

        executor.execute {
            runCatching {
                val track = ensureTrack()
                if (track.playState == AudioTrack.PLAYSTATE_PLAYING) {
                    track.stop()
                }
                track.reloadStaticData()
                track.play()
            }
        }
    }

    fun release() {
        executor.execute {
            runCatching {
                sharedTrack?.stop()
                sharedTrack?.release()
            }
            sharedTrack = null
        }
    }
}
