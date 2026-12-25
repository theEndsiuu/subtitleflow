import SwiftUI
import AppKit
import UniformTypeIdentifiers

let videoTypes = ["mp4", "mov", "mkv", "m4v"]
let accent = Color(red: 0.39, green: 0.36, blue: 1.0)

final class Model: ObservableObject {
    @Published var video: URL?
    @Published var words: Double = 4
    @Published var running = false
    @Published var percent: Int?
    @Published var srt: URL?
    @Published var count = ""
    @Published var error: String?
    @Published var targeted = false

    func pick(_ url: URL) {
        guard !running else { return }
        srt = nil
        if videoTypes.contains(url.pathExtension.lowercased()) {
            video = url
            error = nil
        } else {
            error = "Bu video fayl emas. MP4, MOV, MKV yoki M4V tanlang."
        }
    }

    func choose() {
        let panel = NSOpenPanel()
        panel.allowedContentTypes = videoTypes.compactMap { UTType(filenameExtension: $0) }
        if panel.runModal() == .OK, let url = panel.url { pick(url) }
    }

    func start() {
        guard let video = video, let exe = Bundle.main.executableURL else { return }

        let max = String(Int(words))
        running = true
        percent = 0
        srt = nil
        error = nil

        let downloads = FileManager.default.urls(for: .downloadsDirectory, in: .userDomainMask).first
            ?? FileManager.default.homeDirectoryForCurrentUser.appendingPathComponent("Downloads")

        let formatter = DateFormatter()
        formatter.dateFormat = "yyyyMMdd-HHmmss"
        let logURL = downloads.appendingPathComponent("SubtitleFlow-\(formatter.string(from: Date())).log")

        DispatchQueue.global(qos: .userInitiated).async {
            let process = Process()
            process.executableURL = exe.deletingLastPathComponent().appendingPathComponent("subtitleflow")
            process.arguments = ["transcribe", video.path, max]

            let out = Pipe()
            let err = Pipe()
            process.standardOutput = out
            process.standardError = err

            let group = DispatchGroup()
            let lock = NSLock()

            var output = ""
            var log = ""
            var readError: String?

            FileManager.default.createFile(atPath: logURL.path, contents: nil)
            let logHandle = try? FileHandle(forWritingTo: logURL)

            func writeLog(_ text: String) {
                lock.lock()
                defer { lock.unlock() }
                if let data = text.data(using: .utf8) {
                    try? logHandle?.write(contentsOf: data)
                }
            }

            writeLog("""
            SubtitleFlow diagnostic log
            Date: \(Date())
            Video: \(video.path)
            Backend: \(process.executableURL?.path ?? "unknown")
            ----------------------------------------

            """)

            func readPipe(_ pipe: Pipe, isError: Bool) {
                group.enter()
                DispatchQueue.global(qos: .utility).async {
                    let handle = pipe.fileHandleForReading
                    var collected = ""
                    var pending = ""

                    func processProgressLine(_ line: String) {
                        let text = line.trimmingCharacters(in: .whitespacesAndNewlines)
                        if text.hasSuffix("%"),
                           let p = Int(text.dropLast().trimmingCharacters(in: .whitespaces)),
                           (0...100).contains(p) {
                            DispatchQueue.main.async {
                                self.percent = p
                            }
                        }
                    }

                    while true {
                        let data = handle.availableData
                        if data.isEmpty { break }

                        let chunk = String(decoding: data, as: UTF8.self)
                        collected += chunk

                        writeLog((isError ? "[stderr] " : "[stdout] ") + chunk)

                        if isError {
                            for character in chunk {
                                if character == "\r" || character == "\n" {
                                    processProgressLine(pending)
                                    pending = ""
                                } else {
                                    pending.append(character)
                                }
                            }
                        }
                    }

                    if isError {
                        processProgressLine(pending)
                    }

                    lock.lock()
                    if isError {
                        log += collected
                    } else {
                        output += collected
                    }
                    lock.unlock()

                    group.leave()
                }
            }

            readPipe(out, isError: false)
            readPipe(err, isError: true)

            do {
                try process.run()
                writeLog("\n[INFO] Backend process started.\n")
                process.waitUntilExit()
                group.wait()
                writeLog("\n[INFO] Exit code: \(process.terminationStatus)\n")
            } catch {
                readError = error.localizedDescription
                writeLog("\n[ERROR] \(error.localizedDescription)\n")
            }

            try? logHandle?.close()

            lock.lock()
            let finalOutput = output
            let finalLog = log
            lock.unlock()

            func value(_ key: String) -> String? {
                finalOutput.split(separator: "\n")
                    .first { $0.hasPrefix(key) }
                    .map { String($0.dropFirst(key.count)) }
            }

            DispatchQueue.main.async {
                self.running = false

                if let readError {
                    self.error = readError + "\nLog: " + logURL.path
                } else if process.terminationStatus == 0,
                          let path = value("SRT ready: ") {
                    self.srt = URL(fileURLWithPath: path)
                    self.count = value("Subtitrlar: ") ?? "?"
                } else {
                    self.error = "Subtitr yaratib bo‘lmadi.\n" +
                        (finalLog.isEmpty ? "Backend exit code: \(process.terminationStatus)" : finalLog) +
                        "\nLog: " + logURL.path
                }
            }
        }
    }
}

