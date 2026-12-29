//! Local build backend.
//!
//! Output strings are verbatim ports of the Python `console.print` calls
//! (rich markup renders as plain text when piped, so the markup tags are
//! dropped here). The Python console writes to stderr; so does this.

use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::{Arc, OnceLock};

use anyhow::{anyhow, bail, ensure, Context, Result};
use indexmap::IndexMap;

use crate::operation::OperationContext;
use crate::plan::{DependencyBackend, Mount, Package, Step};

use crate::build::BuildBackend;

use crate::build::report::{build_started, build_step};

fn shorten_local_build_paths(description: &str, build_path: &Path) -> String {
    let build_path = build_path.to_string_lossy();
    if build_path.is_empty() {
        return description.to_owned();
    }

    let mut output = String::with_capacity(description.len());
    let mut remainder = description;
    while let Some(index) = remainder.find(build_path.as_ref()) {
        output.push_str(&remainder[..index]);
        let after_path = &remainder[index + build_path.len()..];
        if let Some(after_separator) = after_path
            .strip_prefix('/')
            .or_else(|| after_path.strip_prefix('\\'))
        {
            output.push('/');
            remainder = after_separator;
        } else if after_path.is_empty()
            || after_path.starts_with([
                ' ', '\t', '\n', '\r', '\'', '"', ';', ':', '|', '&', ')', ']', '}', ',',
            ])
        {
            output.push('/');
            remainder = after_path;
        } else {
            output.push_str(build_path.as_ref());
            remainder = after_path;
        }
    }
    output.push_str(remainder);
    output
}

/// Port of `utils.py::download_file`.
pub fn download_file(url: &str, path: &Path) -> Result<()> {
    let response = ureq::get(url)
        .call()
        .with_context(|| format!("Failed to download {url}"))?;
    let mut bytes: Vec<u8> = Vec::new();
    use std::io::Read;
    response
        .into_reader()
        .read_to_end(&mut bytes)
        .with_context(|| format!("Failed to read response body from {url}"))?;
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    std::fs::write(path, bytes)?;
    Ok(())
}

/// `shutil.ignore_patterns(...)` semantics: fnmatch on entry basenames at
/// every directory level.
fn build_ignore_set(patterns: &[String]) -> Result<globset::GlobSet> {
    let mut builder = globset::GlobSetBuilder::new();
    for pattern in patterns {
        builder.add(
            globset::Glob::new(pattern)
                .with_context(|| format!("Invalid ignore pattern: {pattern}"))?,
        );
    }
    Ok(builder.build()?)
}

/// Resolve the entire link chain before checking the canonical source root.
pub(super) fn resolve_in_root(root: &Path, path: &Path) -> Result<PathBuf> {
    let resolved = path
        .canonicalize()
        .with_context(|| format!("Failed to resolve copy source {}", path.display()))?;
    ensure!(
        resolved.starts_with(root),
        "Copy source {} resolves outside the source root {}",
        path.display(),
        root.display()
    );
    Ok(resolved)
}

fn copy_source_link(root: &Path, path: &Path, destination: &Path) -> Result<()> {
    let resolved = resolve_in_root(root, path)?;
    // Rebase even absolute links into the staged tree. Reusing the original
    // text could point back to the host or depend on an ignored intermediate.
    let mut link = PathBuf::new();
    for parent in path.ancestors().skip(1) {
        if let Ok(suffix) = resolved.strip_prefix(parent) {
            link.push(suffix);
            break;
        }
        link.push("..");
    }
    if link.as_os_str().is_empty() {
        link.push(".");
    }

    // A previous run input may already have staged a file or link here.
    // Replace it by renaming the new link without following the old one.
    let parent = destination.parent().context("Missing link parent")?;
    let staged = tempfile::Builder::new()
        .make_in(parent, |path| {
            #[cfg(unix)]
            {
                std::os::unix::fs::symlink(&link, path)
            }
            #[cfg(windows)]
            if resolved.is_dir() {
                std::os::windows::fs::symlink_dir(&link, path)
            } else {
                std::os::windows::fs::symlink_file(&link, path)
            }
            #[cfg(not(any(unix, windows)))]
            Err(std::io::Error::from(std::io::ErrorKind::Unsupported))
        })
        .with_context(|| format!("Failed to create symlink {}", destination.display()))?;
    staged
        .persist(destination)
        .with_context(|| format!("Failed to stage symlink {}", destination.display()))
}

