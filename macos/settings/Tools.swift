// 추천 도구(+tools --json) 해석과, 탭에 글을 넣는 동작(btctl new → btctl send).
// 깨비와 설정 창은 설치 명령을 실행하지 않는다. 보여 주고, 새 탭에 글로 넣고(Enter 없음), 클립보드에 복사할 뿐이다.
// 부르는 쪽(runner·복사·열기)은 시험이 갈아 끼운다
import Foundation

struct ToolInfo: Decodable, Equatable, Identifiable {
    var id: String
    var title: String
    var summary: String
    var homepage: String?
    var installed: Bool
    var path: String?
    var install: String?
    var rcLine: String?
    var rcDone: Bool

    enum CodingKeys: String, CodingKey {
        case id, title, summary, homepage, installed, path, install
        case rcLine = "rc_line", rcDone = "rc_done"
    }

    init(from d: Decoder) throws {
        let c = try d.container(keyedBy: CodingKeys.self)
        id = try c.decode(String.self, forKey: .id)
        title = try c.decodeIfPresent(String.self, forKey: .title) ?? id
        summary = try c.decodeIfPresent(String.self, forKey: .summary) ?? ""
        homepage = try c.decodeIfPresent(String.self, forKey: .homepage)
        installed = try c.decodeIfPresent(Bool.self, forKey: .installed) ?? false
        path = try c.decodeIfPresent(String.self, forKey: .path)
        install = try c.decodeIfPresent(String.self, forKey: .install)
        rcLine = try c.decodeIfPresent(String.self, forKey: .rcLine)
        rcDone = try c.decodeIfPresent(Bool.self, forKey: .rcDone) ?? false
    }

    init(id: String, title: String? = nil, summary: String = "", homepage: String? = nil, installed: Bool = false,
         path: String? = nil, install: String? = nil, rcLine: String? = nil, rcDone: Bool = false) {
        self.id = id; self.title = title ?? id; self.summary = summary; self.homepage = homepage
        self.installed = installed; self.path = path; self.install = install; self.rcLine = rcLine; self.rcDone = rcDone
    }
}

struct ToolsReport: Decodable, Equatable {
    var version: Int
    var shell: String?
    var rcFile: String?
    var setupCommand: String?
    var tools: [ToolInfo]

    enum CodingKeys: String, CodingKey {
        case version, shell, tools
        case rcFile = "rc_file", setupCommand = "setup_command"
    }

    init(from d: Decoder) throws {
        let c = try d.container(keyedBy: CodingKeys.self)
        version = try c.decodeIfPresent(Int.self, forKey: .version) ?? 0
        shell = try c.decodeIfPresent(String.self, forKey: .shell)
        rcFile = try c.decodeIfPresent(String.self, forKey: .rcFile)
        setupCommand = try c.decodeIfPresent(String.self, forKey: .setupCommand)
        tools = try c.decodeIfPresent([ToolInfo].self, forKey: .tools) ?? []
    }

    init(version: Int = 1, shell: String? = nil, rcFile: String? = nil, setupCommand: String? = nil, tools: [ToolInfo]) {
        self.version = version; self.shell = shell; self.rcFile = rcFile; self.setupCommand = setupCommand; self.tools = tools
    }

    /// 모르는 필드는 무시한다. version이 1이 아니어도 읽을 수 있으면 읽는다
    static func parse(_ data: Data) throws -> ToolsReport {
        try JSONDecoder().decode(ToolsReport.self, from: data)
    }
}

extension Runner {
    /// `kkaebi +tools --json`. 옛 깨비는 +tools를 몰라 0이 아닌 종료로 끝나므로 그때는 그렇다고 알린다
    static func loadTools() -> Result<ToolsReport, SettingsError> {
        guard let bin = kkaebiBin else { return .failure(SettingsError("깨비 실행 파일을 찾지 못했습니다")) }
        let r = run(bin, ["+tools", "--json"])
        guard r.status == 0 else { return .failure(SettingsError(toolsUnsupportedMessage)) }
        do { return .success(try ToolsReport.parse(r.out)) } catch {
            return .failure(SettingsError("도구 목록을 해석하지 못했습니다: \(error.localizedDescription)"))
        }
    }
}

