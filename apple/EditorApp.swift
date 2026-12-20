import SwiftUI
import Combine
import QuartzCore
import UniformTypeIdentifiers
#if os(macOS)
import AppKit
#if FIRST_LIGHT_SPARKLE
import Sparkle

// Observe Sparkle from the menu view itself so AppKit gets a fresh enabled
// state after startup, the permission prompt and each background check.
struct CheckForUpdates: View {
    let controller: SPUStandardUpdaterController
    @State private var canCheck = false

    var body: some View {
        Button("Check for Updates…") { controller.checkForUpdates(nil) }
            .keyboardShortcut("u", modifiers: .command)
            .disabled(!canCheck)
            .onReceive(controller.updater.publisher(for: \.canCheckForUpdates)) { canCheck = $0 }
    }
}

@MainActor
final class MacUpdates: NSObject, NSApplicationDelegate {
    static let sessions = NSHashTable<Session>.weakObjects()
    let controller = SPUStandardUpdaterController(
        startingUpdater: true, updaterDelegate: nil, userDriverDelegate: nil
    )

    func applicationShouldTerminate(_ sender: NSApplication) -> NSApplication.TerminateReply {
        guard Self.sessions.allObjects.contains(where: { session in
            guard let host = session.host else { return false }
            return fl_dirty(host)
        }) else { return .terminateNow }
        let alert = NSAlert()
        alert.messageText = "You have unsaved changes."
        alert.informativeText = "Cancel to save your projects before quitting or restarting First Light."
        alert.addButton(withTitle: "Cancel")
        alert.addButton(withTitle: "Quit Without Saving")
        return alert.runModal() == .alertSecondButtonReturn ? .terminateNow : .terminateCancel
    }
}
#endif
#else
import UIKit
#endif

struct Adventure: FileDocument {
    static let readableContentTypes: [UTType] = [.data]
    var bytes: Data
    init(_ bytes: Data) { self.bytes = bytes }
    init(configuration: ReadConfiguration) throws {
        guard let data = configuration.file.regularFileContents else { throw CocoaError(.fileReadCorruptFile) }
        bytes = data
    }
    func fileWrapper(configuration: WriteConfiguration) throws -> FileWrapper {
        FileWrapper(regularFileWithContents: bytes)
    }
}

@MainActor
final class Session: ObservableObject {
    @Published var opening = false
    @Published var saving = false
    @Published var discard = false
    @Published var problem = false
    @Published var searching = false
    @Published var renaming = false
    @Published var inputText = ""
    @Published var lospec = false
    var pending: FLCommand = FLNone
    var project: Adventure?
    var projectURL: URL?
    var host: UnsafeMutableRawPointer?
    var layer: CAMetalLayer?
    var scale: CGFloat = 1

    func attach(_ metal: CAMetalLayer) {
        #if os(macOS) && FIRST_LIGHT_SPARKLE
        MacUpdates.sessions.add(self)
        #endif
        layer = metal
        host = fl_create(Unmanaged.passUnretained(metal).toOpaque())
        if host == nil { problem = true }
    }
    deinit { if let host { fl_destroy(host) } }

