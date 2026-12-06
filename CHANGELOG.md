# Changelog

## 0.5.5

### Added（自定义主题）

* **调色盘自定义主题**：设置页新增第 6 个主题「自定义 · Custom」和 8 个
  色块按钮（背景、卡片、凸起、文字、次要文字、分隔线、强调、亮强调），
  点击色块弹出 Windows 原生选色盘取色，选中后色块即时显示所挑颜色，点
  「应用自定义配色」一次性生效并保存到 `lfl-settings.ini` 的 `custom_colors`
  键。调色板字符串有严格校验，手改坏了会安全回退，不会让界面崩掉。
  *修复*：初版选色盘点击无反应——`CHOOSECOLORW` 结构漏了 3 个尾部字段且
  `lpCustColors` 传了 NULL，Windows 以 `CDERR_STRUCTSIZE` 直接失败；已按
  官方结构补齐并提供 16 色数组，失败时也会显示错误码而不再静默。
* **logo 配色随主题**：雪白主题用 `fox-logo.svg` 原始配色，夜色主题用其
  反色，其余主题（含自定义）用各自的强调色——像素形状始终不变。

## 0.5.4

### Changed（图标）

* **换用官方像素狐狸 logo**：品牌栏标记、窗口与任务栏图标从原先代码绘制的
  矢量狐狸换成 `fox-logo.svg` 的 16×16 像素图（逐格 GDI 绘制，仍是零依赖、
  单文件）。像素形状固定，四个配色槽（描边/主体/点缀/浅色）由调用方传入，
  可随时换色或跟随主题。

### Improved（联机体验）

* **IPv6 优先名副其实**：有全球 IPv6 地址时跳过耗时最长、且此时用不上的
  NAT-PMP 长退避重试（最多可达一分钟以上），"开服"在双栈家宽上更快返回；
  无 IPv6 时保留完整的 IPv4 映射尝试。
* **IPv6 地址格式修正**：提示文案里发给朋友的 IPv6 地址补上方括号
  `[地址]:端口`，否则是歧义/非法格式，粘进游戏"直接连接"会失败。
* **修复提示文字里的多余反斜杠**：无 IPv6 + 映射失败的提示用了 `\\`
  （字面反斜杠 + 续行），会显示成 `；\      朋友…`；改用 `concat!`。
* **结果显示端口不再串台**：检测/开服在后台进行时若用户改了端口框，
  结果会以启动时锁定的端口渲染，不再贴错地址。

### Fixed（GUI 界面美化与框/画面错位）

* **标题栏白条**：窗口主体是深色的，但 Windows 系统标题栏仍是默认白色，
  顶部形成一条刺眼的白带。现在用 `DwmSetWindowAttribute` 把标题栏与文字
  颜色跟随当前主题（旧版 Windows 不支持时自动忽略）。
* **联机 / 通知页按钮换肤**：这两页共 10 个按钮漏在 `skin_buttons()` 名单外，
  所以它们还带着 Windows 95 的灰色浮雕面，和同页的主题控件像两个程序。
  现在统一走自绘圆角按钮。
* **自绘按钮字体不再乱变**：`WM_DRAWITEM` 拿到的是父窗口 DC，字体取决于
  `paint()` 上一次选中了什么，所以按钮文字时粗时细。现在发布独立的
  `BTN_FONT` / `BTN_FONT_BOLD`，普通按钮用常规体、主按钮（启动游戏）
  用粗体，画完即恢复原字体。
* **提示文字被误加粗**：`section_head()` 选中 `BOLD_FONT` 后没有恢复，
  导致同一页后画的提示行（如「删除只影响 versions/ …」）全部变粗。
  现在保存并恢复进入时的字体。
* **状态栏文字溢出**：下载页的长状态行（「正式版 N 个 · 预览版 N 个，也可直接输入版本号」）
  会画到控件右边界之外、被裁成半句。给所有单行 `STATIC` 状态/提示标签
  加上 `SS_ENDELLIPSIS`，过长时以 `…` 截断。
* **版本 / 联机页列表与卡片重边**：两处列表被放在卡片完全相同的矩形上，
  列表的方角描边和卡片的圆角边框叠在一起，形成错位双线。现在列表按
  `CARD_PAD` 内嵌进卡片；空的静态信息行不再画空边框（此前右下角有
  一条无内容的孤立细条）。
* **联机页卡片多留了一行**：卡片按 3 行算高，但控件只有 2 行，底部留下
  一条 38px 的空白带。
* **版本号底衬**：品牌栏右上角 `v0.5.1` 文字下的米色圆角 pill 像一层阴影，
  去掉后只保留强调色文字。

让 Linux/macOS 的**库与 CLI** 真正按目标平台运行，而不只是能编译通过（GUI 仍是
Windows 独占，非 Windows 编译成指向 CLI 的 stub）。零依赖约束不变。

### Changed