// The walker opens these files before yielding the directory's children,
// even when link traversal is disabled. A rule can exclude its own file.
fn check_ignore_files(root: &Path, dir: &Path) -> Result<()> {
    for name in [".gitignore", ".git/info/exclude"] {
        let path = dir.join(name);
        if path.exists() {
            resolve_in_root(root, &path)?;
        }
    }
    Ok(())
}

/// Copy a canonical source tree. Git rules only control filtering, never
/// whether links may escape the selected directory.
pub(super) fn copy_tree(
    source: &Path,
    target: &Path,
    patterns: &[String],
    gitignore: bool,
) -> Result<()> {
    let explicit_ignore = build_ignore_set(patterns)?;
    // The root bypasses filter_entry, which can only return a boolean.
    if gitignore {
        check_ignore_files(source, source)?;
    }
    let filter_root = source.to_owned();
    let filter_error = Arc::new(OnceLock::new());
    let error = Arc::clone(&filter_error);
    let mut builder = ignore::WalkBuilder::new(source);
    builder
        .hidden(false)
        .follow_links(false)
        .git_ignore(gitignore)
        .git_exclude(gitignore)
        .git_global(false)
        .ignore(false)
        .parents(false)
        .require_git(false)
        .filter_entry(move |entry| {
            // The target of a project-wide copy or run input can live here.
            if error.get().is_some()
                || entry.file_name() == ".anybuild"
                || explicit_ignore.is_match(entry.file_name())
            {
                return false;
            }
            if gitignore && entry.file_type().is_some_and(|kind| kind.is_dir()) {
                if let Err(err) = check_ignore_files(&filter_root, entry.path()) {
                    let _ = error.set(err);
                    return false;
                }
            }
            true
        });

    std::fs::create_dir_all(target)?;
    for entry in builder.build() {
        let entry = entry.with_context(|| format!("Failed to walk {}", source.display()))?;
        if entry.depth() == 0 {
            continue;
        }
        let relative = entry
            .path()
            .strip_prefix(source)
            .with_context(|| format!("Failed to relativize {}", entry.path().display()))?;
        let destination = target.join(relative);
        if entry.path_is_symlink() {
            copy_source_link(source, entry.path(), &destination)?;
        } else if entry.file_type().is_some_and(|kind| kind.is_dir()) {
            std::fs::create_dir_all(&destination)?;
        } else {
            std::fs::copy(entry.path(), &destination)
                .with_context(|| format!("Failed to copy {}", entry.path().display()))?;
        }
    }
    if let Some(error) = filter_error.get() {
        bail!("{error:#}");
    }
    Ok(())
}

fn copy_source(
    base: &Path,
    input: &str,
    target: &Path,
    patterns: &[String],
    gitignore: bool,
) -> Result<()> {
    let path = pythonic_join(base, input);
    let source = resolve_in_root(&base.canonicalize()?, &path)?;
    // An explicit source link can name the target through a different path.
    if target
        .canonicalize()
        .is_ok_and(|existing| existing == source)
    {
        return Ok(());
    }
    if source.is_dir() {
        return copy_tree(&source, target, patterns, gitignore);
    }
    ensure!(
        source.is_file(),
        "Source {input} is not a file or directory"
    );
    if let Some(parent) = target.parent() {
        std::fs::create_dir_all(parent)?;
    }
    std::fs::copy(&source, target).with_context(|| format!("Failed to copy {}", path.display()))?;
    Ok(())
}

/// Python `base / part`: empty parts are no-ops and absolute parts replace
/// the base; the result is normalized (no trailing separator).
fn pythonic_join(base: &Path, part: &str) -> PathBuf {
    if part.is_empty() {
        return base.to_path_buf();
    }
    let part_path = Path::new(part);
    if part_path.is_absolute() {
        return part_path.to_path_buf();
    }
    base.join(part_path)
}

