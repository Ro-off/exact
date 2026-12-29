package exact.android

import java.nio.ByteBuffer

internal const val MOTION_RESULTS = true

/** `"EXMA"`, before the tickets and elements of the motions that actions await in a scene. */
private const val AWAITED_MAGIC = 0x45584D41

/** A reveal and a motion answer with the same event. */
private const val MOTION_END = 61

private const val EXIT = "exit"

private object MotionResultsNative {
    @JvmStatic external fun tracks(handle: Long, node: Long, now: Double, starting: String?): String
}

/** What the player of a canvas plays on a box. [starting] is the row of keyframes that the box has yet to start. */
internal fun playerTracks(handle: Long, key: Long, now: Double, starting: String?): List<String> =
    MotionResultsNative.tracks(handle, key, now, starting).lines().filter { it.isNotEmpty() }

open class MotionResultsOwner : ShortcutOwner() {
    internal var motionResults: MotionResults? = null
}

/** Tells the app when a motion that `motion("id", then=action)` awaits has ended (LLP 1172.012 E13). */
internal class MotionResults(
    private val scene: SceneState,
    private val page: ExactCanvasView,
    private val sheet: (SceneNode) -> ExactCanvasView?,
) {
    /** What one update starts on an element. [before] is what the element already played. */
    private class Awaited(val ticket: Int, val id: Int, val before: Set<String>) {
        /** Null until every change of the update is in. */
        var left: Set<String>? = null
        var outcome: String? = null
        var ended = 0L

        fun end(how: String, revision: Long) {
            outcome = how
            ended = revision
        }
    }

    private val awaited = ArrayList<Awaited>()
    /** The revision that every player has heard of. */
    private var shown = 0L
    private val frame = Runnable(::advance)

    /** An update has arrived, and no player has heard of it yet. */
    fun begin(tickets: List<Pair<Int, Int>>) {
        look()
        tickets.mapTo(awaited) { (ticket, id) -> Awaited(ticket, id, tracks(id) - EXIT) }
    }

    /** Every change of the update is in. */
    fun settle() {
        shown = scene.revision
        if (awaited.isEmpty()) return
        for (motion in awaited) if (motion.outcome == null) {
            val playing = tracks(motion.id)
            val left = motion.left
            // The engine already forgets an exit that a later update ends.
            if (left != null && left.any { it != EXIT && it !in playing }) motion.end("cancelled", shown)
            else if (left == null) motion.left = playing - motion.before
        }
        look()
        page.removeCallbacks(frame)
        page.postOnAnimation(frame)
    }

    /** The frame before this one has shown the last pose of each motion that had ended by then. */
    private fun advance() {
        val root = scene.roots.firstOrNull()
        val done = if (root == null) emptyList() else awaited.filter { it.outcome != null }
        awaited.removeAll(done)
        look()
        if (awaited.isNotEmpty()) page.postOnAnimation(frame)
        for (motion in done) page.commitGesture(root!!, MOTION_END, "${motion.ticket} ${motion.outcome}", motion.ended)
    }

    private fun look() {
        for (motion in awaited) if (motion.outcome == null) {
            val left = motion.left?.intersect(tracks(motion.id)) ?: continue
            motion.left = left
            if (left.isEmpty()) motion.end("finished", shown)
        }
    }

    private fun tracks(id: Int): Set<String> {
        val canvas = scene.nodes[id]?.let(sheet) ?: page
        val tracks = canvas.gestures.motionTracks(id).toMutableSet()
        scene.layoutMotion.track(id)?.let(tracks::add)
        if (EXIT_MOTION && scene.exits.plays(id)) tracks.add(EXIT)
        return tracks
    }
}

internal fun SceneState.readAwaited(buf: ByteBuffer) {
    val results = motionResults
    if (buf.remaining() < 8 || buf.getInt(buf.position()) != AWAITED_MAGIC) return results?.begin(emptyList()) ?: Unit
    buf.int
    val count = buf.int
    check(count in 1..buf.remaining() / 8) { "invalid EXMA count" }
    val tickets = List(count) { buf.int to buf.int }
    checkNotNull(results) { "no canvas follows the motions" }.begin(tickets)
}
