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