/// `shutil.which(program, path=PATH)`.
fn which(program: &str, search_paths: &[PathBuf]) -> Option<PathBuf> {
    fn is_executable_file(path: &Path) -> bool {
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            std::fs::metadata(path)
                .map(|m| m.is_file() && m.permissions().mode() & 0o111 != 0)
                .unwrap_or(false)
        }
        #[cfg(not(unix))]
        {
            path.is_file()
        }
    }
    if program.contains('/') {
        let candidate = PathBuf::from(program);
        let candidate = if candidate.is_absolute() {
            candidate
        } else {
            std::env::current_dir().ok()?.join(candidate)
        };
        return is_executable_file(&candidate).then_some(candidate);
    }
    for dir in search_paths {
        if dir.as_os_str().is_empty() {
            continue;
        }
        let candidate = dir.join(program);
        if is_executable_file(&candidate) {
            return Some(candidate);
        }
    }
    None
}

fn display_environment_variables(variables: &IndexMap<String, String>) -> String {
    variables
        .iter()
        .map(|(name, value)| {
            let value = serde_json::to_string(value)
                .expect("serializing an environment variable value cannot fail");
            format!("{name}={value}")
        })
        .collect::<Vec<_>>()
        .join(" ")
}

/// Port of `builders/local.py::LocalBuildBackend`.
pub struct LocalBuildBackend {
    pub src_dir: PathBuf,
    pub assets_path: PathBuf,
    pub anybuild_dir: PathBuf,
    pub local_path: PathBuf,
    pub build_path: PathBuf,
    workdir: PathBuf,
    runtime_path: Option<String>,
    operation: OperationContext,
}

impl LocalBuildBackend {
    pub fn new(
        src_dir: PathBuf,
        assets_path: PathBuf,
        anybuild_dir: Option<PathBuf>,
        operation: OperationContext,
    ) -> Self {
        let anybuild_dir = anybuild_dir.unwrap_or_else(|| src_dir.join(".anybuild"));
        let local_path = anybuild_dir.join("local");
        let build_path = local_path.join("build");
        Self {
            src_dir,
            assets_path,
            anybuild_dir,
            local_path,
            workdir: build_path.clone(),
            build_path,
            runtime_path: None,
            operation,
        }
    }

    pub fn get_mount_path(&self, name: &str) -> PathBuf {
        if name == "app" {
            self.build_path.join("app")
        } else {
            self.build_path.join("opt").join(name)
        }
    }

    fn report_build_step(&self, description: impl Into<String>) {
        let description = description.into();
        build_step(
            &self.operation,
            shorten_local_build_paths(&description, &self.build_path),
        );
    }

    fn search_paths(&self, env: &IndexMap<String, String>) -> Vec<PathBuf> {
        // Plan PATH values are colon-separated even on non-POSIX hosts.
        let mut paths: Vec<_> = env
            .get("PATH")
            .map_or("", String::as_str)
            .split(':')
            .map(|path| pythonic_join(&self.workdir, path))
            .collect();
        paths.extend(std::env::split_paths(
            &self.operation.environment_var("PATH").unwrap_or_default(),
        ));
        paths
    }

    fn install_mise_tool(
        &self,
        package: &Package,
        env: &IndexMap<String, String>,
        mise_paths: &IndexMap<String, Vec<PathBuf>>,
    ) -> Result<Vec<PathBuf>> {
        let paths = self.search_paths(env);
        let mise = which("mise", &paths).with_context(|| {
            format!("Build dependency {package} requires mise on PATH or --builder=docker")
        })?;
        let spec = package.mise_tool_spec();
        let path = std::env::join_paths(mise_paths.values().rev().flatten().chain(&paths))?;
        let command = |action: &str| {
            let mut command = Command::new(&mise);
            command
                .args([action, "--", &spec])
                .env_clear()
                .envs(env.iter())
                .env("PATH", &path)
                .current_dir(&self.workdir);
            command
        };
        let status = self
            .operation
            .command_status(&mut command("install"))
            .with_context(|| format!("Installing {package} with mise"))?;
        ensure!(
            status.success(),
            "mise could not install {package}: {status}"
        );

        let output = command("bin-paths")
            .output()
            .with_context(|| format!("Finding binaries for {package}"))?;
        ensure!(
            output.status.success(),
            "mise could not find binaries for {package}: {}",
            String::from_utf8_lossy(&output.stderr).trim(),
        );
        Ok(String::from_utf8(output.stdout)?
            .lines()
            .filter(|line| !line.is_empty())
            .map(PathBuf::from)
            .collect())
    }

