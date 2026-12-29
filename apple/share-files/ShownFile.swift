import Foundation

struct FilePreviewCommand {
  private var path = ""
  private var title = ""

  @MainActor mutating func consume(_ host: SessionView, _ kind: UInt32, _ value: UInt32) -> Bool {
    switch kind {
    case 116: self = Self()
    case 117, 118:
      guard let scalar = Unicode.Scalar(value) else { break }
      if kind == 117 {
        path.unicodeScalars.append(scalar)
      } else {
        title.unicodeScalars.append(scalar)
      }
    case 119:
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
    url = try copies.capture(path) { source in
      let suffix = source.pathExtension
      let name =
        suffix.isEmpty || title.lowercased().hasSuffix("." + suffix.lowercased())
        ? title : title + "." + suffix
      guard !title.isEmpty, !name.hasPrefix("."), name.utf8.count <= 255,
        !name.utf8.contains(where: { [0, 47, 58, 92].contains($0) }),
        !suffix.isEmpty || (name as NSString).pathExtension.isEmpty
      else { return source.lastPathComponent }
      return name
    }
  }

  static func refused() {
    NSLog(
      "showFile needs a visible window and a readable app file up to 16 MiB. Check fs.read in app.json."
    )
  }
}
