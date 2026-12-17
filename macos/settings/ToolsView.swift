// "추천 도구" 화면(#1196). Kkaebi는 설치하지 않는다: 명령을 새 탭에 글로 넣어 드리고(Enter 없음), 줄을 복사해 드릴 뿐이다.
import AppKit
import SwiftUI

let toolsSidebarID = "tools"

@MainActor
final class ToolsModel: ObservableObject {
    enum Phase: Equatable {
        case loading
        case loaded(ToolsReport)
        case failed(String)
    }

    @Published var phase: Phase = .loading
    /// 마지막 동작의 안내(성공) 글과 오류 글
    @Published var notice: String?
    @Published var error: String?
    @Published var busy = false

    let actions: ToolsActions
    private let loader: () -> Result<ToolsReport, SettingsError>
    private var started = false

    /// 개발용: KKAEBI_TOOLS_FIXTURE=JSON 경로(그림 찍기). 있으면 깨비를 부르지 않고 이 파일을 읽는다
    static func defaultLoader() -> () -> Result<ToolsReport, SettingsError> {
        if let p = ProcessInfo.processInfo.environment["KKAEBI_TOOLS_FIXTURE"], !p.isEmpty {
            return {
                do { return .success(try ToolsReport.parse(Data(contentsOf: URL(fileURLWithPath: p)))) } catch {
                    return .failure(SettingsError("시험용 파일을 읽지 못했습니다: \(error.localizedDescription)"))
                }
            }
        }
        return { Runner.loadTools() }
    }

    init(actions: ToolsActions? = nil, loader: (() -> Result<ToolsReport, SettingsError>)? = nil) {
        self.actions = actions ?? .live(
            copy: { s in
                let pb = NSPasteboard.general
                pb.clearContents()
                pb.setString(s, forType: .string)
            },
            open: { NSWorkspace.shared.open($0) })
        self.loader = loader ?? Self.defaultLoader()
    }

    /// 처음 화면에 나올 때 한 번 읽는다
    func loadIfNeeded() {
        guard !started else { return }
        started = true
        reload()
    }

    func reload() {
        let loader = self.loader
        Task {
            let r = await Task.detached { loader() }.value
            switch r {
            case .success(let report): phase = .loaded(report)
            case .failure(let e): phase = .failed(e.message)
            }
        }
    }

    func insert(_ text: String, what: String) {
        guard !busy else { return }
        busy = true; notice = nil; error = nil
        let actions = self.actions
        Task {
            let r = await Task.detached { actions.insertIntoNewTab(text) }.value
            busy = false
            switch r {
            case .success(let tab): notice = "\(tab)번 새 탭에 \(what)을 넣었습니다. 실행하려면 그 탭에서 Enter를 누르세요"
            case .failure(let e): error = e.message
            }
        }
    }

    func copyLine(_ line: String) {
        actions.copy(line)
        error = nil
        notice = "복사했습니다. 셸 설정 파일에 붙여 넣으세요"
    }

    func openHomepage(_ s: String?) {
        if !actions.openHomepage(s) { error = "열 수 없는 주소입니다" }
    }
}

struct ToolsView: View {
    @ObservedObject var model: ToolsModel

    var body: some View {
        VStack(spacing: 0) {
            ScrollView {
                VStack(alignment: .leading, spacing: 16) {
                    Text("Kkaebi는 설치하지 않습니다. 명령을 새 탭에 넣어 드리고, Enter는 직접 누릅니다.")
                        .font(.callout)
                        .foregroundStyle(.secondary)
                        .fixedSize(horizontal: false, vertical: true)
                    if !model.actions.canInsert {
                        Label(toolsNeedAppMessage, systemImage: "info.circle")
                            .font(.callout)
                            .foregroundStyle(.orange)
                    }
                    switch model.phase {
                    case .loading:
                        HStack { Spacer(); ProgressView(); Spacer() }.padding(.top, 40)
                    case .failed(let msg):
                        ErrorBanner(message: msg) { model.reload() }
                    case .loaded(let report):
                        loaded(report)
                    }
                }
                .padding(20)
            }
            if model.notice != nil || model.error != nil {
                Divider()
                HStack(spacing: 8) {
                    if let e = model.error {
                        Image(systemName: "exclamationmark.triangle.fill").foregroundStyle(.red)
                        Text(e).textSelection(.enabled)
                    } else if let n = model.notice {
                        Image(systemName: "checkmark.circle.fill").foregroundStyle(.green)
                        Text(n)
                    }
                    Spacer()
                }
                .font(.callout)
                .padding(.horizontal, 20).padding(.vertical, 10)
            }
        }
        .navigationTitle("추천 도구")
        .onAppear { model.loadIfNeeded() }
    }