* **平台判定改为按目标架构/系统派生**：`util::os_name()`、`os_arch()`、`os_version()`
  此前固定返回 `windows`/`x64`/`10.0`，导致非 Windows 构建会挑错 LWJGL natives、
  误放行 Windows 专属规则。现在分别返回 `windows|linux|osx`、
  `x64|x86|arm64`（先按 `target_arch`，aarch64 不再被当成 x64）与
  `10.0`（仅 Windows，其余为空）。新增 `path_sep()`、`java_exe_name()`、
  `javaw_exe_name()` 三个共享 helper。
* **classpath 与 PATH 分隔符**：`launcher` 拼 `-cp` 和 `java` 扫描 `PATH` 都改用
  `util::path_sep()`（Unix `:`），不再写死 `;`。
* **Java 可执行文件名**：`java_exe_in`、`find_system`、`launcher::java_exe`、
  `pick_console_variant` 以及深度发现 `javafind` 全部改查 `bin/java`（Unix）或
  `bin/java.exe`/`javaw.exe`（Windows），非 Windows 不再寻找不存在的 `javaw`。
  `javafind` 的 `where.exe` 换成 Unix 的 `which -a`，注册表扫描只在 Windows 执行，
  安装根从 `Program Files` 换成 `/usr/lib/jvm`、`/opt/java`、SDKMAN! 等 Unix 布局。
* **Mojang runtime 可执行权限**：安装时收集 manifest 中 `executable:true` 的文件，
  Unix 下下载完成后统一设为 `0755`；否则新下载的 `bin/java` 会因 0644 无法执行。
  Windows 无此位，保持原样。
* **natives 选择按平台**：`libraries` 从 `native_os_tags()`（`windows` / `linux` /
  `macos`+`osx`）解析 classifier 与 `natives` map，支持 `natives-linux`、
  `natives-linux-64`、`natives-macos`/`-arm64`；其它 OS 与异架构 bundle 一律丢弃。
  判定抽成 `is_ours_for` 纯函数，可在任意宿主上测全部平台的分支。
* **native 文件后缀**：`zip::extract` 平铺 `.so`、`.so.N`、`.dylib`、`.jnilib`
  （除原有 `.dll`/`.exe`），让 `-Djava.library.path` 在 Unix 上也能找到库。
* **规则匹配**：`version::os_version_matches` 在 `os_version()` 为空时不再把任何
  `os.version` 规则判为匹配（空串会让 `p.starts_with("")` 恒真，误放行 macOS 规则）。
* **测试改为平台无关**：`version`、`libraries`、`java`、`zip` 的相关用例不再
  硬断言 Windows 结果，新增跨平台纯函数用例与 `executable` 标志、Unix 后缀测试。
* **`scripts/cross-check.ps1`** 增加语义守卫（cfg 驱动的平台 helper、classpath 分隔符、
  Unix native 后缀、runtime 可执行位处理），防止 `cargo check` 看不见的硬编码回归。
* **`docs/CONTRACT.md`** 补平台取值矩阵与上述行为契约；`README` 说明 GUI 边界。

### Known boundary

非 Windows 的 `net` 后端仍无 TLS：`https://`（Mojang 全站）会返回明确错误，
Windows 走 WinHTTP 不受影响。因此 Linux/macOS 构建目前可编译、可跑单元测试、
可用纯 `http://` 镜像，但**不能直接从 Mojang 下载**。接入 Unix TLS 后端是后续独立改动。

## 0.5.1

控件外观收尾 + 两处对齐修复。

### Changed

* **控件外观统一**：此前每个输入框、列表都带着 `WS_EX_CLIENTEDGE`，Windows 会给它们
  画一圈不受主题控制的 2px 灰色凹陷边——放在暖色卡片上就是一块没做完的 Win95 控件。
  现在去掉系统边框，改由绘制层按控件自己的窗口矩形画 1px 主题描边，所以边框永远不会
  和布局脱节。
* **下拉框**：`CBS_DROPDOWNLIST` 自带的灰色箭头按钮、分隔线以及客户区内侧那圈灰边
  全部被接管，换成主题色的细描边和 V 形箭头。通过子类化 `WM_PAINT` 实现——子窗口
  在父窗口之后绘制，所以在 `paint()` 里盖是盖不住的。
* **进度条**：`msctls_progress32` 换成自绘的圆角轨道 + 填充，配色跟随主题。空进度
  不再是一个没有意义的米色空槽，而是一条安静的细线。
* **导航栏悬停**：鼠标移上去会有一层浅色底和加重的文字；离开即恢复。这需要
  `TrackMouseEvent` + `WM_MOUSELEAVE`，否则第一次移动之后状态会一直挂着。
* **输入框自动选中**：下拉框用 `SetWindowTextW` 填值后整段文字处于选中态，内存那里
  的「2G」会顶着色块。布局末尾用 `CB_SETEDITSEL` 把选区收成光标。

### Fixed

