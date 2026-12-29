import UIKit

@MainActor
func roundedCards(dark: Bool, reference: Bool) -> SessionView {
  let host = SessionView(frame: CGRect(x: 0, y: 0, width: 300, height: 216))
  host.backgroundColor = .gray
  for i in 0..<12 {
    let box = SceneBox(frame: CGRect(x: i % 3 * 100 + 4, y: i / 3 * 54 + 3, width: 92, height: 48))
    let id = UInt32(i + 1)
    host.addSubview(box)
    host.views[id] = box
    box.host = host
    box.tag = Int(id)
    var node = ExactSceneNode()
    (node.node, node.width, node.height) = (id, 92, 48)
    var clip = ExactSceneClipRect()
    (clip.width, clip.height) = (92, 48)
    var paint = ExactScenePaint()
    let fill: UInt32 = dark ? 0x2020_20ff : 0xffff_ffff
    (paint.background_light, paint.background_dark) = (fill, fill)
    (paint.top_left_x, paint.top_left_y, paint.top_right_x, paint.top_right_y) = (18, 18, 18, 18)
    (paint.bottom_left_x, paint.bottom_left_y, paint.bottom_right_x, paint.bottom_right_y) =
      (18, 18, 18, 18)
    let scene = host.snapshot!
    (scene.nodes[id], scene.clips[id], scene.paints[id]) = (node, clip, paint)
    host.style(id)
    let child: UIView
    switch i {
    case 0:
      let text = UILabel()
      text.text = "Card"
      text.textColor = dark ? .white : .black
      child = text
    case 4: child = SceneControl()
    case 7: child = SceneBox()
    case 10: child = UIScrollView()
    default: child = UIImageView()
    }
    child.frame = CGRect(x: 10, y: 10, width: 50, height: 24)
    if i != 0 { child.backgroundColor = .orange }
    box.addSubview(child)
    switch i {
    case 1: child.frame.origin = .zero
    case 2:
      child.layer.shadowOpacity = 1
      child.layer.shadowOffset = CGSize(width: -10, height: -10)
    case 3: child.transform = CGAffineTransform(rotationAngle: 0.6)
    case 4:
      (child as! SceneControl).isHighlighted = true
      child.transform = CGAffineTransform(translationX: -10, y: -10)
    case 5:
      let track = CABasicAnimation(keyPath: "backgroundColor")
      track.fromValue = UIColor.blue.cgColor
      track.toValue = UIColor.red.cgColor
      track.duration = 60
      child.layer.speed = 0
      child.layer.add(track, forKey: "fill")
    case 6:
      child.frame.origin = .zero
      box.layoutIfNeeded()
      child.removeFromSuperview()
      child.frame.origin = CGPoint(x: 10, y: 10)
      box.addSubview(child)
    case 7:
      let inner = UIView(frame: child.bounds.insetBy(dx: -12, dy: -12))
      inner.backgroundColor = .blue
      child.addSubview(inner)
      child.clipsToBounds = true
    case 8: child.frame = CGRect(x: 0, y: 20, width: 92, height: 8)
    case 9: child.frame.origin.x = -1
    case 11: child.frame.origin = CGPoint(x: 6, y: 6)
    default: break
    }
    box.layoutIfNeeded()
    let clipped = ![0, 6, 7, 8, 11].contains(i)
    precondition(box.layer.masksToBounds == clipped, "unexpected mask on card \(i)")
    if reference { box.layer.masksToBounds = true }
  }
  host.layoutIfNeeded()
  return host
}

@MainActor
func checkRoundedCards() {
  for dark in [false, true] {
    func pixels(_ reference: Bool) -> [UInt32] {
      let host = roundedCards(dark: dark, reference: reference)
      var data = [UInt32](repeating: 0, count: 300 * 216)
      data.withUnsafeMutableBytes { bytes in
        let context = CGContext(
          data: bytes.baseAddress, width: 300, height: 216, bitsPerComponent: 8,
          bytesPerRow: 1200, space: CGColorSpaceCreateDeviceRGB(),
          bitmapInfo: CGImageAlphaInfo.premultipliedLast.rawValue)!
        host.layer.render(in: context)
      }
      return data
    }
    let actual = pixels(false)
    let expected = pixels(true)
    for i in actual.indices where actual[i] != expected[i] {
      let x = abs(CGFloat(i % 100) - 49.5) - 28
      let y = abs(CGFloat(i / 300 % 54) - 26.5) - 6
      precondition(x > 0 && y > 0 && abs(hypot(x, y) - 18) <= 1, "pixel \(i), dark \(dark)")
    }
  }
}
