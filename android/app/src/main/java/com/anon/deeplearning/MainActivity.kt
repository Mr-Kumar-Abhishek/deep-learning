package com.anon.deeplearning

import android.app.Activity
import android.media.AudioAttributes
import android.media.AudioFormat
import android.media.AudioTrack
import android.os.Bundle
import android.os.CountDownTimer
import android.widget.Button
import android.widget.LinearLayout
import android.widget.ScrollView
import android.widget.SeekBar
import android.widget.TextView
import java.util.concurrent.atomic.AtomicBoolean

class MainActivity : Activity() {
    companion object {
        private const val SAMPLE_RATE = 48_000
        private const val FRAMES_PER_CHUNK = 2_048
        private const val BEAT_HZ = 6.0f
    }

    private val isPlaying = AtomicBoolean(false)
    private var audioThread: Thread? = null
    private var sessionTimer: CountDownTimer? = null

    private var carrierHz = 200.0f
    private var binauralGain = 0.35f
    private var greenNoiseGain = 0.45f

    private lateinit var statusLabel: TextView
    private lateinit var timerLabel: TextView
    private lateinit var playBtn: Button

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)

        val root = LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL
            setPadding(48, 64, 48, 48)
        }

        val title = TextView(this).apply {
            text = "Deep Learning — 6 Hz Theta + Green Noise"
            textSize = 22f
        }
        statusLabel = TextView(this).apply {
            text = "Stopped • Carrier: 200 Hz (L) / 206 Hz (R) • Beat: 6.0 Hz"
            setPadding(0, 12, 0, 20)
        }
        timerLabel = TextView(this).apply {
            text = "Session Timer: Continuous"
            setPadding(0, 0, 0, 16)
        }

        playBtn = Button(this).apply {
            text = "Start 6 Hz Session"
            setOnClickListener {
                if (isPlaying.get()) stopAudio() else startAudio()
            }
        }

        val carrierLabel = TextView(this).apply { text = "Carrier Frequency: 200 Hz"; setPadding(0, 24, 0, 4) }
        val carrierSeek = SeekBar(this).apply {
            max = 300 // 100..400 Hz
            progress = 100
            setOnSeekBarChangeListener(object : SeekBar.OnSeekBarChangeListener {
                override fun onProgressChanged(sb: SeekBar?, p: Int, fromUser: Boolean) {
                    carrierHz = 100f + p
                    carrierLabel.text = "Carrier Frequency: ${carrierHz.toInt()} Hz (R = ${(carrierHz + BEAT_HZ).toInt()} Hz)"
                    pushParams()
                }
                override fun onStartTrackingTouch(sb: SeekBar?) {}
                override fun onStopTrackingTouch(sb: SeekBar?) {}
            })
        }

        val binLabel = TextView(this).apply { text = "6 Hz Binaural Level: 35%"; setPadding(0, 18, 0, 4) }
        val binSeek = SeekBar(this).apply {
            max = 100
            progress = 35
            setOnSeekBarChangeListener(object : SeekBar.OnSeekBarChangeListener {
                override fun onProgressChanged(sb: SeekBar?, p: Int, fromUser: Boolean) {
                    binauralGain = p / 100f
                    binLabel.text = "6 Hz Binaural Level: $p%"
                    pushParams()
                }
                override fun onStartTrackingTouch(sb: SeekBar?) {}
                override fun onStopTrackingTouch(sb: SeekBar?) {}
            })
        }

        val greenLabel = TextView(this).apply { text = "500 Hz Green Noise Level: 45%"; setPadding(0, 18, 0, 4) }
        val greenSeek = SeekBar(this).apply {
            max = 100
            progress = 45
            setOnSeekBarChangeListener(object : SeekBar.OnSeekBarChangeListener {
                override fun onProgressChanged(sb: SeekBar?, p: Int, fromUser: Boolean) {
                    greenNoiseGain = p / 100f
                    greenLabel.text = "500 Hz Green Noise Level: $p%"
                    pushParams()
                }
                override fun onStartTrackingTouch(sb: SeekBar?) {}
                override fun onStopTrackingTouch(sb: SeekBar?) {}
            })
        }

        val timerRow = LinearLayout(this).apply {
            orientation = LinearLayout.HORIZONTAL
            setPadding(0, 24, 0, 16)
        }
        for (mins in listOf(15, 30, 60)) {
            timerRow.addView(Button(this).apply {
                text = "${mins}m"
                setOnClickListener { startTimer(mins) }
            })
        }

        val disclaimer = TextView(this).apply {
            text = getString(R.string.wellness_disclaimer)
            textSize = 12f
            setPadding(0, 24, 0, 0)
        }

        root.addView(title)
        root.addView(statusLabel)
        root.addView(timerLabel)
        root.addView(playBtn)
        root.addView(carrierLabel)
        root.addView(carrierSeek)
        root.addView(binLabel)
        root.addView(binSeek)
        root.addView(greenLabel)
        root.addView(greenSeek)
        root.addView(timerRow)
        root.addView(disclaimer)
        setContentView(ScrollView(this).apply { addView(root) })
    }

    private fun pushParams() {
        AudioDspBridge.nativeSetParams(
            SAMPLE_RATE.toFloat(),
            carrierHz,
            BEAT_HZ,
            binauralGain,
            greenNoiseGain,
            0.85f
        )
        statusLabel.text = if (isPlaying.get()) {
            "Playing • Carrier: ${carrierHz.toInt()} Hz (L) / ${(carrierHz + BEAT_HZ).toInt()} Hz (R) • Beat: 6.0 Hz"
        } else {
            "Stopped • Carrier: ${carrierHz.toInt()} Hz (L) / ${(carrierHz + BEAT_HZ).toInt()} Hz (R) • Beat: 6.0 Hz"
        }
    }

    private fun startAudio() {
        if (isPlaying.getAndSet(true)) return
        pushParams()
        playBtn.text = "Stop Session"

        val minBuf = AudioTrack.getMinBufferSize(
            SAMPLE_RATE,
            AudioFormat.CHANNEL_OUT_STEREO,
            AudioFormat.ENCODING_PCM_16BIT
        ).coerceAtLeast(FRAMES_PER_CHUNK * 4)

        audioThread = Thread {
            val track = AudioTrack.Builder()
                .setAudioAttributes(
                    AudioAttributes.Builder()
                        .setUsage(AudioAttributes.USAGE_MEDIA)
                        .setContentType(AudioAttributes.CONTENT_TYPE_MUSIC)
                        .build()
                )
                .setAudioFormat(
                    AudioFormat.Builder()
                        .setEncoding(AudioFormat.ENCODING_PCM_16BIT)
                        .setSampleRate(SAMPLE_RATE)
                        .setChannelMask(AudioFormat.CHANNEL_OUT_STEREO)
                        .build()
                )
                .setBufferSizeInBytes(minBuf)
                .setTransferMode(AudioTrack.MODE_STREAM)
                .build()

            track.play()
            while (isPlaying.get()) {
                val pcm = AudioDspBridge.nativeRenderPcm16(FRAMES_PER_CHUNK)
                if (pcm != null) {
                    track.write(pcm, 0, pcm.size)
                }
            }
            track.stop()
            track.release()
        }.apply { start() }
    }

    private fun stopAudio() {
        isPlaying.set(false)
        audioThread?.join(500)
        audioThread = null
        sessionTimer?.cancel()
        sessionTimer = null
        runOnUiThread {
            playBtn.text = "Start 6 Hz Session"
            timerLabel.text = "Session Timer: Continuous"
            pushParams()
        }
    }

    private fun startTimer(minutes: Int) {
        sessionTimer?.cancel()
        if (!isPlaying.get()) startAudio()
        sessionTimer = object : CountDownTimer(minutes * 60_000L, 1_000L) {
            override fun onTick(ms: Long) {
                val sec = ms / 1000
                timerLabel.text = "Session Timer: %02d:%02d remaining".format(sec / 60, sec % 60)
            }
            override fun onFinish() {
                stopAudio()
            }
        }.start()
    }

    override fun onDestroy() {
        stopAudio()
        super.onDestroy()
    }
}
