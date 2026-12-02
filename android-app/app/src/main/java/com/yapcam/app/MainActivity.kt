package com.yapcam.app

import android.Manifest
import android.content.pm.PackageManager
import android.graphics.ImageFormat
import android.graphics.Rect
import android.graphics.YuvImage
import android.os.Bundle
import android.util.Log
import android.util.Size
import androidx.appcompat.app.AppCompatActivity
import androidx.camera.core.Camera
import androidx.camera.core.CameraSelector
import androidx.camera.core.ImageAnalysis
import androidx.camera.core.ImageProxy
import androidx.camera.core.Preview
import androidx.camera.lifecycle.ProcessCameraProvider
import androidx.core.content.ContextCompat
import com.yapcam.app.databinding.ActivityMainBinding
import java.io.ByteArrayOutputStream
import java.io.OutputStream
import java.net.InetAddress
import java.net.ServerSocket
import java.net.Socket
import java.nio.ByteBuffer
import java.util.concurrent.ExecutorService
import java.util.concurrent.Executors
import java.util.concurrent.LinkedBlockingQueue
import java.util.concurrent.atomic.AtomicInteger

/**
 * Yap Cam — turns the phone into a webcam over a wired (USB) connection only.
 *
 * The TCP server below binds to 127.0.0.1, so it is NOT reachable over WiFi —
 * only a process on the same device (or something tunneled in via `adb
 * forward`, which rides over the USB cable) can reach it. The desktop client
 * is expected to run `adb forward tcp:<port> tcp:<port>` before connecting.
 *
 * Frame protocol (unchanged, simple MJPEG-over-TCP):
 *   [4 bytes big-endian length][JPEG bytes] repeated.
 */
class MainActivity : AppCompatActivity() {

    private lateinit var binding: ActivityMainBinding
    private lateinit var cameraExecutor: ExecutorService
    private var streamServer: StreamServer? = null
    private var camera: Camera? = null
    private val jpegQuality = AtomicInteger(Quality.MEDIUM.jpegQuality)

    enum class Quality(val jpegQuality: Int, val targetSize: Size) {
        LOW(40, Size(640, 480)),
        MEDIUM(70, Size(1280, 720)),
        HIGH(90, Size(1920, 1080))
    }

    private val requestPermissionLauncher =
        registerForActivityResult(androidx.activity.result.contract.ActivityResultContracts.RequestPermission()) { granted ->
            if (granted) startCamera() else binding.connectionHint.text = "Camera permission denied"
        }

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        binding = ActivityMainBinding.inflate(layoutInflater)
        setContentView(binding.root)

        cameraExecutor = Executors.newSingleThreadExecutor()
        setupControls()

        if (ContextCompat.checkSelfPermission(this, Manifest.permission.CAMERA) ==
            PackageManager.PERMISSION_GRANTED
        ) {
            startCamera()
        } else {
            requestPermissionLauncher.launch(Manifest.permission.CAMERA)
        }
    }

    private fun setupControls() {
        binding.flashSwitch.setOnCheckedChangeListener { _, isChecked ->
            val cam = camera
            if (cam?.cameraInfo?.hasFlashUnit() == true) {
                cam.cameraControl.enableTorch(isChecked)
            } else if (isChecked) {
                binding.flashSwitch.isChecked = false
                binding.connectionHint.text = "This camera has no flash"
            }
        }

        binding.qualityToggleGroup.check(binding.qualityMedium.id)
        binding.qualityToggleGroup.addOnButtonCheckedListener { _, checkedId, isChecked ->
            if (!isChecked) return@addOnButtonCheckedListener
            val quality = when (checkedId) {
                binding.qualityLow.id -> Quality.LOW
                binding.qualityHigh.id -> Quality.HIGH
                else -> Quality.MEDIUM
            }
            jpegQuality.set(quality.jpegQuality)
            // Resolution changes require rebinding use cases; quality (JPEG
            // compression) can change live without a rebind.
        }
    }

    private fun startCamera() {
        val server = StreamServer(port = 8080, onClientStateChanged = ::onClientStateChanged)
        streamServer = server
        server.start()

        val cameraProviderFuture = ProcessCameraProvider.getInstance(this)
        cameraProviderFuture.addListener({
            val cameraProvider = cameraProviderFuture.get()

            val preview = Preview.Builder().build().also {
                it.setSurfaceProvider(binding.previewView.surfaceProvider)
            }

            val analysis = ImageAnalysis.Builder()
                .setBackpressureStrategy(ImageAnalysis.STRATEGY_KEEP_ONLY_LATEST)
                .build()
                .also {
                    it.setAnalyzer(cameraExecutor) { imageProxy ->
                        val jpeg = imageProxy.toJpegBytes(quality = jpegQuality.get())
                        imageProxy.close()
                        if (jpeg != null) server.publishFrame(jpeg)
                    }
                }

            val cameraSelector = CameraSelector.DEFAULT_BACK_CAMERA

            try {
                cameraProvider.unbindAll()
                camera = cameraProvider.bindToLifecycle(this, cameraSelector, preview, analysis)
            } catch (e: Exception) {
                Log.e(TAG, "Camera bind failed", e)
            }
        }, ContextCompat.getMainExecutor(this))
    }

    private fun onClientStateChanged(connected: Boolean) {
        runOnUiThread {
            if (connected) {
                binding.statusDot.setBackgroundResource(R.drawable.dot_connected)
                binding.statusLabel.text = "Connected"
                binding.connectionHint.text = "Streaming to the desktop client over USB."
            } else {
                binding.statusDot.setBackgroundResource(R.drawable.dot_waiting)
                binding.statusLabel.text = "Waiting for USB"
                binding.connectionHint.text =
                    "Connect your phone to the PC with a USB cable, enable USB debugging, then run the Yap Cam desktop client."
            }
        }
    }

    override fun onDestroy() {
        super.onDestroy()
        streamServer?.stop()
        cameraExecutor.shutdown()
    }

    companion object {
        private const val TAG = "YapCam"
    }
}