* **单行输入框文字偏高**：同一行、等高的控件里，组合框文字中心在 151，编辑框文字
  中心在 148，差了 3.5px——这就是「输入框普遍偏移」。`settle_edits()` 在 `layout()`
  末尾把单行编辑框下移 `EDIT_DY`（3px）让文字落到行中心，`outline_inputs()` 减去
  同样的值，使绘制的 1px 边框留在原行、与旁边的组合框齐平。两处共用同一个运行时
  判定 `is_single_line_edit`（类名 `Edit`、无 `ES_MULTILINE`、可见），不再依赖手写
  句柄列表，因此组合框不会再被误判下移；可见性判定也避免了每次切换标签时偏移累积。
* **「Java 路径」标签被裁**：标签框宽 `LABEL_W - GAP` = 64px，而文字在该字体下需要
  约 58px，几乎没有余量，开头的 `J` 竖笔被切掉。`LABEL_W` 改为 86px（框 74px）。

## 0.5.0

界面重做 + 主题系统 + 跨平台。

### Added

* **五套主题**：暖狐（默认）/ 雪白 / 夜色 / 森绿 / 星紫，在「设置 → 主题」里切换，
  立即生效并写回 `lfl-settings.ini` 的 `theme=` 键，下次启动自动恢复。调色板是纯
  sRGB 数据表（`THEMES`），只有 `apply_theme` 一个函数把它翻译成 COLORREF /
  `HBRUSH` / `BTN_THEME`，所以将来换渲染层只改那一处，主题数据不用动。标题栏
  图标、进度条配色、所有控件的背景与文字颜色都跟着主题走。
* **新的窗口结构**：左侧导航栏 + 顶部品牌栏 + 页头（标题 + 一句话说明）+ 底部
  状态栏，取代原来一行挤八个标签的横排标签。窗口放大到 960×640，内容区宽度
  基本不变，但每个标签终于有地方写清楚自己是干什么的。导航标签、页头标题和
  副标题来自同一张 `PAGES` 表，不会出现两处写法不一致。
* **「联机」页补齐了绘制**：这一页此前完全没有绘制代码，按钮直接浮在背景上，
  没有卡片也没有标题，看起来像没做完。
* **跨平台构建**：
  - `net` 在非 Windows 上用 `std::net::TcpStream` 现写了一个 HTTP/1.1 客户端
    （支持重定向、`chunked`、`Range` 断点续传），零依赖；`https://` 会明确报错
    而不是悄悄降级成明文；
  - `firewall` / `hostnet` 在非 Windows 上变成有文档的降级实现，不再引用 `netsh`
    与 `iphlpapi`；
  - `LFL-gui` 是原生 Win32，在没有窗口工具链的平台上编译成一个指向 CLI 的说明
    程序，而不是链接 `user32`/`gdi32` 失败；
  - `java` 的运行时清单键按目标平台选择（`windows-x64` / `linux` / `mac-os-arm64` …）；
  - `scripts/cross-check.ps1` 把上面这些固定成可重复的检查，并断言每个平台接缝
    两边都有实现。

### Fixed

* **图标与 GDI 句柄泄漏**：`make_fox_icon` 造出的位图和 `HICON` 之前从不释放，
  每次切换主题都再建两个；现在旧图标在换新之后立刻 `DestroyIcon`，窗口销毁时
  连同两个 `HBRUSH` 一起交还。

## 0.4.3

### Fixed

* 通知页「点击旧公告没反应」的真正原因：所有列表框都少了 `LBS_NOTIFY` 样式。
  列表照样记录选中项（`LB_GETCURSEL` 答得对），但从不把 `LBN_SELCHANGE` 发给
  父窗口，于是绑定在 `WM_COMMAND` 上的 `notify_selection_changed` 永远不会跑 ——
  正文只在刷新列表时由 `notify_rebuild_list` 填一次，之后点哪一条都不变。
  同一个缺陷也影响 版本 / 模组 / 搜索 页的列表。
* 通知页「回看不了」的另外三处原因：
  - 缓存写进 `util::default_dir()`，读取却用「启动」页的数据目录，改过目录的
    用户永远读不到自己的缓存 —— 现在写入与读取用同一目录（`notify::fetch_into`）；
  - 正文换行是 JSON 的 `\n`，而 Win32 多行 `EDIT` 只在 `\r\n` 处换行，整段正文
    被画成一行 —— 显示前用 `notify::edit_text` 转换；
  - `site/feed.json` 的换行曾写成 `\\n`（双重转义），解析出来是字面的反斜杠加
    n，现在修正，并由 `the_shipped_feed_json_parses` 守住这个格式。

## 0.4.2

### Fixed