    func render() {
        guard let host, let layer, layer.bounds.width > 0, layer.bounds.height > 0 else { return }
        fl_render(host, UInt32(layer.bounds.width * scale), UInt32(layer.bounds.height * scale), Float(scale))
    }
    func pointer(_ p: CGPoint, _ phase: UInt32) {
        guard let host else { return }
        let cmd = fl_pointer(host, phase, Float(p.x * scale), Float(p.y * scale))
        if cmd != FLNone { perform(cmd) }
    }
    func shortcut(_ key: Character, shift: Bool) {
        guard let host, let code = key.asciiValue else { return }
        #if os(macOS)
        if fl_editing(host) {
            switch key {
            case "a": self.key("SelectAll")
            case "z": self.key(shift ? "Redo" : "Undo")
            case "v":
                if let string = NSPasteboard.general.string(forType: .string) { fl_insert_text(host, string) }
            case "x", "c":
                let selection = String(cString: fl_selection(host))
                if !selection.isEmpty {
                    NSPasteboard.general.clearContents()
                    if NSPasteboard.general.setString(selection, forType: .string), key == "x" { self.key("Delete") }
                }
            default: break
            }
            return
        }
        #endif
        let cmd = fl_shortcut(host, UInt32(code), shift)
        if cmd != FLNone { perform(cmd) }
    }
    func scroll(at p: CGPoint, dx: CGFloat, dy: CGFloat, precise: Bool = true, zoom: Bool = false) {
        guard let host else { return }
        let unit = precise ? scale : 1
        fl_scroll(host, Float(p.x * scale), Float(p.y * scale), Float(dx * unit), Float(dy * unit), precise, zoom)
    }
    func magnify(at p: CGPoint, factor: CGFloat) {
        guard let host else { return }
        fl_magnify(host, Float(p.x * scale), Float(p.y * scale), Float(factor))
    }
    func key(_ key: String, phase: UInt32 = 0) {
        if let host { fl_key(host, key, phase) }
    }
    func clearKeys() {
        if let host { fl_clear_keys(host) }
    }
    func read(_ data: Data, artwork: Bool) {
        guard let host else { return }
        problem = !data.withUnsafeBytes {
            fl_read(host, artwork, $0.bindMemory(to: UInt8.self).baseAddress, data.count)
        }
    }
    func perform(_ cmd: FLCommand, confirmed: Bool = false) {
        guard let host else { return }
        clearKeys()
        if !confirmed && (cmd == FLNew || cmd == FLBlank || cmd == FLOpen) && fl_dirty(host) {
            pending = cmd
            discard = true
            return
        }
        if cmd == FLNew || cmd == FLBlank { fl_reset(host, cmd == FLBlank); projectURL = nil }
        if cmd == FLGuide {
            let guide = URL(string: "https://markusmoenig.github.io/EldironFirstLight/guide/")!
            #if os(macOS)
            NSWorkspace.shared.open(guide)
            #else
            UIApplication.shared.open(guide)
            #endif
        }
        if cmd == FLOpen { opening = true }
        if cmd == FLRename {
            inputText = String(cString: fl_input(host))
            renaming = true
        }
        if cmd == FLLospec { lospec = true }
        if cmd == FLSearch {
            #if os(iOS)
            searching = true
            #endif
        }
        if cmd == FLSave || cmd == FLSaveAs || cmd == FLCopy {
            var count = 0
            guard let ptr = fl_bytes(host, cmd == FLCopy, &count) else { problem = true; return }
            let data = Data(bytes: ptr, count: count)
            if cmd == FLSave || cmd == FLSaveAs {
                if cmd == FLSave, let url = projectURL {
                    let scoped = url.startAccessingSecurityScopedResource()
                    defer { if scoped { url.stopAccessingSecurityScopedResource() } }
                    do {
                        try data.write(to: url, options: .atomic)
                        fl_saved(host)
                        return
                    } catch {
                        // A provider may grant read access only. Offer Save As.
                    }
                }
                #if os(macOS)
                let panel = NSSavePanel()
                panel.title = "Save Project"
                panel.prompt = "Save"
                panel.nameFieldStringValue = projectURL?.lastPathComponent ?? "Adventure.efl"
                panel.directoryURL = projectURL?.deletingLastPathComponent()
                panel.allowedContentTypes = [UTType(filenameExtension: "efl") ?? .data]
                if panel.runModal() == .OK, let url = panel.url {
                    do {
                        try data.write(to: url, options: .atomic)
                        projectURL = url
                        fl_saved(host)
                    } catch { problem = true }
                }
                #else
                project = Adventure(data)
                saving = true
                #endif
                return
            }
            #if os(macOS)
            NSPasteboard.general.clearContents()
            NSPasteboard.general.setData(data, forType: .png)
            #else
            UIPasteboard.general.image = UIImage(data: data)
            #endif
        }
        if cmd == FLPaste {
            #if os(macOS)
            let data = NSPasteboard.general.data(forType: .png) ??
                NSPasteboard.general.data(forType: .tiff).flatMap { NSBitmapImageRep(data: $0)?.representation(using: .png, properties: [:]) }
            #else
            let data = UIPasteboard.general.image?.pngData()
            #endif
            if let data { read(data, artwork: true) } else { problem = true }
        }
    }
}