    fn execute_step(
        &mut self,
        step: &Step,
        env: &mut IndexMap<String, String>,
        mise_paths: &mut IndexMap<String, Vec<PathBuf>>,
    ) -> Result<()> {
        let build_path = self.workdir.clone();
        match step {
            Step::Use(step) => {
                let deps = step
                    .dependencies
                    .iter()
                    .map(|dep| dep.to_string())
                    .collect::<Vec<_>>()
                    .join(", ");
                self.report_build_step(format!("Using dependencies: {deps}"));
                for package in &step.dependencies {
                    if package.backend == DependencyBackend::Mise {
                        let paths = self.install_mise_tool(package, env, mise_paths)?;
                        mise_paths.shift_remove(&package.name);
                        mise_paths.insert(package.name.clone(), paths);
                    }
                }
            }
            Step::Workdir(step) => {
                self.report_build_step(format!("Working in {}", step.path.display()));
                self.workdir = step.path.clone();
                std::fs::create_dir_all(&step.path)?;
            }
            Step::Run(step) => {
                let mut extra = String::new();
                let inputs = step.inputs.as_deref().unwrap_or(&[]);
                if !inputs.is_empty() {
                    for input in inputs {
                        let target = pythonic_join(&build_path, input);
                        self.report_build_step(format!(
                            "Copying {} to {}",
                            input,
                            target.display()
                        ));
                        copy_source(&self.src_dir, input, &target, &[], false)?;
                    }
                    let all_inputs = inputs.join(", ");
                    extra = format!(" # using {all_inputs}");
                }
                self.report_build_step(format!("$ {}{}", step.command, extra));
                let command_line = &step.command;
                let parts = shell_words::split(command_line)
                    .map_err(|e| anyhow!("Failed to parse command {command_line:?}: {e}"))?;
                let program = parts
                    .first()
                    .ok_or_else(|| anyhow!("Program is not installed: "))?;
                let search_paths: Vec<_> = mise_paths
                    .values()
                    .rev()
                    .flatten()
                    .cloned()
                    .chain(self.search_paths(env))
                    .collect();
                if which(program, &search_paths).is_none() {
                    bail!("Program is not installed: {program}");
                }
                // The command runs under bash, so its PATH is ':'-joined
                // regardless of host platform.
                let full_path = search_paths
                    .iter()
                    .map(|p| p.display().to_string())
                    .collect::<Vec<_>>()
                    .join(":");
                let mut command = Command::new("bash");
                self.operation.prepare_command(&mut command);
                command
                    .arg("-c")
                    .arg(command_line)
                    .env_clear()
                    .envs(env.iter())
                    .env("PATH", &full_path)
                    .current_dir(&build_path);
                let status = self
                    .operation
                    .command_status(&mut command)
                    .with_context(|| format!("Failed to run: {command_line}"))?;
                if !status.success() {
                    bail!(
                        "Command failed with exit code {}: {command_line}",
                        status.code().unwrap_or(-1)
                    );
                }
            }
            Step::Copy(step) => {
                let mut ignore_extra = String::new();
                let step_ignore = step.ignore.as_deref().unwrap_or(&[]);
                if !step_ignore.is_empty() {
                    ignore_extra = format!(" # ignoring {}", step_ignore.join(", "));
                }
                let mut ignore_matches: Vec<String> = step_ignore.to_vec();
                ignore_matches.push("Anybuild".to_owned());

                if step.is_download() {
                    self.report_build_step(format!(
                        "Download from {} to {}",
                        step.source, step.target
                    ));
                    download_file(&step.source, &pythonic_join(&build_path, &step.target))?;
                } else {
                    let base = match step.base.as_str() {
                        "source" => &self.src_dir,
                        "assets" => &self.assets_path,
                        other => bail!("Unknown base: {other}"),
                    };
                    self.report_build_step(format!(
                        "Copy to {} from {}{}",
                        step.target, step.source, ignore_extra
                    ));
                    let target = pythonic_join(&build_path, &step.target);
                    copy_source(base, &step.source, &target, &ignore_matches, step.gitignore)?;
                }
            }
            Step::Env(step) => {
                self.report_build_step(format!(
                    "Setting environment variables: {}",
                    display_environment_variables(&step.variables)
                ));
                for (key, value) in &step.variables {
                    env.insert(key.clone(), value.clone());
                }
            }
            Step::Path(step) => {
                self.report_build_step(format!("Add {} to PATH", step.path));
                let old = env.get("PATH").cloned().unwrap_or_default();
                env.insert("PATH".to_owned(), format!("{}:{}", step.path, old));
            }
            Step::WriteFile(step) => {
                let mut target = PathBuf::from(&step.path);
                if !target.is_absolute() {
                    target = build_path.join(&target);
                }
                self.report_build_step(format!("Write file {}", target.display()));
                if let Some(parent) = target.parent() {
                    std::fs::create_dir_all(parent)?;
                }
                std::fs::write(&target, &step.content)?;
            }
        }
        Ok(())
    }
}