/** Converts a YUV_420_888 ImageProxy frame to JPEG bytes. */
private fun ImageProxy.toJpegBytes(quality: Int): ByteArray? {
    if (format != ImageFormat.YUV_420_888) return null

    val yBuffer = planes[0].buffer
    val uBuffer = planes[1].buffer
    val vBuffer = planes[2].buffer

    val ySize = yBuffer.remaining()
    val uSize = uBuffer.remaining()
    val vSize = vBuffer.remaining()

    val nv21 = ByteArray(ySize + uSize + vSize)
    yBuffer.get(nv21, 0, ySize)
    vBuffer.get(nv21, ySize, vSize)
    uBuffer.get(nv21, ySize + vSize, uSize)

    val yuvImage = YuvImage(nv21, ImageFormat.NV21, width, height, null)
    val out = ByteArrayOutputStream()
    yuvImage.compressToJpeg(Rect(0, 0, width, height), quality, out)
    return out.toByteArray()
}

/**
 * Minimal single-client-at-a-time TCP server bound to loopback only (so it is
 * reachable solely via `adb forward` over USB, never over WiFi/LAN).
 */
private class StreamServer(
    val port: Int,
    private val onClientStateChanged: (Boolean) -> Unit
) {
    private var serverSocket: ServerSocket? = null
    private val frameQueue = LinkedBlockingQueue<ByteArray>(2) // keep latest only
    private val acceptExecutor = Executors.newSingleThreadExecutor()
    @Volatile private var running = false

    fun start() {
        running = true
        acceptExecutor.execute {
            try {
                // Bind to loopback ONLY — this is the "wired only" guarantee.
                val server = ServerSocket(port, 1, InetAddress.getByName("127.0.0.1"))
                serverSocket = server
                while (running) {
                    val client = server.accept()
                    onClientStateChanged(true)
                    handleClient(client)
                }
            } catch (e: Exception) {
                Log.e("StreamServer", "Server loop ended", e)
            }
        }
    }

    private fun handleClient(client: Socket) {
        Thread {
            client.use { socket ->
                val out = socket.getOutputStream()
                try {
                    while (running && !socket.isClosed) {
                        val frame = frameQueue.take()
                        writeFrame(out, frame)
                    }
                } catch (e: Exception) {
                    Log.i("StreamServer", "Client disconnected: ${e.message}")
                } finally {
                    onClientStateChanged(false)
                }
            }
        }.start()
    }

    private fun writeFrame(out: OutputStream, frame: ByteArray) {
        val header = ByteBuffer.allocate(4).putInt(frame.size).array()
        out.write(header)
        out.write(frame)
        out.flush()
    }

    fun publishFrame(jpeg: ByteArray) {
        frameQueue.poll() // drop oldest if queue was full, keep latency low
        frameQueue.offer(jpeg)
    }

    fun stop() {
        running = false
        serverSocket?.close()
        acceptExecutor.shutdownNow()
    }
}