* 联机页「检测网络」在本机上永远为空的 Bug。三个叠加的 FFI 错误：
  - `GetAdaptersAddresses` 的 `Family` 参数声明成了 `u16`（真实原型是 `ULONG`/u32），
    x64 调用时寄存器高半部分是垃圾值，API 恒返回 87（ERROR_INVALID_PARAMETER）；
  - `DAD_STATE_PREFERRED` 常量写成 1（那是 Tentative），真实地址全部报 4，过滤器
    拒绝了所有地址；同时接受 Deprecated=3 —— RA 租期短的地址几分钟后会进入该状态，
    入站仍然可达；
  - `SOCKET_ADDRESS` 没有 family 成员（多写的字段把后面字段全部偏移搞错）；
    `FirstGatewayAddress` 在当前 Windows 位于 +232 且指向内联 sockaddr，实测确认。

## 0.4.1

联机（play together）— IPv6/IPv4 direct hosting plus a room-code shortcut so
nobody has to read out a 39-character IPv6 address.

### Added

* **联机 page** (eighth tab). 检测网络 reports what this machine can host:
  globally-routable IPv6 addresses, the IPv4 gateway, and whether the firewall
  rule exists. Read-only — it changes nothing.
* **开服（映射端口）** — adds the firewall rule, then tries a port mapping:
  UPnP IGD first (SSDP discovery → device description → SOAP AddPortMapping),
  falling back to NAT-PMP (RFC 6886) only when UPnP found no gateway at all. A
  4-hour lease, with a retry as a permanent lease when the router answers
  error 725. 关闭映射 tears the mapping down again.
* **房间号** — a 6-character code (32-symbol alphabet, no I/0/1 lookalikes)
  maps to the host's address for 10 minutes, so friends type `ABC234` instead
  of an IPv6 address. 建房号 registers, 用房间号连接 looks up, 复制房号 copies.
  The registry is a Cloudflare Pages Function over KV; it stores only
  `code → addr:port` and never proxies game traffic.
* `servermod` — server.jar download (sha1-verified), `eula.txt`,
  `server.properties` (`online-mode=false` and `enforce-secure-profile=false`
  with reasons), and `whitelist.json` built from offline-mode UUIDs.
* `hash::offline_uuid` + MD5: offline-mode UUIDs are
  `MD5("OfflinePlayer:" + name)` with UUID-v3 version/variant bits. A premium
  UUID in the whitelist does **not** match on an offline server, so the
  launcher generates the right ones.
* `Settings.room_server` — optional override for the room registry; the
  built-in default is used when unset.

### Changed

* **IPv6 直连优先**. When the machine has a global IPv6 address, the 开服
  workflow now recommends publishing that address directly instead of relying
  on IPv4 port mapping. This matters when the network sits behind CGNAT or has
  symmetric NAT (so UPnP/NAT-PMP cannot work): IPv6 bypasses the entire problem.
* The report notes now show which address family works and why. If both IPv6 and
  IPv4 succeed, IPv6 is still recommended because it has no NAT and no randomised
  external port. If only IPv6 succeeds (common on CGNAT networks), the notes make
  that explicit rather than just saying "IPv4 failed".

### Security notes

* The room registry validates the code against a strict 32-symbol alphabet and
  the address against an IPv6/IPv4 character set before storing either, so a
  hostile client cannot inject into KV keys or the stored JSON.
* Rate limits: 10 registrations/minute and 60 lookups/minute per IP. Room
  entries expire after 10 minutes.
* UPnP/NAT-PMP responses are only accepted from the default gateway — a
  spoofed reply would otherwise be a mapping-injection primitive. For NAT-PMP
  this was already enforced (reply source must equal the gateway). For UPnP it
  is now enforced too: each SSDP answer's source IP is recorded and a `LOCATION`
  whose host is neither the default gateway nor that responder is dropped before
  the launcher fetches or POSTs to it — closing the "rogue host answers SSDP
  first" redirection hole that the prior build was vulnerable to.
* The launcher is offline-mode only, so hosting exposes the server to anyone
  with the address. The 联机 page says so and the generated
  `server.properties` enables the whitelist.

### Fixed

* **Firewall rule pile-up.** `firewall::add_rule` was non-idempotent: every
  开服 click added fresh TCP + UDP rules under the same name, so repeated
  hosting could accumulate dozens of identical entries. It now removes any
  prior rule it owns before adding the requested port, so there is exactly one
  rule set per port and a port change does not leave stale holes behind.
* **UPnP SSDP source not checked** (the security note above): SSDP answers are
  now attributed to their source IP and a `LOCATION` is only followed when its
  host is the gateway or that responder.

## 0.3.2

Security round 3, aimed at one feature end to end: the 通知 page and the
startup update check. Seven findings, all fixed or documented, each with a
regression test. Full write-up in [docs/SECURITY-ROUND3.md](docs/SECURITY-ROUND3.md).

Plus a first-run consent question for announcements, and a data-directory bug
that question exposed.

### Added

* **First start asks once whether to enable announcement reception.** The
  default button is 否, and the answer is remembered in a new
  `lfl-settings.ini` key, `feed_prompted`, so the question never reappears.
  `feed_prompted` is deliberately separate from `check_feed`: the latter is the
  live switch the user can flip freely, the former records only that the
  question is spent — without it the launcher cannot tell "the user said no"
  from "the user has never been asked".
