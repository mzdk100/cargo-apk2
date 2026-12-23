use {
    crate::{error::NdkError, target::Target},
    dunce::canonicalize,
    std::{
        collections::HashMap,
        env::var,
        fs::{create_dir_all, read_dir, read_to_string, write},
        io::{Error as IoError, ErrorKind},
        path::{Path, PathBuf},
        process::{Command, Stdio},
    },
};

/// 通过 [`Ndk::debug_key`] 创建默认 `debug.keystore` 时使用的默认密码
pub const DEFAULT_DEV_KEYSTORE_PASSWORD: &str = "android";

/// 构造表示“NDK 目录无效”的错误，用于替代 panic（issue #24）。
fn invalid_ndk(ndk_path: &Path, reason: impl Into<String>) -> NdkError {
    NdkError::InvalidNdk(
        ndk_path.to_owned(),
        IoError::new(ErrorKind::InvalidData, reason.into()),
    )
}

/// 解析 SDK `platforms` 目录名 `android-<API>[.<次版本>]`，返回 `(API 级别, 次版本)`。
///
/// Android 16 起平台目录可能带次版本（如 `android-36.1`、`android-37.2`），
/// 未带次版本或次版本为 `0` 时按 0 处理；无法识别的名称（如预览版代号）返回 `None`。
fn parse_platform_dir_name(name: &str) -> Option<(u32, u32)> {
    let version = name.strip_prefix("android-")?;
    let (level, minor) = version.split_once('.').unwrap_or((version, "0"));
    Some((level.parse().ok()?, minor.parse().ok()?))
}

/// 列出已安装的 SDK 平台，返回去重并升序排列的 API 级别（忽略次版本与预览版目录名）。
fn installed_platform_levels(platforms_dir: &Path) -> Result<Vec<u32>, NdkError> {
    let mut levels: Vec<u32> = read_dir(platforms_dir)
        .or(Err(NdkError::PathNotFound(platforms_dir.to_path_buf())))?
        .filter_map(|path| path.ok())
        .filter(|path| path.path().is_dir())
        .filter_map(|path| path.file_name().into_string().ok())
        .filter_map(|name| parse_platform_dir_name(&name).map(|(level, _minor)| level))
        .collect();
    levels.sort_unstable();
    levels.dedup();
    Ok(levels)
}