    @ViewBuilder private func loaded(_ report: ToolsReport) -> some View {
        HStack(spacing: 10) {
            if let cmd = report.setupCommand {
                Button {
                    model.insert(cmd, what: "한 번에 설치·설정 명령")
                } label: {
                    Label("한 번에 설치·설정", systemImage: "wand.and.stars")
                }
                .controlSize(.large)
                .disabled(!model.actions.canInsert || model.busy)
                .accessibilityLabel("한 번에 설치·설정 명령을 새 탭에 넣기")
            }
            Spacer()
            Button { model.reload() } label: { Label("다시 확인", systemImage: "arrow.clockwise") }
                .accessibilityLabel("도구 목록을 다시 확인")
        }
        if let shell = report.shell {
            Text("셸: \(shell)" + (report.rcFile.map { " · 설정 파일: \($0)" } ?? ""))
                .font(.caption).foregroundStyle(.secondary)
        }
        if report.tools.isEmpty {
            Text("보여 줄 도구가 없습니다").foregroundStyle(.secondary)
        }
        VStack(spacing: 12) {
            ForEach(report.tools) { t in ToolCard(tool: t, rcFile: report.rcFile, model: model) }
        }
    }
}

struct ToolCard: View {
    let tool: ToolInfo
    let rcFile: String?
    @ObservedObject var model: ToolsModel

    var body: some View {
        VStack(alignment: .leading, spacing: 10) {
            HStack(alignment: .firstTextBaseline) {
                Text(tool.title).font(.headline)
                Text(tool.summary).foregroundStyle(.secondary)
                Spacer()
                status
            }
            if let cmd = tool.install, !tool.installed {
                codeBox(label: "설치 명령", text: cmd)
            }
            if let line = tool.rcLine {
                codeBox(label: "셸에 걸 줄" + (rcFile.map { " (\($0))" } ?? ""), text: line)
                HStack(spacing: 4) {
                    Image(systemName: tool.rcDone ? "checkmark.circle.fill" : "circle.dashed")
                        .foregroundStyle(tool.rcDone ? .green : .secondary)
                    Text(tool.rcDone ? "이미 걸려 있습니다" : "아직 걸려 있지 않습니다")
                }
                .font(.caption).foregroundStyle(.secondary)
            }
            HStack(spacing: 8) {
                if !tool.installed, let cmd = tool.install {
                    Button("설치 명령 넣기") { model.insert(cmd, what: "\(tool.title) 설치 명령") }
                        .disabled(!model.actions.canInsert || model.busy)
                        .accessibilityLabel("\(tool.title) 설치 명령을 새 탭에 넣기")
                }
                if let line = tool.rcLine {
                    Button("걸 줄 복사") { model.copyLine(line) }
                        .accessibilityLabel("\(tool.title) 셸에 걸 줄 복사")
                }
                if ToolsActions.safeURL(tool.homepage) != nil {
                    Button("홈페이지") { model.openHomepage(tool.homepage) }
                        .accessibilityLabel("\(tool.title) 홈페이지 열기")
                }
            }
        }
        .padding(16)
        .frame(maxWidth: .infinity, alignment: .leading)
        .background(RoundedRectangle(cornerRadius: 12, style: .continuous).fill(Color(nsColor: .controlBackgroundColor)))
        .overlay(RoundedRectangle(cornerRadius: 12, style: .continuous).strokeBorder(Color(nsColor: .separatorColor).opacity(0.6)))
        .accessibilityElement(children: .contain)
    }

    @ViewBuilder private var status: some View {
        if tool.installed {
            HStack(spacing: 4) {
                Image(systemName: "checkmark.circle.fill").foregroundStyle(.green)
                Text("설치됨" + (tool.path.map { " · \($0)" } ?? ""))
                    .lineLimit(1).truncationMode(.middle)
            }
            .font(.caption).foregroundStyle(.secondary)
        } else {
            HStack(spacing: 4) {
                Image(systemName: "circle.dashed").foregroundStyle(.secondary)
                Text(tool.install == nil ? "설치되지 않음 · 이 환경의 설치 명령 없음" : "설치되지 않음")
            }
            .font(.caption).foregroundStyle(.secondary)
        }
    }

    private func codeBox(label: String, text: String) -> some View {
        VStack(alignment: .leading, spacing: 3) {
            Text(label).font(.caption).foregroundStyle(.secondary)
            Text(text)
                .font(.system(.callout, design: .monospaced))
                .textSelection(.enabled)
                .padding(8)
                .frame(maxWidth: .infinity, alignment: .leading)
                .background(RoundedRectangle(cornerRadius: 6, style: .continuous).fill(Color.primary.opacity(0.07)))
        }
    }
}