* There is still **no built-in endpoint**. Answering yes contacts nothing;
  the URL remains something the user must fill in on the 通知 page. That is the
  whole point of asking rather than defaulting the feature on.
* The 通知 page's idle status line now reflects the switch: with the feature off
  it says so, instead of always prompting for a URL.

### Fixed

* **The GUI read settings from one directory and wrote them to another.** It
  loaded `lfl-settings.ini` from the default data directory and then pointed the
  game-directory box at `--dir`, while every save went to `--dir`. So with
  `--dir` set, preferences were never read back — the new first-run question
  was asked again on every single start, and any other setting saved from the
  设置 page was silently ignored on the next launch. The CLI is now parsed
  *before* the settings are loaded, and both sides use the same directory.
* An existing `feed_url` in a pre-0.3.2 settings file counts as "already opted
  in", so upgrading users are not asked a question about a feature they are
  demonstrably using.
* Toggling 启动时自动检查 marks the consent question answered, so a settings file
  written by an older build cannot cause a re-ask after the switch was used.

### Fixed — security round 3

* **N1 Medium — oversized feed buffered before the size check.** `fetch` read the
  whole response with no bound and only then compared it against the 256 KiB cap,
  so a hostile endpoint could make the launcher allocate anything. The limit is
  now a parameter of the read loop (`net::get_max`) and is enforced per chunk.
* **N2 Medium — a trickling server wedges 检查更新 for the whole session.** The
  `feed_busy` flag is cleared only when the worker reports back; WinHTTP's receive
  timeout restarts on every read, so a slowloris kept the button dead forever. A
  60 s total deadline now bounds the read, and a 90 s UI-side grace period
  (`feed_unwedge`) rescues a worker that vanished without reporting.
* **N3 Medium — bidi and zero-width characters spoof announcement text.**
  `char::is_control` covers category Cc only, so `U+202E` (which reverses
  rendering) and `U+200B` (invisible, so two notes can look identical while
  carrying different ids) reached the list box and the state file. Both are now
  dropped, while CJK and emoji still pass.
* **N4 Medium — CR/LF in a document-supplied URL reached the request line.** The
  path becomes the request target of `GET <path> HTTP/1.1`, so a newline in it
  split the request and let the remainder parse as headers. Download URLs come
  from remote version JSON and the Modrinth API, and JSON escapes carry `\r\n`
  verbatim. Refused in `Url::parse` *and* again in `Session::open_with`, since
  `Url`'s fields are public.
* **N5 Low — plaintext `http://` feed accepted silently.** A network attacker
  could rewrite announcements, including the "new version" hint. Now warns once
  (CLI unaffected); still not blocked, following the same advisory policy as the
  unverified-download warning.
* **N6 Low — `reported_update` was written but never read**, so the same update
  was announced on every start despite the comment saying otherwise. It is now
  compared against, and a repeat is shown as 可更新到 rather than 有新版本.

### Also changed

* `Settings::save` flattens every value onto one line, so a hand-edited
  `lfl-settings.ini` cannot forge a second `key=value` line — the same defence
  `lfl-seen.ini` already had.
* The `User-Agent` is now built from the crate version instead of a hard-coded
  `LFL/0.1`, which had been stale since 0.1.
* `net::MAX_DOC` (64 MiB) caps every metadata document, and `get`/`get_opt`
  share a 60 s read deadline.

## 0.3.1

Bugfix/UX follow-up to the security-audit hardening.

### Changed

* **Downloads without a checksum no longer abort.** When a file's `sha1` is empty
  the launcher only verifies byte size. Previously this was a hard failure; it now
  shows an advisory message box (once per run) and continues, so offline/optional
  content still downloads. CLI is unaffected — the warning is a no-op without a GUI.

## 0.3.0

The 通知 page, the two security audit rounds, and the open-source paperwork.
The launcher is now publishable: MPL-2.0, no default telemetry, no default
announcement endpoint, destructive actions scoped to files it owns.

### Added

* **通知 page** (seventh tab) — announcements and launcher-update check, from a
  feed URL the user configures. **Off by default, no built-in endpoint.**
  `src/notify.rs` plus `docs/CONTRACT.md` §notify rules the behaviour.
* `lfl-seen.ini` in the data directory: which notes are read, last check time,
  which launcher version was already reported. Capped at 200 ids.
* `Settings.feed_url` / `Settings.check_feed`, persisted in `lfl-settings.ini`.
* `docs/SECURITY.md` (round 1) and `docs/SECURITY-ROUND2.md` (round 2,
  CVSS-scored), both with executed proof-of-concept, not just code reading.
* Open-source set: `LICENSE` (MPL-2.0 verbatim), `CONTRIBUTING.md` (PRs closed,
  CAA required when they open), `docs/CAA.md`, `CONTRIBUTORS.md`.
* `SPDX-License-Identifier: MPL-2.0` header + Exhibit A notice on all 23 source
  files (MPL-2.0 §3.4).
