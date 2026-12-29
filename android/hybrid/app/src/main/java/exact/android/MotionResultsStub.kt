@file:Suppress("UNUSED_PARAMETER")

package exact.android

import java.nio.ByteBuffer

/** No action awaits a motion. */
internal const val MOTION_RESULTS = false
internal typealias MotionResultsOwner = ShortcutOwner

internal class MotionResults(scene: SceneState, page: ExactCanvasView, sheet: (SceneNode) -> ExactCanvasView?) {
    fun settle() {}
}

internal inline var SceneState.motionResults: MotionResults?
    get() = null
    set(value) {}

internal inline fun SceneState.readAwaited(buf: ByteBuffer) {}

internal fun playerTracks(handle: Long, key: Long, now: Double, starting: String?): List<String> = emptyList()