let toolsUnsupportedMessage = "이 판의 kkaebi는 도구 목록을 모릅니다"
let toolsNeedAppMessage = "Kkaebi 안에서 연 설정 창에서만 넣을 수 있습니다"

typealias ToolsRunner = (String, [String], [String: String]) -> RunResult

/// 화면이 부르는 동작 묶음. 바깥(프로세스·클립보드·브라우저)은 모두 갈아 끼울 수 있다
struct ToolsActions {
    var socket: String?
    var btctl: String?
    var runner: ToolsRunner
    var copy: (String) -> Void
    var open: (URL) -> Bool

    /// 탭에 글을 넣을 수 있는 환경인가(제어 소켓이 있고 btctl 위치를 안다)
    var canInsert: Bool { !(socket ?? "").isEmpty && btctl != nil }

    /// 실제 환경: 소켓은 BT_SOCKET, btctl은 깨비 실행 파일 옆
    static func live(copy: @escaping (String) -> Void, open: @escaping (URL) -> Bool) -> ToolsActions {
        let sock = ProcessInfo.processInfo.environment["BT_SOCKET"]
        let btctl = Runner.kkaebiBin.map { URL(fileURLWithPath: $0).deletingLastPathComponent().appendingPathComponent("btctl").path }
        return ToolsActions(socket: sock, btctl: btctl, runner: { Runner.run($0, $1, env: $2) }, copy: copy, open: open)
    }

    /// `btctl new`가 돌려준 글(탭 번호 하나, 예: "5\n")에서 번호를 읽는다. 숫자만 받는다
    static func parseTab(_ out: Data) -> UInt64? {
        let s = String(decoding: out, as: UTF8.self).trimmingCharacters(in: .whitespacesAndNewlines)
        guard !s.isEmpty, s.utf8.allSatisfy({ $0 >= 0x30 && $0 <= 0x39 }) else { return nil }
        return UInt64(s)
    }

    /// 새 탭을 만들고 그 탭에 글을 넣는다(Enter 없음). 탭 번호를 못 얻으면 글을 넣지 않는다
    /// (지금 보고 있는 탭에 잘못 들어가는 일이 없게)
    func insertIntoNewTab(_ text: String) -> Result<UInt64, SettingsError> {
        guard let sock = socket, !sock.isEmpty, let btctl else { return .failure(SettingsError(toolsNeedAppMessage)) }
        // 목록의 고정 글만 넣는다. 제어 문자·빈 글·옵션처럼 읽힐 글은 막는다
        guard !text.isEmpty, !text.hasPrefix("-"), !text.unicodeScalars.contains(where: { $0.value < 0x20 || $0.value == 0x7f }) else {
            return .failure(SettingsError("넣을 수 없는 글입니다"))
        }
        let env = ["BT_SOCKET": sock]
        // --wait-ready(#1210): 새 탭의 셸이 첫 프롬프트를 그릴 때까지 기다린다(최대 5초). 바로 넣으면 셸이 시작하는 동안
        // 터미널이 글을 한 번 찍고 프롬프트 뒤에 또 찍혀 두 번 보인다
        let made = runner(btctl, ["new", "--wait-ready"], env)
        guard made.status == 0 else {
            return .failure(SettingsError(made.err.isEmpty ? "새 탭을 만들지 못했습니다" : made.err))
        }
        guard let tab = Self.parseTab(made.out) else {
            return .failure(SettingsError("새 탭 번호를 알 수 없어 글을 넣지 않았습니다"))
        }
        let sent = runner(btctl, ["send", "--tab", String(tab), text], env)
        guard sent.status == 0 else {
            return .failure(SettingsError(sent.err.isEmpty ? "탭에 글을 넣지 못했습니다" : sent.err))
        }
        return .success(tab)
    }

    /// https 주소만 연다
    static func safeURL(_ s: String?) -> URL? {
        guard let s, s.hasPrefix("https://"), let u = URL(string: s), u.scheme == "https", u.host?.isEmpty == false else { return nil }
        return u
    }

    @discardableResult func openHomepage(_ s: String?) -> Bool {
        guard let u = Self.safeURL(s) else { return false }
        return open(u)
    }
}