extension View {
    @ViewBuilder func glass(_ radius: CGFloat, tint: Color? = nil) -> some View {
        if #available(macOS 26.0, *) {
            self.glassEffect(.regular.tint(tint).interactive(), in: .rect(cornerRadius: radius))
        } else {
            self.background(tint ?? Color.white.opacity(0.1)).cornerRadius(radius)
        }
    }
}

struct ContentView: View {
    @StateObject private var model = Model()

    var body: some View {
        VStack(spacing: 18) {
            Text("SubtitleFlow").font(.system(size: 30, weight: .bold))
            Text("O‘zbekcha nutqdan tayyor subtitr").opacity(0.7)

            Button(action: model.choose) {
                VStack(spacing: 8) {
                    Image(systemName: model.video == nil ? "arrow.down.doc" : "film").font(.system(size: 34))
                    Text(model.video?.lastPathComponent ?? "Videoni shu yerga tashlang yoki bosing")
                        .multilineTextAlignment(.center)
                }
                .frame(maxWidth: .infinity, minHeight: 130, maxHeight: .infinity)
                .padding(.horizontal, 12)
                .contentShape(Rectangle())
            }
            .buttonStyle(PlainButtonStyle())
            .glass(24, tint: model.targeted ? accent.opacity(0.5) : nil)
            .disabled(model.running)

            VStack(spacing: 6) {
                Text("Bitta qatorda ko‘pi bilan \(Int(model.words)) ta so‘z")
                Slider(value: $model.words, in: 1...10, step: 1).disabled(model.running)
            }
            .padding(16)
            .glass(20)

            Button(action: model.start) {
                Text("Subtitr yaratish")
                    .font(.system(size: 17, weight: .semibold))
                    .frame(maxWidth: .infinity, minHeight: 48)
                    .contentShape(Rectangle())
            }
            .buttonStyle(PlainButtonStyle())
            .glass(24, tint: accent)
            .disabled(model.video == nil || model.running)
            .opacity(model.video == nil || model.running ? 0.5 : 1)

            if model.running {
                VStack(spacing: 6) {
                    Text("\(model.percent ?? 0)%")
                        .font(.headline)
                    ProgressView(value: Double(min(model.percent ?? 0, 100)), total: 100)
                }
            }
            if let srt = model.srt {
                Text("Tayyor! \(model.count) ta subtitr").font(.headline)
                Text(srt.lastPathComponent).opacity(0.7)
                HStack {
                    Button("Faylni ko‘rish") {
                        let p = Process()
                        p.executableURL = URL(fileURLWithPath: "/usr/bin/open")
                        p.arguments = ["-t", srt.path]
                        try? p.run()
                    }
                    Button("Finder’da ko‘rsatish") {
                        NSWorkspace.shared.activateFileViewerSelecting([srt])
                    }
                }
            }
            if let error = model.error {
                ScrollView { Text(error).foregroundColor(.orange) }.frame(maxHeight: 80)
            }
        }
        .padding(24)
        .frame(minWidth: 420, maxWidth: 760, minHeight: 640, maxHeight: 900).frame(maxWidth: .infinity, maxHeight: .infinity)
        .background(LinearGradient(
            gradient: Gradient(colors: [Color(red: 0.10, green: 0.08, blue: 0.30), Color(red: 0.05, green: 0.30, blue: 0.40), Color(red: 0.28, green: 0.08, blue: 0.32)]),
            startPoint: .topLeading, endPoint: .bottomTrailing).ignoresSafeArea())
        .preferredColorScheme(.dark)
        .onDrop(of: [UTType.fileURL], isTargeted: $model.targeted) { providers in
            _ = providers.first?.loadObject(ofClass: URL.self) { url, _ in
                if let url = url { DispatchQueue.main.async { model.pick(url) } }
            }
            return true
        }
        .onAppear {
            NSApp.setActivationPolicy(.regular)
            NSApp.activate(ignoringOtherApps: true)
            DispatchQueue.main.async {
                NSApp.windows.first?.contentMinSize = NSSize(width: 420, height: 640)
                NSApp.windows.first?.contentMaxSize = NSSize(width: 760, height: 900)
            }
        }
    }
}

@main
struct SubtitleFlowApp: App {
    var body: some Scene {
        WindowGroup("SubtitleFlow") { ContentView() }.windowStyle(HiddenTitleBarWindowStyle())
    }
}