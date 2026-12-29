package exact.android

import android.graphics.Rect
import android.view.View
import android.view.ViewGroup
import android.view.accessibility.AccessibilityNodeInfo
import android.view.inspector.WindowInspector
import exact.android.images.SourcePictureActivity
import java.io.PrintWriter

open class DumpActivity : SourcePictureActivity() {
    /** The session's last error. Only the owner's thread uses it. */
    internal var refusal = ""
}

internal fun DumpActivity.noteRefusal(error: String) {
    refusal = error
}

/** Answers `dumpsys activity <package>`, and `press <testId> [<action>]` after it for `exact press android`. */
internal fun ExactActivity.dumpScreen(writer: PrintWriter, args: Array<String>?) {
    // The activity's own page comes before the windows over it and those of other activities.
    val windows = WindowInspector.getGlobalWindowViews().sortedByDescending { it === window.decorView }
    if (args?.getOrNull(0) != "press" || args.size < 2) return dumpScreen(writer, windows)
    // A refusal that came before this press is not its own.
    owner.submitSync { refusal = "" }
    var answer = pressElement(args[1], args.getOrNull(2), windows)
    if (answer == listOf("done")) {
        // The press runs on the owner's thread, before this.
        val why = owner.submitSync { refusal }.orEmpty()
        if (why.isNotEmpty()) answer = listOf("refused", why)
    }
    writer.println("  press " + answer[0])
    for (line in answer.drop(1)) writer.println("  press-detail " + line.oneLine())
}

/** Writes what every window of the app shows, one element a line, also while the page keeps changing. */
internal fun dumpScreen(writer: PrintWriter, windows: List<View>) {
    for (window in windows) for (element in window.elements()) writer.dumpElement(element.info)
}

private class Element(private val view: View, private val virtual: Int?, val info: AccessibilityNodeInfo) {
    val testId = info.viewIdResourceName?.substringAfter(":id/").orEmpty()
    val node = virtual?.let { (view as ExactCanvasView).scene.nodes[it] }

    fun perform(action: Int): Boolean =
        if (virtual == null) view.performAccessibilityAction(action, null)
        else (view as ExactCanvasView).ax.performAction(virtual, action, null)

    fun isDisabledAction(name: String) =
        ELEMENT_ACTIONS && node != null && (view as ExactCanvasView).scene.isActionDisabled(node, name)
}

private fun View.elements(): Sequence<Element> = sequence {
    if (!isShown) return@sequence
    val view = this@elements
    if (view is ExactCanvasView) {
        for (id in view.ax.exposedVirtualIds()) {
            view.ax.createAccessibilityNodeInfo(id)?.let { yield(Element(view, id, it)) }
        }
    } else {
        view.createAccessibilityNodeInfo()?.let { yield(Element(view, null, it)) }
    }
    if (view is ViewGroup) for (i in 0 until view.childCount) yieldAll(view.getChildAt(i).elements())
}

/**
 * Runs the action [name] of the element with [testId], or its click, through its accessibility node, as a
 * screen reader does. The answer is a word, and after `unoffered` the names that the element offers.
 */
internal fun pressElement(testId: String, name: String?, windows: List<View>): List<String> {
    val element = windows.asSequence().flatMap { it.elements() }.find { it.testId == testId && it.info.isVisibleToUser }
        ?: return listOf(if (windows.any { it.mounts(testId) }) "hidden" else "missing")
    if (name == null) {
        if (!element.info.isEnabled) return listOf("disabled")
        if (!element.info.isClickable) return listOf("unpressable")
        return listOf(if (element.perform(AccessibilityNodeInfo.ACTION_CLICK)) "done" else "failed")
    }
    val offered = element.info.actionList.filter { !it.label.isNullOrEmpty() }
    val named = offered.filter { it.label.oneLine() == name.oneLine() }
    return when {
        named.size > 1 -> listOf("ambiguous")
        named.size == 1 -> listOf(if (element.perform(named[0].id)) "done" else "failed")
        element.isDisabledAction(name) -> listOf("disabled")
        else -> listOf("unoffered") + offered.map { it.label.toString() }
    }
}

/** Whether a canvas in the view has an element with [testId], also one that a screen reader cannot reach. */
private fun View.mounts(testId: String): Boolean =
    this is ExactCanvasView && scene.nodes.values.any { it.testId == testId } ||
        this is ViewGroup && (0 until childCount).any { getChildAt(it).mounts(testId) }

private fun CharSequence.oneLine() = toString().replace('\n', ' ')

private fun PrintWriter.dumpElement(info: AccessibilityNodeInfo) {
    val testId = info.viewIdResourceName?.substringAfter(":id/").orEmpty()
    val text = if (info.isPassword) "" else (info.text ?: info.contentDescription ?: "").oneLine()
    if (!info.isVisibleToUser || testId.isEmpty() && text.isEmpty()) return
    val box = Rect().also(info::getBoundsInScreen)
    println("  element [${box.left},${box.top}][${box.right},${box.bottom}] testId=\"$testId\" text=\"$text\"")
}