impl BuildBackend for LocalBuildBackend {
    fn build(
        &mut self,
        _name: &str,
        env: &IndexMap<String, String>,
        // Already merged into `env` by `Anybuild::effective_env`, and this
        // backend runs on the caller's own machine.
        _build_env: &IndexMap<String, String>,
        mounts: &[Mount],
        steps: &[Step],
    ) -> Result<()> {
        build_started(&self.operation);
        let started_at = std::time::Instant::now();
        let base_path = self.local_path.clone();
        let _ = std::fs::remove_dir_all(&base_path);
        std::fs::create_dir_all(&base_path)?;
        std::fs::create_dir_all(&self.build_path)?;
        for mount in mounts {
            std::fs::create_dir_all(&mount.build_path)?;
        }
        let mut env = env.clone();
        let mut mise_paths = IndexMap::new();
        for step in steps {
            self.execute_step(step, &mut env, &mut mise_paths)?;
        }

        if let Some(path) = env.get("PATH") {
            std::fs::write(base_path.join(".path"), path)?;
        }
        self.runtime_path = env.get("PATH").cloned();

        crate::build::report::success(
            &self.operation,
            format!(
                "Build complete in {:.2}s",
                started_at.elapsed().as_secs_f64()
            ),
        );
        Ok(())
    }

    fn get_build_mount_path(&self, name: &str) -> PathBuf {
        self.get_mount_path(name)
    }

    fn get_artifact_mount_path(&self, name: &str) -> PathBuf {
        self.get_mount_path(name)
    }

    fn get_volume_path(&self, name: &str) -> PathBuf {
        self.anybuild_dir.join("volumes").join(name)
    }

    fn get_runtime_path(&self) -> Option<String> {
        self.runtime_path.clone()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn write(path: &Path, content: &str) {
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, content).unwrap();
    }

    #[cfg(unix)]
    fn source_steps(input: &str) -> [Step; 2] {
        use crate::plan::{CopyStep, RunStep};

        [
            Step::Copy(CopyStep {
                source: input.into(),
                target: input.into(),
                base: "source".into(),
                ignore: None,
                gitignore: false,
            }),
            Step::Run(RunStep {
                command: "touch ran".into(),
                inputs: Some(vec![input.into()]),
                outputs: None,
                group: None,
            }),
        ]
    }