* 9 hard rules in `docs/CONTRACT.md` → 11: deletions must match only filename
  shapes they own (rule 10), diagnostics off in release builds unless
  `LFL_DEBUG=1` (rule 11).

### Fixed — security round 1 (`docs/SECURITY.md`)

* **S1 High — path traversal from remote metadata.** Six sites joined a value
  from a version JSON / asset index / runtime manifest / Modrinth response onto a
  directory; `Path::join` replaces the base for absolute args and does not
  resolve `..`. `assets::index_path` was a write destination. Fixed with
  `util::safe_join`, `util::safe_component`, `version::version_dir`.
* **S2 Medium — panic on a non-ASCII asset hash.** `object_url` byte-sliced
  `&h[..2]`; fatal under `panic = "abort"`. Non-hex hashes are rejected.
* **S3 Medium — https→http redirect downgrade.** WinHTTP's default policy
  permitted it; every session now sets
  `WINHTTP_OPTION_REDIRECT_POLICY = DISALLOW_HTTPS_TO_HTTP`.

### Fixed — security round 2 (`docs/SECURITY-ROUND2.md`)

* **C1 7.1 High — 删除断点文件 deleted user files.** `is_partial_name` used
  `contains(".part")`, silently destroying split saves, backups and mods named
  `*.particle`. Now only `*.lflpart` and `*.part<digits>` match.
* **C2 5.5 Medium — debug log written unconditionally.** Every `WM_DRAWITEM` and
  `WM_COMMAND` appended to `%TEMP%\lfl-gui-debug.log` in release builds. Now
  opt-in via `LFL_DEBUG=1`, capped at 512 KB.
* **C3 4.6 Medium — feed values injected lines into `lfl-seen.ini`.** `clean`
  kept `
` for every field, so a feed could forge `reported_update` (suppress
  the update prompt) or `seen=` entries. Fixed with `clean_line`,
  `is_version_shaped`, and a second sanitise in `Seen::save`.

### Accepted and documented

* S4/C4 — metadata documents unsigned (no signing key exists); the tool-page
  downloader verifies nothing for arbitrary URLs (inherent to a generic
  downloader).
* S5→C2 re-scored Low → 5.5 Medium and **fixed**.
* S6/C5 — predictable lock names in per-user `%TEMP%`; payload sha1-checked.
* S7/C6 — TLS trust via the system store; `--dir` accepts any path by design.

### Privacy

* `docs/PRIVACY.md` — the complete list of domains the launcher contacts and
  when, a statement of what it writes locally, and the maintainer identity
  policy (collective name only; CAA submission address published in release
  notes, never committed).
* `Cargo.toml` gains no `authors` field; the email address that appeared in
  `CONTRIBUTING.md` and `docs/CAA.md` has been removed from the repository.
* `.gitignore` added for publishing (`target/`, `dist/`, `.minecraft/`).

### Size and tests

| | 0.2.1 | 0.3.0 |
|---|---|---|
| `LFL.exe` | 520,704 B | **524,800 B** |
| `LFL-gui.exe` | 634,880 B | **656,384 B** |
| tests | 216 | **244** |

Both binaries remain under the 1 MB budget.

### Fixed — Java 扫描漏掉数据盘上的 JDK

The 设置 page's scan only looked for `D:\jdk` / `D:\java` / `D:\Java` — three
literal paths. A JDK unpacked as `D:\jdk-21.0.8`, or under a hand-made parent
like `D:\develop\Java\…`, was invisible. Now:

* every fixed drive's root is scanned through the existing name filter
  (`could_hold_jdk`) and depth bound, so `D:\jdk-25.0.1` is found while
  `D:\Photos` costs one `stat`;
* the name filter knows the parent folders people actually create —
  `develop`, `dev`, `environment`, `soft`, `software`, `program`, `tool`;
* the system drive is skipped (already covered by the `ProgramFiles` roots)
  and removable drives present at scan time are included.

Verified against a real machine with three JDKs unpacked at the D: root —
all three now appear.

## 0.2.1

### Fixed — layout alignment

The pages were visibly misaligned: rows of controls did not share a baseline, cards
did not contain the controls they framed, and section headings were painted across the
first row of their own card.

* **One control height.** `BTN_H` (28) and `ROW_H` (26) are gone; there is a single
  `ROW_H = 28`. A row of `[combo][edit][button]` used to come out with three different
  bottom edges, which is what read as "错位".
* **Combo boxes are pinned.** Windows sizes a combo's selection field from its font, not
  from the height passed to `MoveWindow`, so a 28 px request rendered 24–26 px tall.
  `normalize_combo()` sets it explicitly with `CB_SETITEMHEIGHT` after every layout.
* **`combo_h()` is pure.** It used to read the height back with `GetWindowRect`, so the
  first layout pass — before the list had grown — disagreed with every later one and
  combos changed height on the first resize.
