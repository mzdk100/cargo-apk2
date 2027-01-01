# 已发布

# 1.7.1 (2027-01-01)

- 兼容 Cargo 1.100+ 新的 build-script 输出目录布局（`build/<pkg>/<hash>/run/stdout`），同时保留对旧版 `build/<pkg>-<hash>/output` 的支持，修复 `cargo:rustc-link-search=` 搜索路径丢失导致原生共享库无法打包的问题（[#31](https://github.com/mzdk100/cargo-apk2/pull/31)）。
- 更新依赖项：`anyhow` 1.0.106、`thiserror` 2.0.30；并刷新 `Cargo.lock` 传递依赖。

# 1.7.0 (2026-12-23)

- 新增 `allow_backup` 配置项（`[package.metadata.android.application]`），序列化为 `android:allowBackup`，未设置时不写入 Manifest，由 Android 保持默认的允许备份行为（[#30](https://github.com/mzdk100/cargo-apk2/pull/30)）。
- 改进对最新 Android SDK 平台目录的支持：正确解析带次版本的平台目录（如 `android-36.1`、`android-37.2`），同一 API 级别安装了多个次版本时固定选择最高次版本（`platform_dir`/`android_jar`），并修正 `platforms` 列表中重复 API 级别与顺序不稳定的问题。
- 更新依赖项：`quick-xml` 0.43.0、`eframe` 0.38.1、`jni` 0.22.5、`thiserror` 2.0.23；并刷新 `Cargo.lock` 传递依赖。

# 1.6.0 (2026-12-12)

- 新增 `[[package.metadata.android.application.receiver]]` 支持：可声明广播接收器（如桌面小组件 `android.appwidget.provider` 提供者），字段与 `service` 元素对齐（`name`、`enabled`、`exported`、`label`、`permission`、`process`，以及 `intent_filter` 与 `meta_data` 子元素，[#29](https://github.com/mzdk100/cargo-apk2/pull/29)）。
- 更新依赖项：`clap` 4.6.10、`eframe` 0.38.0、`env_logger` 0.11.13、`anyhow` 1.0.105、`log` 0.4.35、`serde` 1.0.230、`slint` 1.19.1、`toml` 1.2.3、`which` 8.0.7、`winit` 0.31.0-beta.5；并刷新 `Cargo.lock` 传递依赖。

# 1.5.0 (2026-10-18)

- 新增 `banner` 配置项，支持为 Android TV 应用指定启动器横幅（序列化为 `android:banner` 属性，[#28](https://github.com/mzdk100/cargo-apk2/pull/28)）。
- 新增 `slint-examples` 示例工程，演示使用 Slint UI 工具包（`backend-android-activity-06`）构建 Android 应用（[#27](https://github.com/mzdk100/cargo-apk2/pull/27)）。
- 更新依赖项：`dirs` 7.0.0、`eframe` 0.37.0、`quick-xml` 0.42.0、`libc` 1.0.0-alpha.5、`toml` 1.1.8；并刷新 `Cargo.lock` 传递依赖（`image` 0.25.10、`wgpu` 30.0.1、`winit` 0.30.13 等）。

# 1.4.2 (2026-09-29)

- 修复 [#26](https://github.com/mzdk100/cargo-apk2/issues/26)：`zipalign` 现在把未压缩的 `.so` 按 16 KB 页对齐（`-P 16`），消除在 16 KB 内存页设备上启动时弹出的 "This app isn't 16 KB compatible" 警告，同时满足 Google Play 自 2027-02-01 起的强制要求。`-P` 需要 Android SDK Build-Tools 35.0.0 及以上，更低版本自动回退到原有的 4 字节对齐。
- 更新依赖项：`clap` 4.6.7、`thiserror` 2.0.21、`toml` 1.1.6；并刷新 `Cargo.lock` 传递依赖（`web-sys` 0.3.106、`zerocopy` 0.8.59、`zlib-rs` 0.6.8 等）。

# 1.4.1 (2026-09-07)

- 修复 [#24](https://github.com/mzdk100/cargo-apk2/issues/24)：`ANDROID_NDK_ROOT` 指向无效的 NDK 目录（如 `<sdk>/ndk` 而非 `<sdk>/ndk/<版本>`）时不再 panic，改为返回可读错误并提示正确的配置方式。
- 修复 [#25](https://github.com/mzdk100/cargo-apk2/issues/25)：已安装的 SDK platform 均不在当前 NDK 支持的 API 范围内时，不再误报 "Android SDK has no platforms installed."，改为明确列出已安装 platform、NDK 支持范围与修复建议。
- 更新依赖项：`log` 0.4.34、`which` 8.0.6、`winit` 0.31.0-beta.3；并刷新 `Cargo.lock` 传递依赖（`zvariant` 5.15.0 等）。
- 修正 README 中 `mainfest_override` 的拼写错误（应为 `manifest_override`）。

# 1.4.0 (2026-08-13)

- 合并 [#23](https://github.com/mzdk100/cargo-apk2/pull/23)：新增 `manifest_override` 配置项，允许直接复制自定义的 `AndroidManifest.xml` 文件，而非由工具自动生成（用于 `cargo-apk2` 暂不支持的 Manifest 特性）。
- 更新依赖项：`clap` 4.6.6、`toml` 1.1.4、`thiserror` 2.0.20、`libc` 1.0.0-alpha.4 等；并刷新 `Cargo.lock` 传递依赖（`wasm-bindgen` 0.2.127、`zbus` 5.19.0 等）。

# 1.3.14 (2026-07-26)

- 编译 Kotlin 源码时把 `kotlin-stdlib` 的类打包进 APK 的 dex，修复运行时因缺少 Kotlin 标准库类（如 `kotlin/jvm/internal/Intrinsics`）导致的 `NoClassDefFoundError`（[#22](https://github.com/mzdk100/cargo-apk2/pull/22)）。
- 更新依赖项：刷新 `Cargo.lock` 传递依赖（`cc` 1.4.0、`either` 1.17.0、`foreign-types-macros` 0.2.4、`wayland-*` 等）。

# 1.3.13 (2026-07-23)

- 修复多用户设备上的 UID 解析问题：执行 `pm list package -U` 获取 UID 时改用 `--user 0`，确保为主用户返回单一 UID，修复多用户场景下的逗号分隔 UID 解析失败（[#19](https://github.com/mzdk100/cargo-apk2/issues/19)）以及访问次要用户配置时的 `SecurityException`（#20）。
- 更新依赖项：`anyhow` 1.0.104、`clap` 4.6.4、`env_logger` 0.11.11、`log` 0.4.33、`serde` 1.0.229、`thiserror` 2.0.19、`toml` 1.1.3、`which` 8.0.5。

# 1.3.11 (2026-07-02)

- 修复真机调试模式下 `cargo apk2 run` 崩溃的问题（[#19](https://github.com/mzdk100/cargo-apk2/issues/19)）。真机调试模式下 `pm list package -U` 可能返回多个逗号分隔的 UID（如 `uid:10096,1110096`），现在会解析所有 UID 并传递给 logcat，确保不会丢失调试日志。
- 更新依赖项：`eframe` 0.35.0、`quick-xml` 0.41.0。

# 1.3.10 (2026-06-11)

- 修复子进程可能因 stdin 阻塞导致构建挂起的问题（[#18](https://github.com/mzdk100/cargo-apk2/issues/18)）。所有外部命令（`jar`、`javac`、`kotlinc`、`scalac`、`groovyc`、`d8`、`aapt`、`zipalign`、`apksigner`、`keytool`、`readelf`、`objcopy`、`cargo` 等）现在都会关闭 stdin。
- d8 命令改为直接通过 Java 运行 `d8.jar`，绕过 shell 脚本以避免 Linux/macOS 上的脚本兼容性问题。
- 改进 `jar` 和 `d8` 命令的错误输出，失败时显示详细错误信息。

# 1.3.9 (2026-05-28)

- 默认 `target_sdk_version` 从 36 升级到 37。
- 兼容 Android SDK 新的目录命名格式（如 `android-37.0`），支持检测和查找版本化的平台目录。
- 更新依赖项：`android-build` 0.1.4、`eframe`/`egui` 0.34.3、`log` 0.4.32、`which` 8.0.3。

# 1.3.8 (2026-05-18)

- 添加 `android:windowSoftInputMode` 属性支持到 Activity 元素。([#16](https://github.com/mzdk100/cargo-apk2/issues/16))
- 修复 Windows 上包含空格的路径处理问题。
- 修复 clippy 警告。

# 1.3.7 (2026-04-28)

- 修复 clippy 警告（`result_large_err`、`semver metadata`）；
- 重构 `add_java_classes` 为 `add_jars`，将 jar 创建逻辑移到 `cargo-apk2` 并使用 `java_home` 查找 `jar.exe`；
- 示例项目添加 `#![cfg(target_os = "android")]`，仅在 Android 平台编译。

# 1.3.6 (2026-02-16)

- 更新依赖项；
- 避免在“IntentFilterData”中序列化空的可选值。

# 1.3.5 (2026-02-01)

- Android 5兼容性修复。

# 1.3.4 (2026-01-17)

- 增加egui的示例；
- BUG修复。

# 1.3.3 (2026-01-09)

- Manifest元素支持更多属性。

# 1.3.2 (2025-10-23)

- 将java/groovy/kotlin/scala的构建延迟到ndk构建之后；
- 禁止命令行中不相关的输出。

# 1.3.0 (2025-07-26)

- 支持编译Kotlin/Groovy/Scala源代码；
- `run` 命令现在支持 `--show-logcat-time` 标志，用于显示logcat的时间信息（默认不显示）。

# 1.2.2 (2025-07-25)

- 修复AAPT2的资源编译问题。

# 1.2.0 (2025-07-21)

- 暴露cargo-apk2的环境变量，用于build script。

# 1.1.0 (2025-07-10)

- 支持多个Cargo.toml中配置多个Activity；
- 支持编译java源代码；
- 支持配置Service。


# 1.0.0 (2024-11-14)

- 将MSRV提升到1.82.0，以反映依赖项更新。
- 支持aapt2工具对apk资源的编译和处理。
- 从cargo-apk更名为cargo-apk2，继续维护和支持。

# 0.10.0 (2023-11-30)

- 将MSRV提升到1.70，以反映依赖项更新。
- 将 `ndk-build` 升级到 [`0.10.0`](https://github.com/rust-mobile/cargo-apk/releases/tag/ndk-build-0.10.0)，并修复了各种问题：
  - 改进了基于UID而不是PID的日志过滤；
  - 支持从Android主机构建APK；
  - 现在在 `Application` 和 `Activity` 元素上支持更多的清单属性。
- 基于https://github.com/rust-mobile/cargo-subcommand/pull/17改进了工件，以支持 `[lib]`、`[[bin]]` 和 `[[example]]` 的重命名。([#26](https://github.com/rust-mobile/cargo-apk/pull/26))

# 0.9.7 (2022-12-12)

- 通过升级到 [`cargo-subcommand 0.11.0`](https://github.com/rust-mobile/cargo-subcommand/releases/tag/0.11.0) 来重新实现基于 `$PWD` 或 `--manifest-path` 的默认包选择。([#4](https://github.com/rust-mobile/cargo-apk/pull/4))
- 从 `cargo apk --` 中移除已知参数解析，以避免使参数标志/值丢失，另请参见 [#375](https://github.com/rust-windowing/android-ndk-rs/issues/375)。([#377](https://github.com/rust-windowing/android-ndk-rs/pull/377))

# 0.9.6 (2022-11-23)

- 通过环境变量 `CARGO_APK_<PROFILE>_KEYSTORE` 和 `CARGO_APK_<PROFILE>_KEYSTORE_PASSWORD` 指定签名信息，这些环境变量优先于清单中的签名信息。除了 `dev` 配置文件外，这两个环境变量都是必需的，除非未设置 `CARGO_APK_DEV_KEYSTORE_PASSWORD`，此时将回退到默认密码。([#358](https://github.com/rust-windowing/android-ndk-rs/pull/358))
- 添加 `strip` 选项到 `android` 元数据，允许用户指定在 `cargo` 完成构建但在共享对象复制到APK之前如何处理调试符号。([#356](https://github.com/rust-windowing/android-ndk-rs/pull/356))
- 支持 `[workspace.package]` 从工作区根清单继承的 `version` 字段。([#360](https://github.com/rust-windowing/android-ndk-rs/pull/360))

(0.9.5，于2022-10-14发布，由于无意中通过 `quick-xml` crate 提升MSRV，并在切换到 `clap` 后破坏 `cargo apk --` 解析而被撤销。)

- 更新到 `cargo-subcommand 0.8.0`，使用 `clap` 参数解析器。([#238](https://github.com/rust-windowing/android-ndk-rs/pull/238))
- 通过 `Cargo.toml` 元数据自动化 `adb reverse` 端口转发。([#348](https://github.com/rust-windowing/android-ndk-rs/pull/348))

# 0.9.4 (2022-09-12)

- 通过在打包APK之前对齐库来升级到最新的 `ndk-build`。([#333](https://github.com/rust-windowing/android-ndk-rs/pull/333))
- 支持 `android:resizeableActivity`。([#338](https://github.com/rust-windowing/android-ndk-rs/pull/338))
- 添加 `--device` 参数以通过序列选择 `adb` 设备（参见 `adb devices` 以获取连接的设备和它们的序列号）。([#329](https://github.com/rust-windowing/android-ndk-rs/pull/329))
- 启动应用后打印并跟随 `adb logcat` 输出。([#332](https://github.com/rust-windowing/android-ndk-rs/pull/332))

# 0.9.3 (2022-07-05)

- 允许配置备用调试密钥库位置；要求发布构建的密钥库位置。([#299](https://github.com/rust-windowing/android-ndk-rs/pull/299))
- **破坏性变更：** 将 `Activity::intent_filters` 重命名为 `Activity::intent_filter`。([#305](https://github.com/rust-windowing/android-ndk-rs/pull/305))

# 0.9.2 (2022-06-11)

- 将 NDK r23 `-lgcc` 工作区移动到 `ndk_build::cargo::cargo_ndk()`，以也适用于我们的 `cargo apk --` 调用。([#286](https://github.com/rust-windowing/android-ndk-rs/pull/286))
- 为 [(默认) `dev` 配置文件](https://doc.rust-lang.org/cargo/reference/profiles.html)禁用 `aapt` 压缩。([#283](https://github.com/rust-windowing/android-ndk-rs/pull/283))
- 当用户未提供时，将 `--target` 追加到 blanket `cargo apk --` 调用中。([#287](https://github.com/rust-windowing/android-ndk-rs/pull/287))

# 0.9.1 (2022-05-12)

- 使用 `RUSTFLAGS` 重新实现 NDK r23 `-lgcc` 工作区，以应用于传递的 `cdylib` 编译。

# 0.9.0 (2022-05-07)

- **破坏性变更：** 使用 `min_sdk_version` 而不是 `target_sdk_version` 来选择编译器目标。([#197](https://github.com/rust-windowing/android-ndk-rs/pull/197))
  有关更多详细信息，请参阅 <https://developer.android.com/ndk/guides/sdk-versions#minsdkversion>。
- **破坏性变更：** 默认 `target_sdk_version` 为 `30` 或更低（而不是检测到的 NDK 工具链支持的最高 SDK 版本）
  以更一致地与 Android 向后兼容处理及其日益严格的用法规则进行交互：
  <https://developer.android.com/distribute/best-practices/develop/target-sdk>
  ([#203](https://github.com/rust-windowing/android-ndk-rs/pull/203))
- 允许在 `Cargo.toml` 中提供清单的 `package` 属性。([#236](https://github.com/rust-windowing/android-ndk-rs/pull/236))
- 在 `from_subcommand` 中添加 `MAIN` intent 过滤器，而不是依赖 `ndk-build` 中的自定义序列化函数。([#241](https://github.com/rust-windowing/android-ndk-rs/pull/241))
- 通过 `android:exported="true"` 导出唯一的 `NativeActivity`，以允许在目标 Android S 或更高版本时默认启动它。([#242](https://github.com/rust-windowing/android-ndk-rs/pull/242))
- 现在可以通过 `cargo apk version` 查询 `cargo-apk` 版本。([#218](https://github.com/rust-windowing/android-ndk-rs/pull/218))
- 从 `.cargo/config.toml` 的 `[env]` 部分传播环境变量到进程环境。([#249](https://github.com/rust-windowing/android-ndk-rs/pull/249))

# 0.8.2 (2021-11-22)

- 修复了清单中多个构建工件的情况下的库名称。
- 通过提供将 `libgcc` 重定向到 `libunwind` 的链接器脚本来解决 NDK r23 beta 3 及以上版本中缺少 `libgcc` 的问题。
  有关更多详细信息，请参阅 <https://github.com/rust-windowing/android-ndk-rs/issues/149> 和 <https://github.com/rust-lang/rust/pull/85806>。

# 0.8.1 (2021-08-06)

- 更新到使用 [ndk-build 0.4.2](../ndk-build2/CHANGELOG.md#042-2021-08-06)

# 0.8.0 (2021-07-06)

- 添加 `runtime_libs` 路径到 android 元数据，用于将额外的动态库打包到APK中。

# 0.7.0 (2021-05-10)

- 添加 `cargo apk check`。对于包含 C/C++ 依赖项或目标特定条件编译的编译测试crate非常有用，但不提供 cdylib 目标。
- 添加 `apk_name` 字段到 android 元数据，用于APK文件命名（如果未指定，则默认为 Rust 库名称）。
  从现在起，应用程序标签不再用于此目的，并且可以包含字符串资源ID。

# 0.6.0 (2021-04-20)

- **破坏性变更：** 使用 `ndk-build` 的新（反）序列化 `Manifest` 结构来正确地将 toml 的 `[package.metadata.android]` 序列化为 `AndroidManifest.xml`。
  `[package.metadata.android]` 现在几乎与 [一个android清单文件](https://developer.android.com/guide/topics/manifest/manifest-element) 相匹配。
  请参阅 [README](README.md) 以了解新的 `[package.metadata.android]` 结构和当前支持的所有清单属性。

# 0.5.6 (2020-11-25)

- 使用 `dunce::simplified` 来提取清单的资源和资源文件夹
- 更新到使用 [ndk-build 0.1.4](../ndk-build2/CHANGELOG.md#014-2020-11-25)

# 0.5.5 (2020-11-21)

- 更新到使用 [ndk-build 0.1.3](../ndk-build2/CHANGELOG.md#013-2020-11-21)

# 0.5.4 (2020-11-01)

- 添加了对活动元数据条目的支持。
- 修复工作区中的 glob 成员解析。

# 0.5.3 (2020-10-15)

- 修复 `res` 文件夹解析。

# 0.5.2 (2020-09-15)

- 更新到使用 [ndk-build 0.1.2](../ndk-build2/CHANGELOG.md#012-2020-09-15)

# 0.5.1 (2020-07-15)

- 更新到使用 [ndk-build 0.1.1](../ndk-build2/CHANGELOG.md#011-2020-07-15)

# 0.5.0 (2020-04-22)

- 更新到使用 [ndk-build 0.1.0](../ndk-build2/CHANGELOG.md#010-2020-04-22)
- 几乎3年来的首次发布！🎉
- **破坏性变更：** 许多事情都变了！
