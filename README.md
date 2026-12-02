# Rust 康复智能体

这个仓库提供 Windows 11 x64 和 Jetson Orin NX（Ubuntu 22.04 ARM64）共同使用的开发基线。首个可运行功能是发现本地文献。命令行和 Qt 桌面窗口调用同一个 Rust 核心，递归统计目录中的 Markdown 和 HTML 文件。仓库自带一组示例，可以离线检查构建、路径处理和跨语言调用。

## 第一次运行

Windows 使用 Visual Studio 2022 Build Tools 的“使用 C++ 的桌面开发”工作负载、Windows SDK，以及 Rustup 默认的 x64 MSVC 工具链。Jetson 在板端安装 `build-essential` 和 Rustup，使用 `aarch64-unknown-linux-gnu` 主机工具链。[Rustup 安装入口](https://rustup.rs/)

在仓库根目录运行以下命令。Rustup 在第一次运行时按 `rust-toolchain.toml` 安装 Rust 1.90.0、rustfmt 和 Clippy。安装好工具链后，所有 Rust 构建和测试都可离线运行。

```sh
rustc -vV
cargo run --locked --offline -- doctor --sources examples/sources
```

示例含一份 Markdown 和一份放在中文子目录内的 HTML。末两行应为 `markdown=1` 和 `html=1`。Windows x64 应显示 `os=windows`、`arch=x86_64`，Jetson 应显示 `os=linux`、`arch=aarch64`。

已有资料目录可以直接传给 `--sources`，也可以设置环境变量 `REHAB_SOURCES`。显式参数优先。相对路径从启动目录解析。单独运行 `doctor` 会报告版本、操作系统和架构。未指定资料目录时还会显示 `sources=unconfigured`。读取失败返回退出码 1，命令格式错误返回 2。

```powershell
$env:REHAB_SOURCES = 'D:\康复资料\knowledge\sources'
cargo run --locked --offline -- doctor
```

```sh
export REHAB_SOURCES="$HOME/rehab-workspace/knowledge/sources"
cargo run --locked --offline -- doctor
```

扫描按文件计数，识别 `.md`、`.html`、`.htm`，扩展名忽略大小写。扫描跳过目录中的符号链接，仅访问文件元数据。可以把外部转换好的资料放在同一文献包中。个人资料可放在仓库外，或放入已被 Git 忽略的 `workspace/`。

## Qt/QML 桌面入口

桌面窗口显示所选目录和 Rust 返回的文献数量。原生构建需要 CMake 3.22 及以上、C++17 编译器和同架构 Qt 6.2 及以上的 Qt Quick 开发套件。仅使用命令行时只需安装 Rust 开发环境及系统链接器。

**Windows PowerShell**。使用 x64 MSVC 版 Qt。下例中的 Qt 目录按本机安装位置调整，Qt 的 `bin` 目录在进程启动时提供 Qt DLL。

```powershell
$qtKit = 'C:\Qt\6.5.3\msvc2019_64'
$env:PATH = "$qtKit\bin;$env:PATH"
cmake -S desktop -B build/desktop -G "Visual Studio 17 2022" -A x64 "-DCMAKE_PREFIX_PATH=$qtKit"
cmake --build build/desktop --config Release
ctest --test-dir build/desktop -C Release --output-on-failure
.\build\desktop\bin\Release\rehab-desktop.exe --sources examples/sources
```

**Jetson / Ubuntu 22.04**。在设备上原生构建，Qt 与 QML 模块来自 Ubuntu 的 `universe` 软件源。CTest 可在 SSH 会话中运行。启动可见窗口需要桌面会话。

```sh
sudo apt-get update
sudo apt-get install -y build-essential cmake libgl1-mesa-dev qt6-base-dev qt6-declarative-dev \
  qml6-module-qtquick qml6-module-qtquick-window qml6-module-qtqml \
  qml6-module-qtqml-models qml6-module-qtqml-workerscript
cmake -S desktop -B build/desktop -DCMAKE_BUILD_TYPE=Release
cmake --build build/desktop --parallel 2
ctest --test-dir build/desktop -C Release --output-on-failure
./build/desktop/bin/Release/rehab-desktop --sources examples/sources
```

## 代码入口与验证

| 目录 | 职责 |
| --- | --- |
| `crates/rehab-core` | 共享的文献目录遍历、格式识别和计数 |
| `crates/rehab-agent` | `rehab-agent doctor` 命令、环境变量和退出码 |
| `crates/rehab-ffi` | 面向 C/C++ 的 UTF-8 路径和定长计数结构，契约见 `include/rehab_ffi.h` |
| `desktop` | Qt 6 加载同目录 Rust 动态库，将计数展示在 QML 窗口 |

```sh
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --locked --offline -- -D warnings
cargo test --workspace --locked --offline
```

CI 配置覆盖 Windows x64 MSVC、Ubuntu 22.04 x64 和原生 ARM64。每个平台都运行 Rust 检查、示例 CLI 和 Qt 离屏测试。Qt 测试实际加载 Rust 动态库、打开 QML 引擎并读取界面文字。Jetson 的板端验收可复用上述命令，确认 `arch=aarch64`、两项文献计数和桌面窗口均符合预期。