* **Cards contain their rows.** Cards on the 下载 / 模组 / 版本 / 工具 pages started at
  `PAD` while their content started at `row_x()` (94), leaving a 76 px dead gutter inside
  every card. Content now starts at `card_x()` = `PAD + CARD_PAD`, and `card_end()` /
  `content_y()` derive card bounds from the same row geometry the controls use.
* **Headings have their own band.** `HEAD_H = 28` is reserved at the top of a card;
  before, a heading was drawn in the same band as the first control and struck through it.
* **Labels are no longer covered.** The 启动 page's `玩家名` / `内存` labels sat at exactly
  the same x as their edit boxes, so they were painted underneath them. They now occupy
  the gap before their control.
* **`paint()` shares `layout()`'s helpers** instead of carrying its own hard-coded offsets,
  so the two cannot drift apart again.
* **Bottom margins.** Lists and cards now stop at `ch - CARD_PAD - PAD` rather than
  `ch - PAD`, and the 版本 page's info line no longer overflowed the client area by 1 px.
* **Minimum window size** raised from 660×540 to 700×580, where the 工具 page's log had
  collapsed to 45 px.

## 0.2.0

The product gets its name, and the 下载 page finally works. The launcher is **LightFoxLauncher**;
the old `mcl` naming is gone from the binaries, the crate and every file the launcher writes.

### Renamed

| Thing | Now |
|---|---|
| Product / window title | `LightFoxLauncher` |
| CLI binary | `LFL.exe` |
| GUI binary | `LFL-gui.exe` |
| Cargo package | `lightfox` |
| Library crate | `lightfox` (`mcl::foo` → `lightfox::foo`) |
| Short tag (JVM args, dialogs) | `LFL` |
| Settings file | `<data>/.minecraft/lfl-settings.ini` |
| Launch profiles | `versions/<id>/lfl-profiles/<name>.ini` |
| Runtime marker | `.lfl-ok` (was `.mcl-ok`) |
| Natives marker | `.lfl-natives-ok` (was `.mcl-natives-ok`) |
| Partial downloads | `.lflpart` (was `.mclpart`) |
| Version | `0.2.0` |

The data directory is still `.minecraft` next to the executable, and the layout inside it is
unchanged — only the names of the files the launcher itself creates changed.

### Changed

* **启动** no longer has a `快速切换` combo. It listed the same installed versions as the `版本`
  dropdown and did the same thing, so there were two controls for one decision that could disagree
  with each other. Version switching now happens in exactly one place: the `版本` dropdown on
  启动.
* **版本** remains the place where versions are managed on disk — delete, clone, 管理模组 (mods for
  that version) and 补全文件 (verify/re-fetch the files) — so having a version *picker* on 启动 and
  a version *manager* on 版本 is the whole split.
* The 游戏核心 block splits Mojang's manifest into **正式版** (`type: release`) and **预览版**
  (`snapshot`, `old_beta`, `old_alpha`). A flat list interleaved `24w14a` between `1.21.8` and
  `1.21.7`, which made picking a stable version a guessing game. The manifest is fetched once, so
  switching channels is a local re-filter.

### Fixed

* The **游戏核心** version box was an empty box: it never offered a single version to pick, so the
  core could only be installed by typing an id exactly right.
* Core-download result messages landed on the **启动** page's status line, where they could not be
  seen while the 下载 page was on screen. Each of the three blocks — 游戏核心, 模组加载器, 模组 — now
  reports its own status under itself on the 下载 page.
* A version installed from 下载 did not appear in the 启动 version dropdown until the launcher was
  restarted; the list is refreshed when the install finishes.
* The **模组加载器** build list and the 安装加载器 result were written into a control that is only
  visible on a different page, so the 下载 page appeared to do nothing at all.
* The loader build query and the Modrinth search passed a loader profile id (for example
  `fabric-loader-0.16.9-1.20.1`) where a Minecraft version was expected, which matches nothing.
  The vanilla version behind a profile is resolved through its `inheritsFrom` chain.
* The Modrinth search never actually applied its loader filter, so a Forge setup could be offered
  Fabric builds. The filter follows the selected version's loader now.
* Network calls (search, loader-build lookup, loader install) ran on the UI thread and froze the
  window until they returned. They run on a worker thread now.
* **查找 Java** only found runtimes on `PATH`. It now also reads the `HKLM` *and* `HKCU` JavaSoft
  registry keys including the 32-bit `WOW6432Node` view (a JDK installed without elevation registers
  per-user), asks `where.exe` so a PATH that changed after launch still resolves, and scans the
  vendor install roots three levels deep — Adoptium, Corretto, Zulu, Microsoft, BellSoft, Semeru,
  JetBrains Toolbox/Runtime, Android Studio's JBR, `.jdks`, Gradle, scoop and chocolatey.
* The Java scan reported any folder that happened to contain a `bin/java.exe` as an installed JDK.
  Directories are name-filtered at *every* level now, so a folder like `apps\games` that bundles a
  private JRE is no longer offered as a system runtime. The scan stays bounded to the directories
  Java installers actually use — there is no full-disk walk anywhere in it.

