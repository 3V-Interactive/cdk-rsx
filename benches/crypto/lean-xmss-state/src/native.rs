use crate::bench;
use crate::protocol::{Error, Exclusive, File, MAX_LOG, Result};
use std::fs::{File as Handle, OpenOptions};
use std::io::{self, Read, Seek, SeekFrom, Write};
use std::path::Path;
use std::time::Instant;

impl From<io::Error> for Error {
    fn from(_: io::Error) -> Self {
        Self::Untrusted
    }
}

// One stable witness inode per key, even when two clients have separate logs.
// Opening for normal use never creates files. Lock release follows handle drop,
// including process exit. This models cooperative local Linux clients only.
pub struct Session {
    witness: Handle,
    log: Handle,
}

impl Session {
    pub fn open(authority: &Path, log_path: &Path, fresh: bool) -> Result<Self> {
        let open = |path| {
            OpenOptions::new()
                .read(true)
                .write(true)
                .create_new(fresh)
                .open(path)
        };
        let witness = open(authority)?;
        witness.lock()?;
        let log = open(log_path)?;
        if fresh {
            for path in [authority, log_path] {
                Handle::open(path.parent().unwrap())?.sync_all()?;
            }
        }
        Ok(Self { witness, log })
    }

    fn file(&mut self, file: File) -> &mut Handle {
        match file {
            File::Witness => &mut self.witness,
            File::Log => &mut self.log,
        }
    }
}

impl Exclusive for Session {
    fn read(&mut self, file: File) -> Result<Vec<u8>> {
        let handle = self.file(file);
        handle.rewind()?;
        let mut bytes = vec![];
        handle.take(MAX_LOG as u64 + 1).read_to_end(&mut bytes)?;
        if bytes.len() > MAX_LOG {
            return Err(Error::Untrusted);
        }
        Ok(bytes)
    }

    fn persist(&mut self, file: File, data: &[u8]) -> Result<()> {
        let handle = self.file(file);
        handle.seek(match file {
            File::Witness => SeekFrom::Start(0),
            File::Log => SeekFrom::End(0),
        })?;
        handle.write_all(data)?;
        handle.sync_all()?;
        Ok(())
    }
}

pub fn run() {
    bench::known_answer();
    let start = Instant::now();
    for case in bench::CASES {
        let dir = tempfile::tempdir().unwrap();
        let authority = dir.path().join("witness");
        let log = dir.path().join("local");
        let mut session = Session::open(&authority, &log, true).unwrap();
        let result = bench::profile(&mut session, case, || start.elapsed().as_secs_f64() * 1e3);
        println!("{result}");
    }
}
