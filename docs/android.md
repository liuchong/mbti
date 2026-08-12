# MBTI Android 原生壳方案

## 1. 目标与结论

Android 应用采用“原生 Kotlin 壳 + Rust 内核 + 系统 WebView”。该方案保留原生生命周期、返回键、文件下载、分享、状态栏和自动化测试能力，同时复用现有 Rust 路由与 Web UI。

应用名称：MBTI<br>
Application ID：`com.liuchong.mbti`<br>
最低系统：Android 8.0（API 26）<br>
首个构建目标：Android API 35<br>
主要 ABI：`arm64-v8a`，自动化环境补充 `x86_64`

不采用远程网页壳：初版必须离线可启动，测试、报告和人格内容不能依赖外部服务。

不采用 Tauri 或 Capacitor：当前前端是由 Rust 动态渲染的多路由应用，而不是静态前端包；直接使用 Kotlin 管理 WebView 和 JNI 能减少框架层，原生下载、分享与仪器测试也更可控。

## 2. 系统结构

```mermaid
flowchart LR
    A["MainActivity<br/>Kotlin 原生壳"] --> B["系统 WebView"]
    A --> C["下载与分享<br/>系统文件能力"]
    A --> D["返回键、旋转与恢复"]
    E["libmbti.so<br/>Rust 动态库"] --> F["127.0.0.1<br/>随机端口服务"]
    F --> B
    E --> G["计分、内容、关系矩阵<br/>报告与导出"]
    A --> E
```

### 2.1 模块职责

Rust：

- 题库、计分、人格内容和关系矩阵。
- 所有现有 Web 路由和 HTML/CSS。
- 持久报告、Word/PDF 内容与缓存规则。
- 只监听回环地址的 HTTP 服务。

Kotlin：

- 加载 Rust 动态库并启动本地服务。
- 展示启动、加载、错误和重试状态。
- 配置 WebView、安全导航和系统返回。
- 接管文件下载、系统分享和外部链接。
- 保存当前 URL，并在 Activity 重建后恢复。

## 3. 目录规划

```text
.
├── Cargo.toml
├── src/
│   ├── lib.rs              # Rust 业务、HTTP 服务和 JNI 入口
│   └── main.rs             # 桌面本地启动入口
├── android/
│   ├── app/
│   │   ├── build.gradle.kts
│   │   └── src/
│   │       ├── main/
│   │       ├── test/
│   │       └── androidTest/
│   ├── build.gradle.kts
│   ├── settings.gradle.kts
│   └── gradle.properties
├── assets/
└── docs/
```

## 4. 启动与恢复状态流

```mermaid
flowchart TD
    A["应用启动"] --> B["加载 libmbti.so"]
    B -->|失败| X["展示原生错误页与重试"]
    B --> C["传入应用 filesDir"]
    C --> D["Rust 绑定 127.0.0.1 随机端口"]
    D -->|失败| X
    D --> E["轮询 /health"]
    E -->|未就绪| E
    E -->|就绪| F["WebView 加载本地首页或恢复 URL"]
    F --> G["用户使用测试、报告与关系页面"]
    G --> H{"系统返回"}
    H -->|WebView 有历史| I["WebView 返回"]
    H -->|无历史| J["退出 Activity"]
```

Rust 服务在应用进程内只启动一次。Activity 旋转或重建不能重复绑定端口；进程终止后重新启动服务，并从持久报告文件恢复内容。

## 5. JNI 合同

Kotlin 暴露：

```kotlin
object RustBridge {
    external fun startServer(dataDir: String): Int
    external fun stopServer()
}
```

合同：

- `startServer` 成功返回 1–65535 的本地端口。
- 同一进程重复调用返回同一端口，不重复启动线程。
- 失败返回负数错误码，Kotlin 映射为可读错误状态。
- `dataDir` 只用作应用私有数据根目录。
- `stopServer` 初版用于测试和进程回收；常规 Activity 重建不调用。

## 6. WebView 安全合同

- 只允许主框架访问 `http://127.0.0.1:{port}`。
- 外部 `https` 链接交给系统浏览器，禁止在应用内继承本地权限。
- 拦截 `file:`、`content:`、`javascript:` 和非预期自定义 scheme。
- 关闭文件 URL 访问和跨文件访问。
- 不增加通用 `addJavascriptInterface`；需要桥接时使用窄接口和明确参数。
- 发布构建关闭 WebView 调试。
- 本地明文流量仅对回环地址开放。

## 7. 下载与分享

### 7.1 文件流程

1. Web 页面请求报告导出。
2. WebView 识别 `Content-Disposition` 或导出路径。
3. Kotlin 使用本地 HTTP 读取响应。
4. 文件写入应用缓存或用户选择的系统位置。
5. 下载完成后展示原生提示，并提供打开与分享操作。

### 7.2 文件规则

- 文件名使用 `mbti-{TYPE}-{report_id}.docx|pdf`。
- MIME 类型必须准确。
- Android 10 以上通过 MediaStore 或系统文档接口保存。
- 分享使用 `FileProvider`，不暴露真实私有路径。
- 同一报告重复下载复用 Rust 缓存，不重复生成内容。

