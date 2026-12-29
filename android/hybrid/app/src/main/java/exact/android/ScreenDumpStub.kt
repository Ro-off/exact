@file:Suppress("UNUSED_PARAMETER")
package exact.android

import java.io.PrintWriter

internal const val SCREEN_DUMP = false

internal inline fun ExactActivity.dumpScreen(writer: PrintWriter, args: Array<String>?) {}
