import Foundation

struct FilePreviewCommand {
  private var path = ""
  private var title = ""

  @MainActor mutating func consume(_ host: SessionView, _ kind: UInt32, _ value: UInt32) -> Bool {
    switch kind {
    case 114: self = Self()
    case 115, 116:
      guard let scalar = Unicode.Scalar(value) else { break }
      if kind == 115 {
        path.unicodeScalars.append(scalar)
      } else {
        title.unicodeScalars.append(scalar)
      }
    case 117:
      host.showFile(path, title)
      self = Self()
    default: return false
    }
    return true
  }
}

final class ShownFile {
  let copies: ShareCopies
  let url: URL

  init(_ path: String, _ title: String, _ files: ExactAppFiles, resources: URL) throws {
    copies = try ShareCopies(files, resources: resources)
    let copy = try copies.capture(path)
    let suffix = copy.pathExtension
    let name =
      suffix.isEmpty || title.lowercased().hasSuffix("." + suffix.lowercased())
      ? title : title + "." + suffix
    guard !title.isEmpty, !name.hasPrefix("."), name.utf8.count <= 255,
      !name.utf8.contains(where: { [0, 47, 58, 92].contains($0) }),
      !suffix.isEmpty || (name as NSString).pathExtension.isEmpty,
      name != copy.lastPathComponent
    else {
      url = copy
      return
    }
    url = copy.deletingLastPathComponent().appendingPathComponent(name)
    try FileManager.default.moveItem(at: copy, to: url)
  }

  static func refused() {
    NSLog(
      "showFile needs a visible window and a readable app file up to 16 MiB. Check fs.read in app.json."
    )
  }
}
