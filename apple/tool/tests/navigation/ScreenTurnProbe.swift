import UIKit

final class SessionView: UIView {}

@main
struct ScreenTurnProbe {
  static func main() {
    // Safari on iOS 26.5. The phone refuses upside down, so only the pad has a reading there.
    let rows: [(UIInterfaceOrientation, String, Int?, Int)] = [
      (.portrait, "portrait-primary", 0, 90),
      (.landscapeRight, "landscape-primary", 90, 0),
      (.portraitUpsideDown, "portrait-secondary", nil, 270),
      (.landscapeLeft, "landscape-secondary", 270, 180),
    ]
    let types = [
      "portrait-primary", "portrait-secondary", "landscape-primary", "landscape-secondary",
    ]
    for (position, type, phone, tablet) in rows {
      for pad in [false, true] {
        let bits = Int(screenBits(position, pad: pad) >> 21)
        precondition(types[bits & 3] == type)
        precondition((bits >> 2) * 90 == (pad ? tablet : phone ?? 180))
      }
    }
    print("Screen turns passed")
  }
}
