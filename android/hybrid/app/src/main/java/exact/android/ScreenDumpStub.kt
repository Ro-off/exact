@file:Suppress("UNUSED_PARAMETER")
package exact.android

import java.io.PrintWriter

typealias DumpActivity = exact.android.images.SourcePictureActivity

internal inline fun ExactActivity.dumpScreen(writer: PrintWriter, args: Array<String>?) {}
internal inline fun DumpActivity.noteRefusal(error: String) {}
