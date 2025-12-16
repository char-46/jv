# JV - Java 版本切换器

一个用于在多个 Java 安装之间切换的命令行工具，支持 Windows 系统（并为 POSIX 系统预留了扩展性）。

---

[English](README.md) | [中文](#readme)

---

## 功能状态

### ✅ 已实现功能（Windows - 完整支持）

- 🔍 **自动检测 Java 安装** - 扫描常见安装路径、注册表、环境变量和 IDE JDK 目录
- 🔗 **符号链接管理** - 创建/管理整个 Java 安装的符号链接（不仅是 bin 目录）
- ⚙️ **配置管理** - 支持环境变量扩展和相对路径的灵活配置
- 🏭 **多厂商支持** - 支持 OpenJDK、Temurin、Semeru (IBM/Eclipse)、Corretto 等
- 🎯 **智能版本匹配** - 支持精确版本、部分版本（如 "17"）和厂商过滤
- 💻 **Windows 优化** - 自动 UAC 提升和 I/O 重定向
- 🌍 **环境管理** - 自动配置 JAVA_HOME 和 PATH
- 🔄 **会话与全局模式** - 仅当前会话环境更改或永久用户环境变量
- 📦 **紧凑标识符** - 使用 `-V:temurin-17-x64` 语法快速切换
- 🛠️ **直接路径支持** - 使用 `-P:path/to/jdk` 切换到任何 Java 安装

### ⚠️ 部分实现功能

- 🐧 **POSIX 支持** - 模块结构存在，但需要完整的 Linux/macOS 实现
- 🏭 **厂商特定逻辑** - 基础厂商支持存在，但缺少高级厂商特定功能
- 📋 **高级配置** - 配置文件和批量操作尚未实现

### ❌ 未实现功能

- 🖥️ **GUI 集成** - 没有图形用户界面或现代终端集成
- 🔄 **批量操作** - 不能顺序切换多个 Java 版本
- 🔍 **自动更新检查** - 没有新 Java 版本的自动检测
- 💾 **配置文件** - 不支持保存/加载不同的 Java 配置
- ⚡ **性能优化** - 没有缓存或并行扫描以加快检测
- 🧪 **全面测试** - 测试覆盖有限，需要更多集成和端到端测试
- 📊 **注册表 PATH 更新** - 永久系统范围 PATH 更新需要手动步骤

## 潜在扩展方向

### 🚀 平台扩展
- **跨平台 GUI** - Electron/Tauri 桌面应用程序以提供更好的用户体验
- **IDE 插件** - IntelliJ IDEA、VS Code、Eclipse 扩展以实现集成 Java 管理
- **容器支持** - Docker 集成以支持容器化 Java 环境

### 🏢 企业功能
- **团队配置文件** - 开发团队共享的 Java 配置
- **集中配置** - 公司范围的 Java 版本策略
- **CI/CD 集成** - Jenkins、GitHub Actions、GitLab CI 支持
- **分析仪表板** - 使用统计和版本偏好分析

### 🔧 开发工具
- **包管理器集成** - Maven、Gradle、SBT 自动版本管理
- **版本固定** - 项目级 Java 版本要求强制执行
- **云 Java 服务** - AWS SDK、Azure、GCP Java 运行时管理
- **API 服务器** - 远程 Java 版本管理的 REST API

### 📈 高级功能
- **自动环境检测** - 自动检测和配置不同的 Shell
- **Java SDK 管理** - JDK 和 JRE 的分别管理
- **安全扫描** - 检查 Java 安装中的已知漏洞
- **备份与恢复** - 保存和恢复完整的 Java 环境配置

## 安装

### 从源码构建

```bash
# 克隆仓库
git clone https://github.com/yourusername/jv.git
cd jv

# 构建项目
cargo build --release

# 将可执行文件添加到 PATH
cp target/release/jv.exe /usr/local/bin/  # Linux/Mac
# 或将 D:\proj\jv\target\release\jv.exe 添加到 Windows PATH
```

## 使用方法

### 基本命令

```bash
# 显示当前 Java 版本或列出可用版本
jv

# 列出所有检测到的 Java 安装
jv -l
# 或
jv --list

# 显示详细的 Java 安装信息
jv -l --detailed

# 切换到 Java 17（最新的 17.x 版本）- 仅当前会话
jv -n 17
# 或
jv switch 17

# 切换到特定厂商的 Java 11 - 仅当前会话
jv -n 11 --vendor temurin
# 或
jv switch 11 --vendor temurin

# 仅更新环境变量（与默认行为相同）
jv switch 17 --env-only

# 切换并创建符号链接，永久设置用户环境变量
jv switch 17 -g
# 或
jv switch 17 --global

# 查看当前环境中的 Java 版本
jv
# 或
jv current
```

### 配置命令

```bash
# 初始化配置文件
jv init

# 显示当前配置
jv config show

# 设置自定义符号链接目标路径（支持 ~ 和环境变量）
jv config set target-path "~/.current-java"

# 使用键值对设置配置
jv config set target-path "%USERPROFILE%\java"
jv config get target-path

# 添加自定义 Java 搜索路径
jv config add-search-path "C:\Custom\Java"

# 重置配置为默认值
jv config reset
```

### 实用命令

```bash
# 检测 Java 安装（显示详细信息）
jv detect --detailed

# 查看帮助信息
jv --help

# 查看版本信息
jv --version
```

## 配置文件

配置文件位于：`%USERPROFILE%\.config\jv\config.toml`

默认符号链接目标：`~/.current-java`（展开为用户主目录）

示例配置：

```toml
# 带环境变量和相对路径的原始配置
target_link_path = "~\\.current-java"
search_paths = [
    "C:\\Java",
    "D:\\Java",
    "%USERPROFILE%\\.jdks"
]
current_version = "17"
preferred_vendors = ["openjdk", "temurin", "semeru", "corretto"]
```

### 路径配置

- 支持 `~` 作为主目录的快捷方式
- 支持 Windows 环境变量（`%VAR%`）
- 支持 Unix 风格环境变量（`$VAR`）
- 接受相对路径（从配置目录解析）

### 环境变量

工具自动设置：
- `JAVA_HOME` - 指向符号链接（`~/.current-java`）
- `CLASSPATH` - 仅适用于 Java 8 及更早版本（Java 9+ 时清除）
- `PATH` - 提供添加 `~/.current-java/bin` 到 PATH 的说明

## 架构设计

### 项目结构

项目使用扁平的模块结构，不使用 `mod.rs` 文件（Rust 2018 风格）：

```
src/
├── main.rs              # 主入口点，CLI 设置
├── lib.rs               # 库根文件，重新导出所有模块
├── args.rs              # CLI 参数定义
├── commands.rs          # 命令处理器和业务逻辑
├── core.rs              # 核心数据结构 (JavaInstallation, JavaConfig, JvmVendor)
├── java_detector.rs     # Java 安装检测（扫描 .jdks、注册表等）
├── symlink.rs           # Windows 符号链接/连接管理，支持 UAC
├── version_manager.rs   # 版本切换逻辑，包含环境设置
├── config_manager.rs    # 配置文件操作，支持原始存储
├── default_config.rs    # 默认配置值
├── paths.rs             # 路径操作工具
├── version.rs           # 版本解析和比较
├── path_utils.rs        # 路径扩展和规范化工具
├── env_manager.rs       # 环境变量管理（JAVA_HOME、PATH 等）
├── admin_executor.rs    # UAC 提升和 I/O 重定向
├── console_handler.rs   # 终端检测和智能提示
├── platforms/           # 平台特定代码（Windows/Unix）
└── vendors.rs           # JVM 厂商特定实现（占位符）
```

### 核心数据结构

```rust
// Java 安装信息
pub struct JavaInstallation {
    pub version: String,        // 版本号，如 "17.0.2"
    pub vendor: String,         // 厂商，如 "openjdk"
    pub architecture: String,   // 架构，如 "x64"
    pub path: PathBuf,         // 完整安装路径
    pub java_home: PathBuf,    // JAVA_HOME 值
    pub bin_path: PathBuf,     // bin 目录路径
    pub is_default: bool,      // 是否为当前活动版本
}

// 配置信息
pub struct JavaConfig {
    pub installations: Vec<JavaInstallation>,  // 检测到的 Java 安装列表
    pub target_link_path: PathBuf,             // 符号链接目标路径
    pub current_version: Option<String>,       // 当前选中的版本
    pub search_paths: Vec<PathBuf>,            // 额外搜索路径
    pub preferred_vendors: Vec<String>,        // 首选厂商列表
}
```

## 平台特定说明

### Windows

- 需要管理员权限创建符号链接
- 扫描 Windows 注册表中的 Java 安装
- 搜索 IDE 安装的 JDK（`%USERPROFILE%\.jdks`）
- 使用 Windows API 进行权限检查

### POSIX（未来支持）

- 将使用标准 Unix 符号链接
- 将检查 `sudo` 权限进行系统级安装
- 将搜索常见安装目录

## 开发

### 构建和运行

```bash
# 构建项目
cargo build

# 运行项目
cargo run -- [参数]

# 构建发布版本
cargo build --release

# 运行测试
cargo test

# 代码检查
cargo clippy

# 代码格式化
cargo fmt
```

### 依赖管理

```bash
# 添加新依赖
cargo add <crate>

# 更新依赖
cargo update

# 快速检查（不构建）
cargo check
```

## 依赖项

### 核心依赖

- `clap` - 命令行参数解析
- `tokio` - 异步运行时
- `serde/toml` - 配置文件处理
- `anyhow/thiserror` - 错误处理
- `semver` - 版本解析和比较
- `regex` - 版本提取的模式匹配

### 平台依赖

- `windows-rs` - Windows API 访问，用于 UAC 和权限检查
- `winreg` - Windows 注册表访问，用于 Java 检测
- `nix` - Unix 系统调用（用于未来的 POSIX 支持）
- `dirs` - 跨平台目录路径
- `which` - PATH 中的命令查找
- `walkdir` - 目录遍历
- `shellexpand` - 环境变量扩展
- `os_pipe` - 管道创建，用于 I/O 重定向（可选）

## 示例

### 检测并切换 Java 版本

```bash
# 列出所有检测到的 Java 安装，包含厂商信息
jv --list

# 输出示例：
# Java 8:
#     JDK 8        (Eclipse Semeru (IBM))
#     Command: jv switch 8 --vendor semeru
#
# Java 25:
#     JDK 25       (Eclipse Temurin     )
#     Command: jv switch 25 --vendor temurin
#
# Java 21:
# *   JDK 21       (Eclipse Temurin     )
#     Command: jv switch 21 --vendor temurin
#
# Java 17:
#     JDK 17       (Eclipse Temurin     )
#     Command: jv switch 17 --vendor temurin

# 切换到 Java 17（需要时自动提升 UAC）
jv switch 17

# 输出示例：
# Requesting administrator privileges...
# Switched to Java 17 (temurin)
# JAVA_HOME: C:\Users\haosi\.jdks\temurin-17.0.17
#
# Note: To use Java from the command line, add the following to your PATH:
#   C:\Users\haosi\.current-java\bin
#
# You can update your PATH using:
#   setx PATH "%PATH%;C:\Users\haosi\.current-java\bin"
#   (Open a new command prompt after running this command)
```

### 配置自定义路径

```bash
# 添加自定义 Java 安装目录
jv config add-search-path "D:\Development\JDKs"

# 设置自定义符号链接路径，支持环境变量扩展
jv config set target-path "%USERPROFILE%\my-java"

# 使用 ~ 作为主目录
jv config set target-path "~/.current-java"
```

## 故障排除

### 权限错误

工具在需要时自动请求 UAC 提升。如果遇到权限错误：

1. 确保在具有管理员权限的 Windows 系统上运行
2. 检查系统是否启用了符号链接：
   ```cmd
   fsutil behavior query SymlinkEvaluation
   ```
3. 如需要，以管理员身份启用符号链接：
   ```cmd
   fsutil behavior set SymlinkEvaluation L2L:1 R2R:1 L2R:1 R2L:1
   ```

### 未找到 Java 安装

如果 `jv detect` 没有找到您的 Java 安装：

1. 确保 Java 已正确安装
2. 检查 `.jdks` 目录扫描（IntelliJ IDEA JDKs）
3. 尝试添加自定义搜索路径：
   ```bash
   jv config add-search-path "您的Java安装路径"
   ```
4. 验证 Windows 注册表中的 Java 安装条目

### 符号链接无效

如果符号链接已损坏：

```bash
# 检查当前符号链接状态
jv current

# 符号链接位于 ~/.current-java（或您配置的目标）
# 验证：
ls -la ~/.current-java

# 重新切换到所需版本
jv switch <版本号>
```

### 环境变量不生效

切换 Java 版本后，如果命令行无法识别 Java：

1. 工具仅为当前进程设置环境变量
2. 要使更改永久生效，请更新系统 PATH：
   ```cmd
   setx PATH "%PATH%;C:\Users\YourUser\.current-java\bin"
   ```
3. 运行 setx 命令后打开新的命令提示符
4. 使用以下命令验证：`java -version`

## 贡献

欢迎提交 Issue 和 Pull Request！

### 开发流程

1. Fork 项目
2. 创建功能分支 (`git checkout -b feature/amazing-feature`)
3. 提交更改 (`git commit -m 'Add some amazing feature'`)
4. 推送到分支 (`git push origin feature/amazing-feature`)
5. 打开 Pull Request

### 代码风格

项目使用 `rustfmt` 进行代码格式化，`clippy` 进行代码检查：

```bash
cargo fmt
cargo clippy -- -D warnings
```

## 许可证

本项目采用 MIT 许可证 - 查看 [LICENSE](LICENSE) 文件了解详情。

---

[English](README.md) | [中文](#readme)

## 致谢

- [Rust](https://www.rust-lang.org/) - 系统编程语言
- [clap](https://github.com/clap-rs/clap) - 命令行参数解析
- [tokio](https://tokio.rs/) - 异步运行时
- 所有贡献者和用户的支持！

---

## 贡献说明

本项目的主要代码由 AI 生成。人类负责需求定义、代码审查和功能测试。