    #[test]
    #[cfg(unix)]
    fn local_source_copies_reject_outside_links_before_running_commands() {
        use std::os::unix::fs::symlink;

        let tmp = tempfile::tempdir().unwrap();
        let src = tmp.path().join("src");
        std::fs::create_dir_all(src.join("tree/nested")).unwrap();
        write(&tmp.path().join("src-other/canary"), "outside");
        symlink("../src-other/canary", src.join("file")).unwrap();
        symlink("../src-other", src.join("dir")).unwrap();
        symlink("file", src.join("chain")).unwrap();
        symlink("../../dir", src.join("tree/nested/link")).unwrap();
        std::fs::create_dir(src.join("files")).unwrap();
        symlink("../chain", src.join("files/link")).unwrap();

        let mut backend = LocalBuildBackend::new(
            src,
            tmp.path().join("assets"),
            None,
            OperationContext::for_test(),
        );
        for (input, entry) in [
            ("file", "file"),
            ("dir", "dir"),
            ("chain", "chain"),
            ("dir/canary", "dir/canary"),
            ("../src-other/canary", "../src-other/canary"),
            ("tree", "tree/nested/link"),
            ("files", "files/link"),
        ] {
            for step in source_steps(input) {
                let result = backend.build(
                    "app",
                    &IndexMap::new(),
                    &IndexMap::new(),
                    &[],
                    std::slice::from_ref(&step),
                );
                let staged = backend.build_path.join(entry);
                assert!(staged.symlink_metadata().is_err(), "staged {step:?}");
                assert!(!backend.build_path.join("ran").exists(), "{step:?}");
                let error = result.unwrap_err();
                assert!(error.to_string().contains("outside"), "{step:?}: {error:#}");
            }
        }
    }

    #[test]
    #[cfg(unix)]
    fn local_source_copies_preserve_internal_links_without_applying_gitignore() {
        use std::os::unix::fs::symlink;

        let tmp = tempfile::tempdir().unwrap();
        let src = tmp.path().join("src");
        write(&src.join("tree/.gitignore"), "keep.txt\n");
        write(&src.join("tree/keep.txt"), "inside");
        symlink(src.join("tree/keep.txt"), src.join("tree/link")).unwrap();
        copy_source(&src, "tree/link", &src.join("tree/keep.txt"), &[], false).unwrap();
        assert_eq!(
            std::fs::read_to_string(src.join("tree/keep.txt")).unwrap(),
            "inside"
        );
        let mut backend = LocalBuildBackend::new(
            src,
            tmp.path().join("assets"),
            None,
            OperationContext::for_test(),
        );
        let [copy, run_tree] = source_steps(".");
        let [_, run_file] = source_steps("tree/link");
        for steps in [
            vec![run_tree.clone()],
            vec![run_tree, copy.clone()],
            vec![run_file, copy],
        ] {
            backend
                .build("app", &IndexMap::new(), &IndexMap::new(), &[], &steps)
                .unwrap();
            let staged = backend.build_path.join("tree/link");
            assert_eq!(std::fs::read_link(&staged).unwrap(), Path::new("keep.txt"));
            assert_eq!(std::fs::read_to_string(staged).unwrap(), "inside");
            assert!(backend.build_path.join("ran").exists());
            assert!(!backend.build_path.join(".anybuild").exists());
        }
    }

    #[test]
    fn copy_tree_skips_ignored_basenames_at_every_level() {
        let tmp = tempfile::tempdir().unwrap();
        let src = tmp.path().join("src");
        let dst = tmp.path().join("dst");
        write(&src.join("index.html"), "hello");
        write(&src.join("debug.log"), "log");
        write(&src.join("nested/keep.txt"), "keep");
        write(&src.join("nested/trace.log"), "log");
        write(&src.join("nested/node_modules/pkg/main.js"), "js");
        write(&src.join(".anybuild/state"), "state");
        write(&src.join("Anybuild"), "plan");

        copy_tree(
            &src,
            &dst,
            &[
                "*.log".to_owned(),
                "node_modules".to_owned(),
                "Anybuild".to_owned(),
            ],
            false,
        )
        .unwrap();

        assert!(dst.join("index.html").is_file());
        assert!(dst.join("nested/keep.txt").is_file());
        assert!(!dst.join("debug.log").exists());
        assert!(!dst.join("nested/trace.log").exists());
        assert!(!dst.join("nested/node_modules").exists());
        assert!(!dst.join(".anybuild").exists());
        assert!(!dst.join("Anybuild").exists());
    }