#if os(macOS)
final class MetalView: NSView {
    weak var session: Session?
    override var isFlipped: Bool { true }
    override var acceptsFirstResponder: Bool { true }
    override func viewDidMoveToWindow() {
        window?.acceptsMouseMovedEvents = true
        window?.makeFirstResponder(self)
        viewDidChangeBackingProperties()
    }
    override func viewDidChangeBackingProperties() {
        session?.scale = window?.backingScaleFactor ?? 1
        layer?.contentsScale = session?.scale ?? 1
    }
    private func send(_ e: NSEvent, _ phase: UInt32) {
        session?.pointer(convert(e.locationInWindow, from: nil), phase)
    }
    override func mouseDown(with event: NSEvent) { window?.makeFirstResponder(self); send(event, 1) }
    override func mouseUp(with event: NSEvent) { send(event, 2) }
    override func mouseDragged(with event: NSEvent) { send(event, 0) }
    override func mouseMoved(with event: NSEvent) { send(event, 0) }
    override func rightMouseDown(with event: NSEvent) { send(event, 3) }
    override func rightMouseDragged(with event: NSEvent) { send(event, 0) }
    override func rightMouseUp(with event: NSEvent) { send(event, 2) }
    override func scrollWheel(with event: NSEvent) {
        session?.scroll(at: convert(event.locationInWindow, from: nil),
                        dx: event.scrollingDeltaX, dy: event.scrollingDeltaY,
                        precise: event.hasPreciseScrollingDeltas,
                        zoom: event.modifierFlags.contains(.command))
    }
    override func magnify(with event: NSEvent) {
        session?.magnify(at: convert(event.locationInWindow, from: nil), factor: 1 + event.magnification)
    }
    private func input(_ event: NSEvent) -> String {
        let special: [UInt16:String] = [48:"Tab", 53:"Escape", 51:"Backspace", 36:"Enter",
                                         123:"Left", 124:"Right", 125:"Down", 126:"Up"]
        if event.keyCode == 36 && event.modifierFlags.contains(.shift) { return "Shift+Enter" }
        return special[event.keyCode] ?? event.charactersIgnoringModifiers?.lowercased() ?? ""
    }
    override func performKeyEquivalent(with event: NSEvent) -> Bool {
        if let host = session?.host, fl_editing(host), event.modifierFlags.contains(.command),
           let letter = event.charactersIgnoringModifiers?.lowercased().first, "acxvz".contains(letter) {
            session?.shortcut(letter, shift: event.modifierFlags.contains(.shift))
            return true
        }
        return super.performKeyEquivalent(with: event)
    }
    override func keyDown(with event: NSEvent) {
        if let host = session?.host, fl_editing(host) {
            let shift = event.modifierFlags.contains(.shift)
            let command = event.modifierFlags.contains(.command)
            let nav: [UInt16:String] = [115:"Home",119:"End",123:command ? "Home" : "Left",
                                        124:command ? "End" : "Right",125:"Down",126:"Up"]
            if let move = nav[event.keyCode] { session?.key((shift ? "Shift+" : "") + move) }
            else if event.keyCode == 117 { session?.key("Delete") }
            else if [48, 53, 51, 36].contains(event.keyCode) { session?.key(input(event)) }
            else if !command, let text = event.characters { fl_insert_text(host, text) }
            else { super.keyDown(with: event) }
            return
        }
        guard !event.modifierFlags.contains(.command) else { super.keyDown(with: event); return }
        let key = input(event)
        if !event.isARepeat || key == "Backspace" { session?.key(key, phase: 1) }
    }
    override func keyUp(with event: NSEvent) {
        session?.key(input(event), phase: 2)
    }
    override func resignFirstResponder() -> Bool {
        session?.clearKeys()
        return super.resignFirstResponder()
    }
}
struct Surface: NSViewRepresentable {
    var session: Session
    func makeNSView(context: Context) -> MetalView {
        let view = MetalView()
        let layer = CAMetalLayer()
        view.layer = layer
        view.wantsLayer = true
        view.session = session
        session.attach(layer)
        return view
    }
    func updateNSView(_ view: MetalView, context: Context) {}
}
#else
final class MetalView: UIView {
    override class var layerClass: AnyClass { CAMetalLayer.self }
    weak var session: Session?
    var start: CGPoint?
    var scrolling = false
    var last: CGPoint = .zero
    // Trackpad gestures arrive independently of direct touches on iPad.
    // Leave drawing, dragging and palette taps with the touch handlers.
    func installTrackpadGestures() {
        let pan = UIPanGestureRecognizer(target: self, action: #selector(trackpadScroll(_:)))
        pan.allowedScrollTypesMask = .continuous
        pan.allowedTouchTypes = []
        addGestureRecognizer(pan)
        let pinch = UIPinchGestureRecognizer(target: self, action: #selector(trackpadPinch(_:)))
        pinch.allowedTouchTypes = [NSNumber(value: UITouch.TouchType.indirectPointer.rawValue)]
        addGestureRecognizer(pinch)
    }
    @objc private func trackpadScroll(_ gesture: UIPanGestureRecognizer) {
        let d = gesture.translation(in: self)
        gesture.setTranslation(.zero, in: self)
        session?.scroll(at: gesture.location(in: self), dx: d.x, dy: d.y)
    }
    @objc private func trackpadPinch(_ gesture: UIPinchGestureRecognizer) {
        session?.magnify(at: gesture.location(in: self), factor: gesture.scale)
        gesture.scale = 1
    }
    override var canBecomeFirstResponder: Bool { true }
    override func didMoveToWindow() {
        super.didMoveToWindow()
        if window != nil { becomeFirstResponder() }
        contentScaleFactor = window?.screen.scale ?? 1
        session?.scale = contentScaleFactor
    }
    private func input(_ press: UIPress, releasing: Bool = false) -> String? {
        guard let key = press.key, releasing || key.modifierFlags.intersection([.command, .control, .alternate]).isEmpty else { return nil }
        switch key.keyCode {
        case .keyboardLeftArrow: return "Left"
        case .keyboardRightArrow: return "Right"
        case .keyboardUpArrow: return "Up"
        case .keyboardDownArrow: return "Down"
        case .keyboardReturnOrEnter: return key.modifierFlags.contains(.shift) ? "Shift+Enter" : "Enter"
        case .keyboardEscape: return "Escape"
        case .keyboardTab: return "Tab"
        default:
            let letter = key.charactersIgnoringModifiers.lowercased()
            return letter.count == 1 && letter.first?.isLetter == true || ["1", "2", "3", "4", "5"].contains(letter) ? letter : nil
        }
    }
    override func pressesBegan(_ presses: Set<UIPress>, with event: UIPressesEvent?) {
        var unhandled = presses
        for press in presses {
            guard let key = input(press) else { continue }
            session?.key(key, phase: 1)
            unhandled.remove(press)
        }
        if !unhandled.isEmpty { super.pressesBegan(unhandled, with: event) }
    }
    override func pressesEnded(_ presses: Set<UIPress>, with event: UIPressesEvent?) {
        for press in presses {
            if let key = input(press, releasing: true) { session?.key(key, phase: 2) }
        }
        super.pressesEnded(presses, with: event)
    }
    override func pressesCancelled(_ presses: Set<UIPress>, with event: UIPressesEvent?) {
        session?.clearKeys()
        super.pressesCancelled(presses, with: event)
    }
    override func resignFirstResponder() -> Bool {
        session?.clearKeys()
        return super.resignFirstResponder()
    }
    override func touchesBegan(_ touches: Set<UITouch>, with event: UIEvent?) {
        if !isFirstResponder { becomeFirstResponder() }
        guard let p = touches.first?.location(in: self) else { return }
        last = p
        if p.x < bounds.width * 0.21 { start = p }
        else { session?.pointer(p, 1) }
    }
    override func touchesMoved(_ touches: Set<UITouch>, with event: UIEvent?) {
        guard let p = touches.first?.location(in: self) else { return }
        if let start {
            if abs(p.y - start.y) > 4 { scrolling = true }
            if scrolling { session?.scroll(at: start, dx: 0, dy: p.y - last.y) }
        } else { session?.pointer(p, 0) }
        last = p
    }
    override func touchesEnded(_ touches: Set<UITouch>, with event: UIEvent?) {
        if let start, !scrolling { session?.pointer(start, 1) }
        session?.pointer(last, 2)
        scrolling = false
        start = nil
    }
    override func touchesCancelled(_ touches: Set<UITouch>, with event: UIEvent?) {
        session?.pointer(last, 2)
        scrolling = false
        start = nil
    }
}
struct Surface: UIViewRepresentable {
    var session: Session
    func makeUIView(context: Context) -> MetalView {
        let view = MetalView()
        view.session = session
        view.installTrackpadGestures()
        session.attach(view.layer as! CAMetalLayer)
        return view
    }
    func updateUIView(_ view: MetalView, context: Context) {}
}
#endif

struct Workspace: View {
    @StateObject var session = Session()
    @State var search = ""
    @State var paletteQuery = ""
    @Environment(\.scenePhase) var phase
    let timer = Timer.publish(every: 1.0/30, on: .main, in: .common).autoconnect()
    var body: some View {
        Surface(session: session)
            .focusedSceneObject(session)
            .onReceive(timer) { _ in if phase == .active { session.render() } }
            .onChange(of: phase) { _, _ in session.clearKeys() }
            .alert("Discard unsaved changes?", isPresented: $session.discard) {
                Button("Discard", role: .destructive) { session.perform(session.pending, confirmed: true) }
                Button("Cancel", role: .cancel) {}
            }
            .alert("Could not complete this operation", isPresented: $session.problem) { Button("OK") {} }
            .alert("Find a Lospec palette", isPresented: $session.lospec) {
                TextField("Palette name or link", text: $paletteQuery)
                Button("Find") {
                    for c in paletteQuery.prefix(160) { session.key(String(c)) }
                    session.key("Enter")
                }
                Button("Cancel", role: .cancel) { session.key("Escape") }
            }
            .alert("Edit Text", isPresented: $session.renaming) {
                TextField("New text", text: $session.inputText)
                Button("Apply") {
                    if let host = session.host { fl_commit_input(host, session.inputText) }
                }
                Button("Cancel", role: .cancel) { session.key("Escape") }
            }
            .alert("Find brushes", isPresented: $session.searching) {
                TextField("Name or role", text: $search)
                Button("Find") {
                    session.key("Escape")
                    session.key("/")
                    session.key(search)
                    session.key("Enter")
                }
                Button("Clear") { search = ""; session.key("Escape") }
            }
            .fileImporter(isPresented: $session.opening, allowedContentTypes: [.data]) { result in
                guard let url = try? result.get() else { return }
                let scoped = url.startAccessingSecurityScopedResource()
                defer { if scoped { url.stopAccessingSecurityScopedResource() } }
                do {
                    session.read(try Data(contentsOf: url), artwork: false)
                    if !session.problem { session.projectURL = url }
                }
                catch { session.problem = true }
            }
            .fileExporter(isPresented: $session.saving, document: session.project,
                          contentType: .data, defaultFilename: "Adventure.efl") { result in
                if case .success(let url) = result, let h = session.host {
                    session.projectURL = url
                    fl_saved(h)
                }
            }
    }
}

struct EditorCommands: Commands {
    @FocusedObject private var session: Session?

    private func command(_ title: String, _ key: Character, shift: Bool = false) -> some View {
        Button(title) { session?.shortcut(key, shift: shift) }
            .keyboardShortcut(KeyEquivalent(key), modifiers: shift ? [.command, .shift] : .command)
            .disabled(session == nil)
    }

    var body: some Commands {
        CommandGroup(replacing: .newItem) {
            command("New Project…", "n")
            command("New Blank Project", "n", shift: true)
            Divider()
            command("Open…", "o")
            Divider()
            command("Save", "s")
            command("Save As…", "s", shift: true)
        }
        CommandGroup(replacing: .saveItem) {}
        CommandGroup(replacing: .undoRedo) {
            command("Undo", "z")
            command("Redo", "z", shift: true)
        }
        CommandGroup(replacing: .pasteboard) {
            Divider()
            command("Copy Artwork", "c")
            command("Paste", "v")
            Divider()
            command("Find Brush…", "f")
        }
        CommandGroup(after: .toolbar) {
            command("Plan", "1")
            command("3D", "2")
            command("Plan + 3D", "3")
            Divider()
            command("Fit Plan", "0")
        }
        CommandMenu("Tools") {
            command("Place", "b", shift: true)
            command("Erase", "e", shift: true)
            command("Pick", "i", shift: true)
            command("Room", "r", shift: true)
            command("Select", "v", shift: true)
        }
        CommandMenu("Play") {
            command("Play in Editor", "p")
            command("Full Screen Play", "p", shift: true)
            Divider()
            command("Play Here in Editor", "k")
            command("Full Screen Here", "k", shift: true)
            Divider()
            command("Stop Play", ".")
        }
        CommandGroup(replacing: .help) {
            command("Creator’s Guide", "/")
            Link("Downloads and Updates", destination: URL(string: "https://markusmoenig.github.io/EldironFirstLight/#downloads")!)
        }
    }
}

@main
struct FirstLight: App {
    #if os(macOS) && FIRST_LIGHT_SPARKLE
    @NSApplicationDelegateAdaptor(MacUpdates.self) private var updates
    #endif
    var body: some Scene {
        WindowGroup("Eldiron: First Light") {
            Workspace()
                .preferredColorScheme(.dark)
                #if os(macOS)
                .frame(minWidth: 850, minHeight: 580)
                #endif
        }
        .commands {
            EditorCommands()
            #if os(macOS) && FIRST_LIGHT_SPARKLE
            CommandGroup(after: .appInfo) {
                CheckForUpdates(controller: updates.controller)
            }
            #endif
        }
        #if os(macOS)
        .defaultSize(width: 1280, height: 800)
        #endif
    }
}