### 7.3 PDF 字体

Android 构建内置 Noto Sans SC 简体中文子集字体，Rust 在移动目标中通过编译期资源加载，不依赖设备厂商字体路径。字体遵循 SIL Open Font License 1.1，来源、哈希与许可证记录在 `THIRD_PARTY_NOTICES.md`。桌面构建继续使用本机中文字体。

## 8. 移动端 UI 合同

### 8.1 原生层

- 启动画面使用统一米白背景和居中的原创人格罗盘标记。
- 状态栏与导航栏跟随页面明暗，内容不被系统区域遮挡。
- 加载态使用小尺寸呼吸动效，不使用整屏持续旋转。
- 错误页包含错误原因、重试和退出三个清晰动作。
- 下载完成采用原生 Snackbar 或底部提示。

### 8.2 Web 层

- 360dp 宽度无横向滚动。
- 主要点击目标至少 44dp。
- 顶部导航在窄屏改为可滑动紧凑导航或折叠菜单。
- 测试页使用底部固定提交/下一步区域，并处理软键盘。
- 报告页目录可横向滚动但正文不可横向溢出。
- 避免 hover-only 状态，按压反馈控制在 2–4px。
- 支持系统字体放大和 `prefers-reduced-motion`。

## 9. 图标系统

图标名称：人格足迹。

构图：

- 四枚紫青色趾垫代表四组偏好，深墨色掌垫代表偏好组合成的完整个体。
- 掌心保留米白与暖金双色罗盘，表达认识偏好之后仍由用户选择个人方向。
- 足迹的全部色块集中在画面中部，外围只保留连续米白留白。
- 应用图标只保留人格足迹；README Logo 使用同一标记配合 MBTI 字标与“人格图鉴”说明。
- 所有彩色图形均位于 Android 自适应图标安全区内，不依赖蒙版边缘构图。

Android 资产：

- Adaptive Icon 前景与背景。
- Android 13 单色图标。
- 启动画面图标。
- 通知/下载状态使用单色线性图标。

图标与现有人格角色为同一原创视觉体系，不使用第三方官方标志或人物。

## 10. 依赖与维护边界

- Android Gradle Plugin：使用本机可复现的稳定版本。
- Kotlin：仅用于原生壳，不引入 Compose。
- `jni` Rust crate：用于安全读取 Java 字符串和返回错误；许可证须为项目可接受的宽松许可证。
- AndroidX Test / Espresso：仪器测试。
- 初版不引入网络框架、图片加载框架、数据库 ORM 或分析 SDK。

任何新增依赖必须说明用途、许可证、体积和替代方案。

## 11. 自动化验收矩阵

### 11.1 Rust

- 所有既有单元测试继续通过。
- Android ABI 编译通过。
- 本地服务重复启动只返回一个端口。
- 自定义数据目录下可保存并加载报告。
- 请求异常不会终止服务线程。

### 11.2 Android JVM

- URL 白名单和外链判定。
- 下载文件名与 MIME 类型解析。
- 启动错误码映射。

### 11.3 模拟器仪器测试

- 冷启动进入首页。
- 断开外网后仍可浏览人格图鉴。
- 完成一套确定性答题并进入带 ID 的结果页。
- 旋转屏幕后保持当前报告。
- 系统返回优先返回 Web 历史。
- 打开 INTP 主页和 INTP × ENTJ 关系页。
- 首次导出 Word/PDF 后文件存在，第二次导出命中缓存。
- 关闭并重新打开应用后报告仍可读取。
- 360dp 小屏无横向溢出，关键按钮可点击。

### 11.4 真实证据

交付必须包含：

- Debug APK 路径和 SHA-256。
- 模拟器型号、API、ABI 和安装结果。
- Rust、Gradle、JVM、仪器测试结果。
- 首页、测试页、结果页、关系页和下载结果截图。
- 已知限制与未覆盖设备范围。

## 12. 实施顺序

1. 将 Rust 程序拆为 library 与桌面 binary。
2. 实现可配置数据目录、随机端口与幂等启动。
3. 建立 Android Gradle 工程和 JNI 构建任务。
4. 实现 MainActivity、启动/错误状态和 WebView 安全策略。
5. 完成移动端 CSS 与人格罗盘图标。
6. 实现下载、打开和分享。
7. 添加 JVM、ActivityScenario 和 UIAutomator 测试。
8. 构建、安装并在 API 35 模拟器完成端到端验收。

## 13. 初版完成定义

只有同时满足以下条件才算 Android 初版完成：

- 应用不依赖桌面 Rust 进程或外部网络即可运行。
- APK 可以安装到目标模拟器并正常冷启动。
- Web 与 Android 的计分、报告和关系内容一致。
- 原生返回、旋转恢复、下载和分享可用。
- 自动化测试真实执行通过，并保留截图和报告。
- 应用名称、包名、图标和所有可见页面统一使用 MBTI 品牌。