    #[test]
    fn python_staging_respects_gitignore_in_every_copy_branch() {
        for subdir in [false, true] {
            for all_files in [false, true] {
                for gitignore in [false, true] {
                    let project = tempfile::tempdir().unwrap();
                    let root = project.path();
                    let app = if subdir {
                        root.join("web")
                    } else {
                        root.to_owned()
                    };
                    std::fs::create_dir_all(&app).unwrap();
                    write(&root.join(".gitignore"), ".env\nprivate/\n");
                    write(&app.join("main.py"), "print('hello')\n");
                    write(&app.join("requirements.txt"), "");
                    write(&app.join(".env"), "DUMMY=not-a-secret\n");
                    write(&app.join("private/scratch"), "scratch\n");
                    let mut client = crate::Anybuild::new(root).with_config(serde_json::json!({
                        "python_install_requires_all_files": all_files,
                        "python_copy_gitignore": gitignore,
                    }));
                    if subdir {
                        client = client.with_subdir("web");
                    }
                    let plan = client.plan(crate::PlanOptions::default()).unwrap();
                    // Execute the real provider's source staging without installing tools.
                    let steps: Vec<_> = plan.serve.build.into_iter().filter(|step| {
                        matches!(step, Step::Copy(_) | Step::Workdir(_))
                            || matches!(step, Step::Run(run) if run.command.starts_with("cp -R . "))
                    }).collect();
                    let state = if subdir {
                        root.join(".anybuild/web")
                    } else {
                        root.join(".anybuild")
                    };
                    let mut backend = LocalBuildBackend::new(
                        root.to_owned(),
                        root.join("assets"),
                        Some(state),
                        OperationContext::for_test(),
                    );
                    backend
                        .build("app", &IndexMap::new(), &IndexMap::new(), &[], &steps)
                        .unwrap();
                    let artifact = backend.get_mount_path("app");
                    assert!(
                        artifact.join("main.py").is_file(),
                        "subdir={subdir}, all_files={all_files}, gitignore={gitignore}: {steps:?}"
                    );
                    for private in [".env", "private/scratch"] {
                        assert_eq!(
                            artifact.join(private).exists(),
                            !gitignore,
                            "subdir={subdir}, all_files={all_files}, gitignore={gitignore}"
                        );
                    }
                }
            }
        }
    }

    #[test]
    #[cfg(unix)]
    fn gitignore_rules_cannot_hide_their_own_outside_link() {
        use std::os::unix::fs::symlink;

        for rules in [".gitignore", "web/.gitignore", ".git/info/exclude"] {
            let tmp = tempfile::tempdir().unwrap();
            let source = tmp.path().canonicalize().unwrap().join("src");
            let link = source.join(rules);
            std::fs::create_dir_all(link.parent().unwrap()).unwrap();
            let outside = tmp.path().join("rules");
            write(&outside, "*\n");
            symlink(outside, link).unwrap();
            let error = copy_tree(&source, &tmp.path().join("dst"), &[], true).unwrap_err();
            assert!(error.to_string().contains("outside"), "{rules}: {error:#}");
        }
    }

    #[test]
    fn copy_tree_uses_root_nested_and_negated_gitignore_rules() {
        let tmp = tempfile::tempdir().unwrap();
        let src = tmp.path().canonicalize().unwrap().join("src");
        let dst = tmp.path().join("dst");
        write(
            &src.join(".gitignore"),
            "/target\n/.wasmer\n*.log\n!important.log\n",
        );
        write(&src.join("index.html"), "hello");
        write(&src.join("target/output.bin"), "ignored");
        write(&src.join(".wasmer/cache.bin"), "ignored");
        write(&src.join("debug.log"), "ignored");
        write(&src.join("important.log"), "kept");
        write(&src.join("web/.gitignore"), "cache/\n");
        write(&src.join("web/cache/output.bin"), "ignored");
        write(&src.join("web/service-worker/.wasmer/host.html"), "kept");
        write(
            &src.join("web/node_modules/pkg/main.js"),
            "ignored explicitly",
        );

        copy_tree(&src, &dst, &["node_modules".to_owned()], true).unwrap();

        assert!(dst.join("index.html").is_file());
        assert!(dst.join("important.log").is_file());
        assert!(dst.join("web/service-worker/.wasmer/host.html").is_file());
        assert!(!dst.join("target").exists());
        assert!(!dst.join(".wasmer").exists());
        assert!(!dst.join("debug.log").exists());
        assert!(!dst.join("web/cache").exists());
        assert!(!dst.join("web/node_modules").exists());
    }

