use std::io::BufReader;
use std::process::{Child, ChildStdin, ChildStdout, Command};

pub struct NvimProcess {
    child: Option<Child>,
    stdin: Option<ChildStdin>,
    stdout_reader: Option<BufReader<ChildStdout>>,
}

impl NvimProcess {
    pub fn spawn(embed_args: &[&str]) -> Result<Self, std::io::Error> {
        let mut cmd = Command::new("nvim");
        cmd.arg("--embed");
        cmd.arg("--headless");
        for arg in embed_args {
            cmd.arg(arg);
        }
        cmd.stdin(std::process::Stdio::piped());
        cmd.stdout(std::process::Stdio::piped());
        cmd.stderr(std::process::Stdio::piped());

        let mut child = cmd.spawn()?;
        let stdin = child.stdin.take();
        let stdout = child.stdout.take();
        let stdout_reader = stdout.map(BufReader::new);

        Ok(Self {
            child: Some(child),
            stdin,
            stdout_reader,
        })
    }

    pub fn stdin(&self) -> Option<&ChildStdin> {
        self.stdin.as_ref()
    }

    pub fn stdin_mut(&mut self) -> Option<&mut ChildStdin> {
        self.stdin.as_mut()
    }

    pub fn take_stdin(&mut self) -> Option<ChildStdin> {
        self.stdin.take()
    }

    pub fn take_stdout_reader(&mut self) -> Option<BufReader<ChildStdout>> {
        self.stdout_reader.take()
    }

    pub fn take_stdout(&mut self) -> Option<ChildStdout> {
        self.stdout_reader.take().map(|r| r.into_inner())
    }

    pub fn stdout_reader_mut(&mut self) -> Option<&mut BufReader<ChildStdout>> {
        self.stdout_reader.as_mut()
    }

    pub fn id(&self) -> Option<u32> {
        self.child.as_ref().map(|c| c.id())
    }

    pub fn kill(mut self) -> Result<(), std::io::Error> {
        if let Some(mut child) = self.child.take() {
            let _ = child.kill();
            let _ = child.wait();
        }
        Ok(())
    }
}

impl Drop for NvimProcess {
    fn drop(&mut self) {
        if let Some(mut child) = self.child.take() {
            let _ = child.kill();
        }
    }
}

pub fn nvim_args() -> Vec<&'static str> {
    vec!["--embed", "--headless", "-c", "set ext_linegrid=true"]
}
