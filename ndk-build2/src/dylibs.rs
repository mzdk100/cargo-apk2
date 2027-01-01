use std::fs::File;
use std::io::{BufRead, BufReader, Result};
use std::path::{Path, PathBuf};

fn parse_link_search_paths(output_file: &Path, paths: &mut Vec<PathBuf>) -> Result<()> {
    for line in BufReader::new(File::open(output_file)?).lines() {
        let line = line?;
        if let Some(link_search) = line.strip_prefix("cargo:rustc-link-search=") {
            let mut pie = link_search.split('=');
            let (kind, path) = match (pie.next(), pie.next()) {
                (Some(kind), Some(path)) => (kind, path),
                (Some(path), None) => ("all", path),
                _ => unreachable!(),
            };
            match kind {
                // FIXME: 我们感兴趣的搜索路径类型
                "dependency" | "native" | "all" => paths.push(path.into()),
                _ => (),
            };
        }
    }
    Ok(())
}

pub fn get_libs_search_paths(
    target_dir: &Path,
    target_triple: &str,
    target_profile: &Path,
) -> Result<Vec<PathBuf>> {
    let mut paths = Vec::new();

    let deps_dir = target_dir
        .join(target_triple)
        .join(target_profile)
        .join("build");

    for dep_dir in deps_dir.read_dir()? {
        let dep_path = dep_dir?.path();
        if !dep_path.is_dir() {
            continue;
        }

        // Legacy Cargo layout (< 1.100): build/<pkg>-<hash>/output
        let legacy_output = dep_path.join("output");
        if legacy_output.is_file() {
            parse_link_search_paths(&legacy_output, &mut paths)?;
            continue;
        }

        // Cargo 1.100+ layout: build/<pkg>/<hash>/run/stdout
        for hash_entry in dep_path.read_dir()? {
            let new_output = hash_entry?.path().join("run").join("stdout");
            if new_output.is_file() {
                parse_link_search_paths(&new_output, &mut paths)?;
            }
        }
    }

    Ok(paths)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn collects_link_search_paths_from_both_cargo_layouts() {
        let root = std::env::temp_dir().join("ndk_build2_dylibs_test");
        let _ = std::fs::remove_dir_all(&root);
        let build = root
            .join("aarch64-linux-android")
            .join("debug")
            .join("build");

        let legacy = build.join("foo-1234abcd");
        std::fs::create_dir_all(&legacy).unwrap();
        std::fs::write(
            legacy.join("output"),
            "cargo:rustc-link-search=native=/legacy/lib\ncargo:rustc-link-search=/legacy/all\n",
        )
        .unwrap();

        let modern = build.join("bar").join("5678ef01").join("run");
        std::fs::create_dir_all(&modern).unwrap();
        std::fs::write(
            modern.join("stdout"),
            "cargo:rustc-link-search=dependency=/modern/lib\ncargo:rustc-link-search=framework=/skip\n",
        )
        .unwrap();

        let paths =
            get_libs_search_paths(&root, "aarch64-linux-android", Path::new("debug")).unwrap();
        assert_eq!(paths.len(), 3);
        assert!(paths.contains(&PathBuf::from("/legacy/lib")));
        assert!(paths.contains(&PathBuf::from("/legacy/all")));
        assert!(paths.contains(&PathBuf::from("/modern/lib")));
    }
}
