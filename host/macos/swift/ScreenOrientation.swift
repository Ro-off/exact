import AppKit

@MainActor func sampleOrientation(_ window: NSWindow, _ reading: inout SchemeReading) {
  guard let screen = window.screen ?? NSScreen.main else { return }
  let key = NSDeviceDescriptionKey("NSScreenNumber")
  let id = screen.deviceDescription[key] as? CGDirectDisplayID
  let degrees = id.map(CGDisplayRotation) ?? 0
  reading.display |= displayOrientation(screen.frame.size, degrees)
}

func displayOrientation(_ size: CGSize, _ degrees: Double) -> UInt32 {
  let turns = UInt32(truncatingIfNeeded: Int((degrees / 90).rounded())) & 3
  let wide = turns.isMultiple(of: 2) ? size.width > size.height : size.height > size.width
  let kind = [UInt32(0), 2, 1, 3][Int((turns + (wide ? 1 : 0)) % 4)]
  return (kind | turns << 2) << 21
}
