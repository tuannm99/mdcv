//! `mmdc` (Mermaid CLI) backend (ADR-0004), invoked as a subprocess with an explicit
//! argv array — never a shell string (GUIDE.md §11.3: "Invoke the renderer safely
//! without shell interpolation.", "Avoid shell command injection.").

use std::io::Read;
use std::process::{Command, ExitStatus, Stdio};
use std::thread;
use std::time::{Duration, Instant};

use crate::error::{DiagramError, DiagramResult};
use crate::mermaid::validation::validate_artifact;
use crate::options::variables_json;
use crate::options::DiagramOptions;
use crate::output::RenderedDiagram;
use crate::renderer::DiagramRenderer;

const DEFAULT_EXECUTABLE: &str = "mmdc";
const DEFAULT_TIMEOUT: Duration = Duration::from_secs(30);

/// A [`DiagramRenderer`] backed by `mmdc`. GUIDE.md §11.3 requirements this
/// satisfies: configurable executable path ([`Self::with_executable`]), an
/// execution timeout ([`Self::with_timeout`]), captured stdout/stderr, and
/// artifact validation before returning success. Detecting whether `mmdc` is
/// installed and checking its version are the same operation here
/// ([`DiagramRenderer::version`]) — there is no separate probe, just a `--version`
/// invocation whose failure to even spawn means "not installed".
pub struct MmdcBackend {
    executable: String,
    timeout: Duration,
}

impl MmdcBackend {
    pub fn new() -> Self {
        Self {
            executable: DEFAULT_EXECUTABLE.to_string(),
            timeout: DEFAULT_TIMEOUT,
        }
    }

    pub fn with_executable(mut self, executable: impl Into<String>) -> Self {
        self.executable = executable.into();
        self
    }

    pub fn with_timeout(mut self, timeout: Duration) -> Self {
        self.timeout = timeout;
        self
    }

    /// Spawns `self.executable` with `args`, enforcing `self.timeout`. stdout/stderr
    /// are read on dedicated threads concurrently with waiting for exit — reading
    /// them only *after* the child exits would deadlock on any output larger than the
    /// OS pipe buffer (a real risk: Puppeteer/Chromium, which `mmdc` wraps, is often
    /// chatty on stderr).
    fn run(&self, args: &[String]) -> DiagramResult<(ExitStatus, Vec<u8>, Vec<u8>)> {
        let mut child = Command::new(&self.executable)
            .args(args)
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .map_err(|source| {
                if source.kind() == std::io::ErrorKind::NotFound {
                    DiagramError::NotInstalled {
                        executable: self.executable.clone(),
                    }
                } else {
                    DiagramError::Spawn {
                        executable: self.executable.clone(),
                        source,
                    }
                }
            })?;

        let mut stdout_pipe = child.stdout.take().expect("stdout was piped");
        let mut stderr_pipe = child.stderr.take().expect("stderr was piped");
        let stdout_handle = thread::spawn(move || {
            let mut buf = Vec::new();
            let _ = stdout_pipe.read_to_end(&mut buf);
            buf
        });
        let stderr_handle = thread::spawn(move || {
            let mut buf = Vec::new();
            let _ = stderr_pipe.read_to_end(&mut buf);
            buf
        });

        let start = Instant::now();
        let status = loop {
            if let Some(status) = child.try_wait().map_err(|source| DiagramError::Spawn {
                executable: self.executable.clone(),
                source,
            })? {
                break status;
            }
            if start.elapsed() >= self.timeout {
                let _ = child.kill();
                let _ = child.wait();
                return Err(DiagramError::Timeout {
                    executable: self.executable.clone(),
                    timeout_secs: self.timeout.as_secs(),
                });
            }
            thread::sleep(Duration::from_millis(20));
        };

        let stdout = stdout_handle.join().unwrap_or_default();
        let stderr = stderr_handle.join().unwrap_or_default();
        Ok((status, stdout, stderr))
    }
}

impl Default for MmdcBackend {
    fn default() -> Self {
        Self::new()
    }
}

impl DiagramRenderer for MmdcBackend {
    fn render(&self, source: &str, options: &DiagramOptions) -> DiagramResult<RenderedDiagram> {
        let workdir = tempfile::tempdir().map_err(|source| DiagramError::Io {
            path: "<temporary directory>".to_string(),
            source,
        })?;
        let input_path = workdir.path().join("diagram.mmd");
        let format = options.format();
        let output_path = workdir.path().join(format!("diagram.{}", format.as_str()));

        std::fs::write(&input_path, source).map_err(|source| DiagramError::Io {
            path: input_path.display().to_string(),
            source,
        })?;

        let mut args = vec![
            "-i".to_string(),
            input_path.display().to_string(),
            "-o".to_string(),
            output_path.display().to_string(),
        ];
        if let Some(theme) = options.theme {
            args.push("-t".to_string());
            args.push(theme.as_str().to_string());
        }
        if !options.variables.is_empty() {
            let config_path = workdir.path().join("config.json");
            let config = format!(
                r#"{{"themeVariables":{}}}"#,
                variables_json(&options.variables)
            );
            std::fs::write(&config_path, config).map_err(|source| DiagramError::Io {
                path: config_path.display().to_string(),
                source,
            })?;
            args.push("-c".to_string());
            args.push(config_path.display().to_string());
        }
        if let Some(background) = &options.background {
            args.push("-b".to_string());
            args.push(background.clone());
        }
        if let Some(width) = options.width {
            args.push("-w".to_string());
            args.push(width.to_string());
        }
        if let Some(height) = options.height {
            args.push("-H".to_string());
            args.push(height.to_string());
        }
        if let Some(scale) = options.scale {
            args.push("-s".to_string());
            args.push(scale.to_string());
        }

        let (status, _stdout, stderr) = self.run(&args)?;

        if !status.success() {
            return Err(DiagramError::RenderFailed {
                executable: self.executable.clone(),
                exit_code: status.code(),
                stderr: String::from_utf8_lossy(&stderr).into_owned(),
            });
        }

        let bytes = std::fs::read(&output_path).map_err(|_| DiagramError::MissingOutput {
            executable: self.executable.clone(),
        })?;

        validate_artifact(format, &bytes).map_err(|reason| DiagramError::InvalidArtifact {
            executable: self.executable.clone(),
            format: format.as_str(),
            reason,
        })?;

        Ok(RenderedDiagram { format, bytes })
    }

    fn version(&self) -> DiagramResult<String> {
        let (status, stdout, stderr) = self.run(&["--version".to_string()])?;
        if !status.success() {
            return Err(DiagramError::VersionDetectionFailed {
                executable: self.executable.clone(),
                reason: String::from_utf8_lossy(&stderr).into_owned(),
            });
        }
        let text = String::from_utf8_lossy(&stdout).trim().to_string();
        if text.is_empty() {
            return Err(DiagramError::VersionDetectionFailed {
                executable: self.executable.clone(),
                reason: "empty output".to_string(),
            });
        }
        Ok(text)
    }
}
