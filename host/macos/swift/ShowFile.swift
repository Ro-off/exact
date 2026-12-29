import AppKit
import Quartz

@MainActor final class FilePreviewWindow: NSWindow {
  private var file: ShownFile?

  static func open(_ file: ShownFile, in owner: NSWindow) {
    let frame = NSRect(x: 0, y: 0, width: 640, height: 720)
    guard let preview = QLPreviewView(frame: frame) else { return ShownFile.refused() }
    let window = FilePreviewWindow(
      contentRect: frame, styleMask: [.titled, .closable, .resizable], backing: .buffered,
      defer: false)
    window.isReleasedWhenClosed = false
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
    let files = ExactAppFiles(
      home: NSHomeDirectory(), mac: (Bundle.main.bundleIdentifier ?? "", NSTemporaryDirectory()))
    guard !retired, let window, let resources = Bundle.main.resourceURL,
      let file = try? ShownFile(path, title, files, resources: resources)
    else { return ShownFile.refused() }
    FilePreviewWindow.open(file, in: window)
  }

  func closeFilePreviews() {
    for case let preview as FilePreviewWindow in window?.childWindows ?? [] { preview.close() }
  }
}
