import PDFKit

final class SessionView: NSView {
  var retired = false
}

try MainActor.assumeIsolated {
  _ = NSApplication.shared
  let root = FileManager.default.temporaryDirectory.appendingPathComponent(UUID().uuidString)
  try FileManager.default.createDirectory(at: root, withIntermediateDirectories: true)
  defer { try? FileManager.default.removeItem(at: root) }
  let files = ExactAppFiles(home: root.path, mac: ("test", root.path))
  let folder = root.appendingPathComponent("test")
  try FileManager.default.createDirectory(at: folder, withIntermediateDirectories: false)
  try Data(#"["app:/tmp"]"#.utf8).write(to: root.appendingPathComponent("ExactShareReads.json"))
  let original = folder.appendingPathComponent("sent.pdf")
  var page = CGRect(x: 0, y: 0, width: 240, height: 320)
  let context = CGContext(original as CFURL, mediaBox: &page, nil)!
  context.beginPDFPage(nil)
  context.fill(CGRect(x: 20, y: 30, width: 100, height: 100))
  context.endPDFPage()
  context.closePDF()
  let owner = NSWindow()
  let file = try ShownFile("app:/tmp/sent.pdf", "Plan", files, resources: root)
  FilePreviewWindow.open(file, in: owner)
  let window = owner.childWindows!.first as! FilePreviewWindow
  let preview = window.contentView as! QLPreviewView
  let shown = preview.previewItem as! URL
  precondition(shown != original && shown == file.url, "preview received the original")
  precondition(window.title == "Plan.pdf" && PDFDocument(url: shown)?.pageCount == 1)
  window.close()
  precondition(!FileManager.default.fileExists(atPath: shown.path))
  precondition(PDFDocument(url: original)?.pageCount == 1)
}