/// 在 `platforms` 目录中查找指定 API 级别的平台目录；同一 API 级别有多个次版本时返回最高的次版本。
fn find_platform_dir(platforms_dir: &Path, platform: u32) -> Option<PathBuf> {
    read_dir(platforms_dir)
        .ok()?
        .filter_map(|entry| entry.ok())
        .filter(|entry| entry.path().is_dir())
        .filter_map(|entry| {
            let name = entry.file_name().into_string().ok()?;
            let (level, minor) = parse_platform_dir_name(&name)?;
            (level == platform).then_some((minor, entry.path()))
        })
        .max_by_key(|(minor, _path)| *minor)
        .map(|(_minor, path)| path)
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Ndk {
    build_tools_path: PathBuf,
    user_home: PathBuf,
    ndk_path: PathBuf,
    sdk_path: PathBuf,
    build_tools_version: String,
    build_tag: u32,
    platforms: Vec<u32>,
}

impl Ndk {
    //noinspection SpellCheckingInspection
    pub fn from_env() -> Result<Self, NdkError> {
        let user_home = {
            let user_home = var("ANDROID_SDK_HOME")
                .map(PathBuf::from)
                // 与 ANDROID_USER_HOME 不同，ANDROID_SDK_HOME 指向 .android 的 _父_ 目录：
                // https://developer.android.com/studio/command-line/variables#envar
                .map(|home| home.join(".android"))
                .ok();

            if user_home.is_some() {
                eprintln!(
                    "Warning: Environment variable ANDROID_SDK_HOME is deprecated \
                    (https://developer.android.com/studio/command-line/variables#envar). \
                    It will be used until it is unset and replaced by ANDROID_USER_HOME."
                );
            }

            // 默认为 $HOME/.android
            user_home
                .or_else(|| var("ANDROID_USER_HOME").map(PathBuf::from).ok())
                .or_else(|| dirs::home_dir().map(|home| home.join(".android")))
                .ok_or_else(|| NdkError::PathNotFound(PathBuf::from("$HOME")))?
        };
        let sdk_path = android_build::android_sdk().ok_or(NdkError::SdkNotFound)?;

        let ndk_path = {
            let ndk_path = var("ANDROID_NDK_ROOT")
                .ok()
                .or_else(|| var("ANDROID_NDK_PATH").ok())
                .or_else(|| var("ANDROID_NDK_HOME").ok())
                .or_else(|| var("NDK_HOME").ok());

            // 默认 ndk 安装路径
            if ndk_path.is_none() && sdk_path.join("ndk-bundle").exists() {
                sdk_path.join("ndk-bundle")
            } else {
                PathBuf::from(ndk_path.ok_or(NdkError::NdkNotFound)?)
            }
        };

        let build_tools_path = sdk_path.join("build-tools");
        let build_tools_version = read_dir(&build_tools_path)
            .or(Err(NdkError::PathNotFound(build_tools_path.clone())))?
            .filter_map(|path| path.ok())
            .filter(|path| path.path().is_dir())
            .filter_map(|path| path.file_name().into_string().ok())
            .filter(|name| name.chars().next().unwrap().is_ascii_digit())
            .max()
            .ok_or(NdkError::BuildToolsNotFound)?;

        let build_tag = read_to_string(ndk_path.join("source.properties"))
            .map_err(|e| NdkError::InvalidNdk(ndk_path.clone(), e))?;

        let build_tag = build_tag
            .split('\n')
            .find_map(|line| {
                let (key, value) = line.split_once('=')?;
                if key.trim() != "Pkg.Revision" {
                    return None;
                }
                // AOSP 将不断增加的版本号写入补丁字段。此数字会随着 NDK 版本的推移而不断增加。
                let mut parts = value.trim().split('.');
                let _major = parts.next()?;
                let _minor = parts.next()?;
                let patch = parts.next()?;
                // 可以有一个可选的"XXX-beta1"
                let patch = patch.split_once('-').map_or(patch, |(patch, _beta)| patch);
                patch.parse().ok()
            })
            .ok_or_else(|| {
                invalid_ndk(
                    &ndk_path,
                    "`source.properties` contains no valid `Pkg.Revision` entry",
                )
            })?;

        let platforms_mk = read_to_string(ndk_path.join("build/core/platforms.mk"))
            .map_err(|e| NdkError::InvalidNdk(ndk_path.clone(), e))?;
        let ndk_platforms: HashMap<_, _> = platforms_mk
            .split('\n')
            .filter_map(|s| s.split_once(" := "))
            .collect();

        let platform_level = |key: &str| -> Result<u32, NdkError> {
            ndk_platforms
                .get(key)
                .ok_or_else(|| {
                    invalid_ndk(
                        &ndk_path,
                        format!("`build/core/platforms.mk` contains no `{key}` entry"),
                    )
                })?
                .trim()
                .parse()
                .map_err(|e| {
                    invalid_ndk(
                        &ndk_path,
                        format!("could not parse `{key}` in `build/core/platforms.mk`: {e}"),
                    )
                })
        };

        let min_platform_level = platform_level("NDK_MIN_PLATFORM_LEVEL")?;
        let max_platform_level = platform_level("NDK_MAX_PLATFORM_LEVEL")?;

        let platforms_dir = sdk_path.join("platforms");
        let installed_platforms = installed_platform_levels(&platforms_dir)?;

        let platforms: Vec<u32> = installed_platforms
            .iter()
            .copied()
            .filter(|level| (min_platform_level..=max_platform_level).contains(level))
            .collect();

        if platforms.is_empty() {
            return Err(if installed_platforms.is_empty() {
                NdkError::NoPlatformFound
            } else {
                // 已安装 platform 但均不在 NDK 支持的 API 范围内（issue #25）。
                let mut installed = installed_platforms.clone();
                installed.sort_unstable();
                NdkError::NoSupportedPlatform {
                    installed: installed
                        .iter()
                        .map(|level| level.to_string())
                        .collect::<Vec<_>>()
                        .join(", "),
                    ndk_path: ndk_path.clone(),
                    min: min_platform_level,
                    max: max_platform_level,
                }
            });
        }

        Ok(Self {
            build_tools_path,
            user_home,
            ndk_path,
            sdk_path,
            build_tools_version,
            build_tag,
            platforms,
        })
    }

    pub fn ndk(&self) -> &Path {
        &self.ndk_path
    }

    pub fn build_tools_version(&self) -> &str {
        &self.build_tools_version
    }

    /// `zipalign -P`（未压缩 `.so` 的 16 KB 页对齐）自 Android SDK Build-Tools 35.0.0 起可用。
    pub fn supports_16k_page_align(&self) -> bool {
        self.build_tools_version
            .split('.')
            .next()
            .and_then(|major| major.parse::<u32>().ok())
            .is_some_and(|major| major >= 35)
    }

    pub fn build_tag(&self) -> u32 {
        self.build_tag
    }

    pub fn platforms(&self) -> &[u32] {
        &self.platforms
    }

    pub fn android_sdk(&self) -> &Path {
        &self.sdk_path
    }

    pub fn build_tools(&self) -> PathBuf {
        self.build_tools_path.join(&self.build_tools_version)
    }

    pub fn build_tool(&self, tool: &str) -> Result<Command, NdkError> {
        let path = self.build_tools().join(tool);
        if !path.exists() {
            return Err(NdkError::CmdNotFound(tool.to_string()));
        }

        let mut cmd = Command::new(canonicalize(path)?);
        cmd.stdin(Stdio::null());
        Ok(cmd)
    }

    pub fn platform_tool_path(&self, tool: &str) -> Result<PathBuf, NdkError> {
        let path = self.android_sdk().join("platform-tools").join(tool);
        if !path.exists() {
            return Err(NdkError::CmdNotFound(tool.to_string()));
        }

        Ok(canonicalize(path)?)
    }

    pub fn adb_path(&self) -> Result<PathBuf, NdkError> {
        self.platform_tool_path(bin!("adb"))
    }

    pub fn platform_tool(&self, tool: &str) -> Result<Command, NdkError> {
        let mut cmd = Command::new(self.platform_tool_path(tool)?);
        cmd.stdin(Stdio::null());
        Ok(cmd)
    }

    pub fn highest_supported_platform(&self) -> u32 {
        self.platforms().iter().max().cloned().unwrap()
    }

    /// 返回当前 [Google Play 所要求的] 平台"37"或更低版本（如果检测到的 SDK 尚不支持）。
    ///
    /// [Google Play 要求]: https://developer.android.com/distribute/best-practices/develop/target-sdk
    pub fn default_target_platform(&self) -> u32 {
        self.highest_supported_platform().min(37)
    }

    /// 返回指定 API 级别的平台目录。
    ///
    /// 同一 API 级别可安装多个次版本（如 `android-37.0`、`android-37.2`），此时返回最高的次版本。
    pub fn platform_dir(&self, platform: u32) -> Result<PathBuf, NdkError> {
        find_platform_dir(&self.android_sdk().join("platforms"), platform)
            .ok_or(NdkError::PlatformNotFound(platform))
    }

    pub fn android_jar(&self, api_level: u32) -> Result<PathBuf, NdkError> {
        // 优先使用最高次版本的平台目录（如 "android-37.2"），再回退到 android_build 的查找
        if let Ok(dir) = self.platform_dir(api_level) {
            let android_jar = dir.join("android.jar");
            if android_jar.exists() {
                return Ok(android_jar);
            }
        }
        if let Some(android_jar) =
            android_build::android_jar(Some(format!("android-{}", api_level).as_str()))
        {
            return Ok(android_jar);
        }
        Err(NdkError::PlatformNotFound(api_level))
    }

    //noinspection SpellCheckingInspection
    fn host_arch() -> Result<&'static str, NdkError> {
        let host_os = var("HOST").ok();
        let host_contains = |s| host_os.as_ref().map(|h| h.contains(s)).unwrap_or(false);

        Ok(if host_contains("linux") {
            "linux"
        } else if host_contains("macos") {
            "darwin"
        } else if host_contains("windows") {
            "windows"
        } else if host_contains("android") {
            "android"
        } else if cfg!(target_os = "linux") {
            "linux"
        } else if cfg!(target_os = "macos") {
            "darwin"
        } else if cfg!(target_os = "windows") {
            "windows"
        } else if cfg!(target_os = "android") {
            "android"
        } else {
            return match host_os {
                Some(host_os) => Err(NdkError::UnsupportedHost(host_os)),
                _ => Err(NdkError::UnsupportedTarget),
            };
        })
    }

    pub fn toolchain_dir(&self) -> Result<PathBuf, NdkError> {
        let arch = Self::host_arch()?;
        let mut toolchain_dir = self
            .ndk_path
            .join("toolchains")
            .join("llvm")
            .join("prebuilt")
            .join(format!("{}-x86_64", arch));
        if !toolchain_dir.exists() {
            toolchain_dir.set_file_name(arch);
        }
        if !toolchain_dir.exists() {
            return Err(NdkError::PathNotFound(toolchain_dir));
        }

        Ok(toolchain_dir)
    }

    pub fn clang(&self) -> Result<(PathBuf, PathBuf), NdkError> {
        let ext = if cfg!(target_os = "windows") {
            "exe"
        } else {
            ""
        };

        let bin_path = self.toolchain_dir()?.join("bin");

        let clang = bin_path.join("clang").with_extension(ext);
        if !clang.exists() {
            return Err(NdkError::PathNotFound(clang));
        }

        let clang_pp = bin_path.join("clang++").with_extension(ext);
        if !clang_pp.exists() {
            return Err(NdkError::PathNotFound(clang_pp));
        }

        Ok((clang, clang_pp))
    }

    pub fn toolchain_bin(&self, name: &str, target: Target) -> Result<PathBuf, NdkError> {
        let ext = if cfg!(target_os = "windows") {
            ".exe"
        } else {
            ""
        };

        let toolchain_path = self.toolchain_dir()?.join("bin");

        // Since r21 (https://github.com/android/ndk/wiki/Changelog-r21) LLVM binutils are included _for testing_;
        // Since r22 (https://github.com/android/ndk/wiki/Changelog-r22) GNU binutils are deprecated in favor of LL-VM's;
        // Since r23 (https://github.com/android/ndk/wiki/Changelog-r23) GNU binutils have been removed.
        // To maintain stability with the current ndk-build crate release, prefer GNU binutils for
        // as long as it is provided by the NDK instead of trying to use llvm-* from r21 onwards.
        let gnu_bin = format!("{}-{}{}", target.ndk_triple(), name, ext);
        let gnu_path = toolchain_path.join(&gnu_bin);
        if gnu_path.exists() {
            Ok(gnu_path)
        } else {
            let llvm_bin = format!("llvm-{}{}", name, ext);
            let llvm_path = toolchain_path.join(&llvm_bin);
            if llvm_path.exists() {
                Ok(llvm_path)
            } else {
                Err(NdkError::ToolchainBinaryNotFound {
                    toolchain_path,
                    gnu_bin,
                    llvm_bin,
                })
            }
        }
    }

    pub fn prebuilt_dir(&self) -> Result<PathBuf, NdkError> {
        let arch = Self::host_arch()?;
        let prebuilt_dir = self
            .ndk_path
            .join("prebuilt")
            .join(format!("{}-x86_64", arch));
        if !prebuilt_dir.exists() {
            Err(NdkError::PathNotFound(prebuilt_dir))
        } else {
            Ok(prebuilt_dir)
        }
    }

    pub fn ndk_gdb(
        &self,
        launch_dir: impl AsRef<Path>,
        launch_activity: &str,
        device_serial: Option<&str>,
    ) -> Result<(), NdkError> {
        let abi = self.detect_abi(device_serial)?;
        let jni_dir = launch_dir.as_ref().join("jni");
        create_dir_all(&jni_dir)?;
        write(
            jni_dir.join("Android.mk"),
            format!("APP_ABI={}\nTARGET_OUT=\n", abi.android_abi()),
        )?;
        let mut ndk_gdb = Command::new(self.prebuilt_dir()?.join("bin").join(cmd!("ndk-gdb")));

        if let Some(device_serial) = &device_serial {
            ndk_gdb.arg("-s").arg(device_serial);
        }

        ndk_gdb
            .arg("--adb")
            .arg(self.adb_path()?)
            .arg("--launch")
            .arg(launch_activity)
            .current_dir(launch_dir)
            .status()?;

        Ok(())
    }

    pub fn android_user_home(&self) -> Result<PathBuf, NdkError> {
        let android_user_home = self.user_home.clone();
        create_dir_all(&android_user_home)?;

        Ok(android_user_home)
    }

    pub fn keytool(&self) -> Result<Command, NdkError> {
        if let Ok(keytool) = which::which(bin!("keytool")) {
            let mut cmd = Command::new(keytool);
            cmd.stdin(Stdio::null());
            return Ok(cmd);
        }
        if let Some(java) = android_build::java_home() {
            let keytool = java.join("bin").join(bin!("keytool"));
            if keytool.exists() {
                let mut cmd = Command::new(keytool);
                cmd.stdin(Stdio::null());
                return Ok(cmd);
            }
        }

        Err(NdkError::CmdNotFound("keytool".to_string()))
    }

    /// Returns a `Command` for the `java` executable, used to run Java-based tools directly.
    pub fn java_cmd(&self) -> Result<Command, NdkError> {
        if let Ok(java) = which::which(bin!("java")) {
            let mut cmd = Command::new(java);
            cmd.stdin(Stdio::null());
            return Ok(cmd);
        }
        if let Some(java_home) = android_build::java_home() {
            let java = java_home.join("bin").join(bin!("java"));
            if java.exists() {
                let mut cmd = Command::new(java);
                cmd.stdin(Stdio::null());
                return Ok(cmd);
            }
        }
        Err(NdkError::CmdNotFound("java".to_string()))
    }

    /// Returns the classpath for running d8 directly via Java, bypassing the d8 shell script.
    /// This avoids issues with shell script compatibility (e.g. CRLF line endings) on Linux/macOS.
    pub fn d8_classpath(&self) -> Result<String, NdkError> {
        let lib_dir = self.build_tools().join("lib");
        let mut classpath = String::new();
        if let Ok(entries) = std::fs::read_dir(&lib_dir) {
            for entry in entries.flatten() {
                let path = entry.path();
                if path.extension().is_some_and(|ext| ext == "jar") {
                    if !classpath.is_empty() {
                        classpath.push(if cfg!(windows) { ';' } else { ':' });
                    }
                    classpath.push_str(&path.to_string_lossy());
                }
            }
        }
        if classpath.is_empty() {
            return Err(NdkError::PathNotFound(lib_dir));
        }
        Ok(classpath)
    }

    //noinspection SpellCheckingInspection
    pub fn debug_key(&self) -> Result<Key, NdkError> {
        let path = self.android_user_home()?.join("debug.keystore");
        let password = DEFAULT_DEV_KEYSTORE_PASSWORD.to_owned();

        if !path.exists() {
            let mut keytool = self.keytool()?;
            keytool
                .arg("-genkey")
                .arg("-v")
                .arg("-keystore")
                .arg(&path)
                .arg("-storepass")
                .arg(&password)
                .arg("-alias")
                .arg("androiddebugkey")
                .arg("-keypass")
                .arg(&password)
                .arg("-dname")
                .arg("CN=Android Debug,O=Android,C=US")
                .arg("-keyalg")
                .arg("RSA")
                .arg("-keysize")
                .arg("2048")
                .arg("-validity")
                .arg("10000");
            if !keytool.status()?.success() {
                return Err(NdkError::CmdFailed(Box::new(keytool)));
            }
        }

        Ok(Key { path, password })
    }

    pub fn sysroot_lib_dir(&self, target: Target) -> Result<PathBuf, NdkError> {
        let sysroot_lib_dir = self
            .toolchain_dir()?
            .join("sysroot")
            .join("usr")
            .join("lib")
            .join(target.ndk_triple());
        if !sysroot_lib_dir.exists() {
            return Err(NdkError::PathNotFound(sysroot_lib_dir));
        }

        Ok(sysroot_lib_dir)
    }

    pub fn sysroot_platform_lib_dir(
        &self,
        target: Target,
        min_sdk_version: u32,
    ) -> Result<PathBuf, NdkError> {
        let sysroot_lib_dir = self.sysroot_lib_dir(target)?;

        // Look for a platform <= min_sdk_version
        let mut tmp_platform = min_sdk_version;
        while tmp_platform > 1 {
            let path = sysroot_lib_dir.join(tmp_platform.to_string());
            if path.exists() {
                return Ok(path);
            }
            tmp_platform += 1;
        }

        // Look for the minimum API level supported by the NDK
        let mut tmp_platform = min_sdk_version;
        while tmp_platform < 100 {
            let path = sysroot_lib_dir.join(tmp_platform.to_string());
            if path.exists() {
                return Ok(path);
            }
            tmp_platform += 1;
        }

        Err(NdkError::PlatformNotFound(min_sdk_version))
    }

    //noinspection SpellCheckingInspection
    pub fn detect_abi(&self, device_serial: Option<&str>) -> Result<Target, NdkError> {
        let mut adb = self.adb(device_serial)?;

        let stdout = adb
            .arg("shell")
            .arg("getprop")
            .arg("ro.product.cpu.abi")
            .output()?
            .stdout;
        let abi = std::str::from_utf8(&stdout).or(Err(NdkError::UnsupportedTarget))?;
        Target::from_android_abi(abi.trim())
    }

    pub fn adb(&self, device_serial: Option<&str>) -> Result<Command, NdkError> {
        let mut adb = Command::new(self.adb_path()?);

        if let Some(device_serial) = device_serial {
            adb.arg("-s").arg(device_serial);
        }

        Ok(adb)
    }
}

