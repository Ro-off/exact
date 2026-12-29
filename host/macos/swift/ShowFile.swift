import AppKit
import Quartz

@MainActor final class FilePreviewWindow: NSWindow {
  private var file: ShownFile?
  private var source = ""

  static func open(_ path: String, in owner: NSWindow, capture: () throws -> ShownFile) {
    for case let preview as FilePreviewWindow in owner.childWindows ?? []
    where preview.source.utf8.elementsEqual(path.utf8) {
      preview.makeKeyAndOrderFront(nil)
      return
    }
    guard let file = try? capture() else { return ShownFile.refused() }
    let frame = NSRect(x: 0, y: 0, width: 640, height: 720)
    guard let preview = QLPreviewView(frame: frame) else { return ShownFile.refused() }
    let window = FilePreviewWindow(
      contentRect: frame, styleMask: [.titled, .closable, .resizable], backing: .buffered,
      defer: false)
    window.isReleasedWhenClosed = false
    window.source = path
    window.file = file
    window.title = file.url.lastPathComponent
    window.contentView = preview
    preview.shouldCloseWithWindow = false
    preview.previewItem = file.url as NSURL
    window.center()
    owner.addChildWindow(window, ordered: .above)
    window.makeKeyAndOrderFront(nil)
  }

  override func close() {
    (contentView as? QLPreviewView)?.close()
    file?.copies.retire()
    file = nil
    parent?.removeChildWindow(self)
    super.close()
  }
}

extension SessionView {
  func showFile(_ path: String, _ title: String) {
    guard !retired, let window, let resources = Bundle.main.resourceURL else {
      return ShownFile.refused()
    }
    FilePreviewWindow.open(path, in: window) {
      let files = ExactAppFiles(
        home: NSHomeDirectory(), mac: (Bundle.main.bundleIdentifier ?? "", NSTemporaryDirectory()))
      return try ShownFile(path, title, files, resources: resources)
    }
  }

  func closeFilePreviews() {
    for case let preview as FilePreviewWindow in window?.childWindows ?? [] { preview.close() }
  }
}