    #[test]
    fn copy_tree_merges_into_existing_target() {
        // shutil.copytree(dirs_exist_ok=True): existing files overwritten,
        // unrelated files left alone.
        let tmp = tempfile::tempdir().unwrap();
        let src = tmp.path().join("src");
        let dst = tmp.path().join("dst");
        write(&src.join("a.txt"), "new");
        write(&dst.join("a.txt"), "old");
        write(&dst.join("other.txt"), "keep");

        copy_tree(&src, &dst, &[], false).unwrap();

        assert_eq!(std::fs::read_to_string(dst.join("a.txt")).unwrap(), "new");
        assert_eq!(
            std::fs::read_to_string(dst.join("other.txt")).unwrap(),
            "keep"
        );
    }

    #[test]
    fn ignore_patterns_use_fnmatch_star_and_question() {
        let tmp = tempfile::tempdir().unwrap();
        let src = tmp.path().join("src");
        let dst = tmp.path().join("dst");
        write(&src.join("cache-1"), "x");
        write(&src.join("cache-22"), "x");
        write(&src.join("cachet"), "x");

        copy_tree(&src, &dst, &["cache-?".to_owned()], false).unwrap();

        assert!(!dst.join("cache-1").exists());
        assert!(dst.join("cache-22").is_file());
        assert!(dst.join("cachet").is_file());
    }

    #[test]
    fn pythonic_join_matches_pathlib() {
        assert_eq!(pythonic_join(Path::new("/a/b"), ""), Path::new("/a/b"));
        assert_eq!(pythonic_join(Path::new("/a/b"), "c"), Path::new("/a/b/c"));
        assert_eq!(
            pythonic_join(Path::new("/a/b"), "/opt/x"),
            Path::new("/opt/x")
        );
    }

    #[test]
    fn environment_variables_are_displayed_as_assignments() {
        let mut map = IndexMap::new();
        map.insert("NODE_ENV".to_owned(), "production".to_owned());
        map.insert("MESSAGE".to_owned(), "say \"hello\"\nnow".to_owned());
        assert_eq!(
            display_environment_variables(&map),
            r#"NODE_ENV="production" MESSAGE="say \"hello\"\nnow""#
        );
    }

    #[test]
    fn local_build_progress_uses_virtual_absolute_paths() {
        let root = Path::new("/Users/example/project/.anybuild/local/build");

        assert_eq!(
            shorten_local_build_paths(
                "$ mkdir -p /Users/example/project/.anybuild/local/build/opt/assets",
                root,
            ),
            "$ mkdir -p /opt/assets"
        );
        assert_eq!(
            shorten_local_build_paths(
                "Copy to /Users/example/project/.anybuild/local/build/opt/assets/optimize-node-modules.sh from node/optimize-node-modules.sh",
                root,
            ),
            "Copy to /opt/assets/optimize-node-modules.sh from node/optimize-node-modules.sh"
        );
        assert_eq!(
            shorten_local_build_paths(
                "$ bash /Users/example/project/.anybuild/local/build/opt/assets/optimize-node-modules.sh node_modules",
                root,
            ),
            "$ bash /opt/assets/optimize-node-modules.sh node_modules"
        );
        assert_eq!(
            shorten_local_build_paths(
                "$ cp -R . /Users/example/project/.anybuild/local/build/app",
                root,
            ),
            "$ cp -R . /app"
        );
        assert_eq!(
            shorten_local_build_paths("$ cd /Users/example/project/.anybuild/local/build", root,),
            "$ cd /"
        );
        assert_eq!(
            shorten_local_build_paths(
                "$ touch /Users/example/project/.anybuild/local/build-cache",
                root,
            ),
            "$ touch /Users/example/project/.anybuild/local/build-cache"
        );
    }
}