pub struct Key {
    pub path: PathBuf,
    pub password: String,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[ignore]
    fn test_detect() {
        let ndk = Ndk::from_env().unwrap();
        assert_eq!(ndk.build_tools_version(), "29.0.2");
        assert_eq!(ndk.platforms(), &[28, 29]);
    }

    #[test]
    fn parses_platform_dir_names() {
        assert_eq!(parse_platform_dir_name("android-36"), Some((36, 0)));
        assert_eq!(parse_platform_dir_name("android-37.0"), Some((37, 0)));
        assert_eq!(parse_platform_dir_name("android-37.2"), Some((37, 2)));
        assert_eq!(parse_platform_dir_name("android-CANARY"), None);
        assert_eq!(parse_platform_dir_name("other-37"), None);
    }

    #[test]
    fn selects_highest_platform_minor() {
        let root = std::env::temp_dir().join("ndk_build2_platform_tests");
        let _ = std::fs::remove_dir_all(&root);
        let platforms_dir = root.join("platforms");
        for name in [
            "android-36",
            "android-36.1",
            "android-37.0",
            "android-37.2",
            "android-38",
        ] {
            std::fs::create_dir_all(platforms_dir.join(name)).unwrap();
        }
        assert_eq!(
            installed_platform_levels(&platforms_dir).unwrap(),
            vec![36, 37, 38]
        );
        assert_eq!(
            find_platform_dir(&platforms_dir, 36),
            Some(platforms_dir.join("android-36.1"))
        );
        assert_eq!(
            find_platform_dir(&platforms_dir, 37),
            Some(platforms_dir.join("android-37.2"))
        );
        assert_eq!(
            find_platform_dir(&platforms_dir, 38),
            Some(platforms_dir.join("android-38"))
        );
        assert_eq!(find_platform_dir(&platforms_dir, 35), None);
        assert_eq!(find_platform_dir(&platforms_dir.join("missing"), 37), None);
    }
}