### Added — the window is dressed up, for 2.5 KB

The visual layer is drawn entirely with GDI calls the binary already links — no crate, no image
resource, no extra control:

* A rounded accent **brand mark** (`LF`) beside the product name in the header.
* **Pill-shaped tabs** with a bold label and an accent bar under the active one, plus a full-width
  rule so the pages sit on a defined edge.
* A **card** behind the form on 启动 and behind each of the three blocks on 下载, so a status line is
  visibly attached to the action that produced it.
* **Owner-drawn buttons**: 启动游戏 gets a filled accent face, every other button a raised neutral
  one, both rounded, with the label nudged a pixel while pressed. Replaces the flat grey system
  buttons that ignored the dark palette.

### Fixed — the layout was misaligned and the cards were arbitrary

* **Misaligned排版**: `layout()` and `paint()` each carried their own hard-coded offsets, so a card
  could float away from the controls it was meant to hold and a row's label could sit a few pixels
  off its field. Both functions now derive every position from one set of metrics (`PAD`, `LABEL_W`,
  `ROW_H`, `BTN_H`, `GAP`, `ROW_GAP`, `CARD_PAD`, `BODY_TOP`), so a card wraps exactly its own
  controls and every row shares a baseline.
* **Arbitrary boxes**: cards were sized by hand per page, which is why some looked right and others
  did not. Each page now declares its cards from the same arithmetic the controls use, so the
  download page's three blocks (游戏核心 / 模组加载器 / 模组) each get a card that ends where its
  row ends, and the version page's two list panes split the width evenly with a shared gap.
* Row heights were inconsistent — fields 26, buttons 36, status 22, all chosen ad hoc. Fields are now
  `ROW_H`, buttons `BTN_H`, and the vertical pitch is `ROW_GAP` everywhere.
* Labels were left-aligned into the control column and collided with the fields beside them. Labels
  in the label column are now right-aligned to their row, so the eye runs down a clean edge.

### Sizes

| Binary | Size |
|---|---|
| `LFL.exe` | 520,704 B (0.50 MiB) |
| `LFL-gui.exe` | 634,880 B (0.60 MiB) |

Still zero third-party crates; 216 tests, all offline.

## 0.1.2

Restructures the window around one idea: **启动 is for launching, 下载 is for downloading**.
Adds per-version launch profiles, which is what "多个同版本的管理" needed.

### Changed — the window is reorganised

| Tab | Was | Now |
|---|---|---|
| 启动 | version list mixing installed and downloadable | **only installed versions**, plus profiles and quick switch |
| 下载 | — | **game core + mod loader + mods** in one page |
| 模组 | had loader install buttons | mod list + dependency check only |
| 版本 | — | unchanged (list, delete, clone, manage mods, repair) |
| 设置 | — | unchanged (threads, Java, 查找 Java) |
| 工具 | — | unchanged (verify, clean, downloader) |

The launch page's version box is now a **read-only list of installed versions**, so it can never
select something whose files do not exist. Downloading a new version moved to 下载, where the
correct follow-up actions (loader, mods) are already on the same page.

### Added — launch profiles per version

One installed version can now have several launch setups. A profile stores only the launch-time
choices — heap, player name, window size, isolation flag — in
`versions/<id>/mcl-profiles/<name>.ini`, so the jars, mods and saves stay shared and the cost is a
few bytes.

* The profile picker on 启动 lists a version's profiles (`默认 · 2G · Steve`).
* **保存配置** writes the current form into the selected profile; **新建配置** derives a new one
  (`配置`, `配置2`, …) from the current values.
* Every version implicitly has a `默认` profile, so the picker is never empty and a fresh install
  is immediately launchable.
* The version dropdown shows how many profiles each version has.
* Profile names are validated as file names (no separators, no `..`, no reserved device names).

### Added — download page

* **游戏核心**: type a version id and download it (vanilla core, libraries, assets, runtime).
* **模组加载器**: Fabric/Quilt build picker with 安装加载器 (writes the profile into `versions/`).
* **模组**: Modrinth search with dependency-aware installation.

### Fixed

* **Window opened at 160×28**, parked at the minimised coordinate. Creating it with
  `CW_USEDEFAULT` and immediately repositioning it left the shell in a default-placement state on
  this machine; it is now created directly at the centred geometry.
* Version-page buttons disappeared after the tab renumbering (they were gated on the old tab index).
* Settings-page help text bled onto the download page; paint arms now match the new page order.
* The isolation checkbox label was clipped by the window edge.

### Sizes

| Binary | Size |
|---|---|
| `mcl.exe` | ~521 KB (0.50 MiB) |
| `mcl-gui.exe` | ~600 KB (0.57 MiB) |

Still zero third-party crates; 209 tests pass with no network.

## 0.1.1

Mod dependency handling, usability work, and the fix for mods landing in a non-existent version
directory. See the git history for detail.

## 0.1.0

Initial version.
