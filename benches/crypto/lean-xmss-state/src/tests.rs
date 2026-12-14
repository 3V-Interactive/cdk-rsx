use crate::bench::{known_answer, message};
use crate::native::Session;
use crate::protocol::{Error::*, Event::*, File::*, Phase::*, *};
use crate::{Key, Message, Signature, generate, restore, valid};
use std::collections::BTreeMap;
use std::fs;
use std::io::{BufRead, BufReader, Read};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use zeroize::Zeroizing;

fn leaf(sig: &Signature) -> u32 {
    u32::from_le_bytes(*sig.first_chunk().unwrap())
}

struct Fixture {
    _dir: tempfile::TempDir,
    witness: PathBuf,
    log: PathBuf,
}

impl Fixture {
    fn new(key: &Key) -> Self {
        let dir = tempfile::tempdir().unwrap();
        let witness = dir.path().join("witness");
        let log = dir.path().join("log");
        provision(&mut Session::open(&witness, &log, true).unwrap(), key).unwrap();
        Self {
            _dir: dir,
            witness,
            log,
        }
    }

    fn reopen(&self) -> Session {
        Session::open(&self.witness, &self.log, false).unwrap()
    }
}

// One oracle per independent key. Track actual signing even if release is
// interrupted. Retrying deterministic signing would pass a byte-only oracle.
#[derive(Default)]
struct Trace {
    uses: BTreeMap<u32, Message>,
    replies: BTreeMap<u64, Signature>,
}

impl Trace {
    fn run(
        &mut self,
        store: &mut impl Exclusive,
        key: &Key,
        id: u64,
        msg: Message,
        cut: Option<Event>,
    ) -> Result<Signature> {
        let mut active = None;
        let result = deliver(store, key, id, &msg, |e| {
            match e {
                Signing(i) => active = Some(i),
                Signed => assert!(self.uses.insert(active.take().unwrap(), msg).is_none()),
                _ => {}
            }
            if Some(e) == cut {
                Err(Interrupted)
            } else {
                Ok(())
            }
        });
        if let Ok(sig) = result {
            assert_eq!(self.uses[&leaf(&sig)], msg);
            assert!(valid(&key.public_key().to_bytes(), &msg, &sig));
            assert_eq!(self.replies.entry(id).or_insert(sig), &sig);
        }
        result
    }
}

#[test]
fn crash_matrix_reopens_only_proven_state() {
    // Every durable write has two cuts. A gap between files quarantines the
    // key. A complete reservation stays consumed even before first use.
    let cuts = [
        (Before(Reserve, Witness), None),
        (After(Reserve, Witness), Some(Untrusted)),
        (Before(Reserve, Log), Some(Untrusted)),
        (After(Reserve, Log), Some(Burned)),
        (Signing(5), Some(Burned)),
        (Signed, Some(Burned)),
        (Before(Save, Witness), Some(Burned)),
        (After(Save, Witness), Some(Untrusted)),
        (Before(Save, Log), Some(Untrusted)),
        (After(Save, Log), None),
        (Release, None),
    ];
    for (case, (cut, rejection)) in cuts.into_iter().enumerate() {
        let key = generate(Zeroizing::new([case as u8; 32]), 5, 6);
        let fixture = Fixture::new(&key);
        let mut trace = Trace::default();
        let msg = message(17);
        assert_eq!(
            trace.run(&mut fixture.reopen(), &key, 17, msg, Some(cut)),
            Err(Interrupted)
        );
        let retry = trace.run(&mut fixture.reopen(), &key, 17, msg, None);
        if let Some(reason) = rejection {
            assert_eq!(retry, Err(reason), "{cut:?}");
        } else {
            assert_eq!(leaf(&retry.unwrap()), 5);
            assert_eq!(trace.run(&mut fixture.reopen(), &key, 17, msg, None), retry);
        }
        let blocked = rejection == Some(Untrusted);
        let mut changed = msg;
        changed[35] ^= 1;
        assert_eq!(
            trace.run(&mut fixture.reopen(), &key, 17, changed, None),
            Err(if blocked { Untrusted } else { Conflict })
        );
        let other = trace.run(&mut fixture.reopen(), &key, 18, changed, None);
        if blocked {
            assert_eq!(other, Err(Untrusted));
        } else {
            assert_eq!(leaf(&other.unwrap()), 6);
            assert_eq!(
                trace.run(&mut fixture.reopen(), &key, 19, msg, None),
                Err(Exhausted)
            );
        }
    }
}

struct Fault {
    session: Session,
    write: usize,
    fail_read: usize,
    torn: bool,
}

impl Exclusive for Fault {
    fn read(&mut self, file: File) -> Result<Vec<u8>> {
        self.fail_read = self.fail_read.saturating_sub(1);
        if self.fail_read == 0 {
            return Err(Untrusted);
        }
        self.session.read(file)
    }

    fn persist(&mut self, file: File, data: &[u8]) -> Result<()> {
        self.write = self.write.saturating_sub(1);
        if self.write == 0 {
            self.write = usize::MAX;
            if self.torn {
                self.session.persist(file, &data[..data.len() / 2])?;
            }
            // False acknowledgement, including for a completely lost write.
            return Ok(());
        }
        self.session.persist(file, data)
    }
}

#[test]
fn lost_or_torn_write_fails_before_use_or_release() {
    for torn in [false, true] {
        for write in 1..=4 {
            let key = generate(
                Zeroizing::new([20 + write as u8 + 4 * u8::from(torn); 32]),
                0,
                1,
            );
            let f = Fixture::new(&key);
            let mut trace = Trace::default();
            let mut store = Fault {
                session: f.reopen(),
                write,
                fail_read: usize::MAX,
                torn,
            };
            assert_eq!(
                trace.run(&mut store, &key, 1, message(1), None),
                Err(Untrusted)
            );
            drop(store);
            assert_eq!(
                trace.run(&mut f.reopen(), &key, 2, message(2), None),
                Err(Untrusted)
            );
            assert_eq!(trace.uses.len(), usize::from(write > 2));
            assert!(trace.replies.is_empty());
        }
    }
}

#[test]
fn no_freshness_proof_at_admission_before_signing_or_before_release() {
    for fail_read in 1..=6 {
        let key = generate(Zeroizing::new([40 + fail_read as u8; 32]), 0, 1);
        let f = Fixture::new(&key);
        let mut trace = Trace::default();
        let mut store = Fault {
            session: f.reopen(),
            write: usize::MAX,
            fail_read,
            torn: false,
        };
        assert_eq!(
            trace.run(&mut store, &key, 1, message(1), None),
            Err(Untrusted)
        );
        assert_eq!(trace.uses.len(), usize::from(fail_read > 4));
        assert!(trace.replies.is_empty());
        drop(store);
        let retry = trace.run(&mut f.reopen(), &key, 1, message(1), None);
        if (3..=4).contains(&fail_read) {
            assert_eq!(retry, Err(Burned));
        } else {
            assert_eq!(leaf(&retry.unwrap()), 0);
        }
    }
}

#[test]
fn interrupted_enrollment_never_resets_existing_files() {
    let key = generate(Zeroizing::new([35; 32]), 0, 1);
    for write in [1, 2] {
        let dir = tempfile::tempdir().unwrap();
        let (witness, log) = (dir.path().join("witness"), dir.path().join("log"));
        let mut store = Fault {
            session: Session::open(&witness, &log, true).unwrap(),
            write,
            fail_read: usize::MAX,
            torn: false,
        };
        assert_eq!(provision(&mut store, &key), Err(Untrusted));
        drop(store);
        assert!(matches!(
            Session::open(&witness, &log, true),
            Err(Untrusted)
        ));
        let mut session = Session::open(&witness, &log, false).unwrap();
        assert_eq!(
            deliver(&mut session, &key, 0, &message(0), |_| panic!()),
            Err(Untrusted)
        );
    }
}

#[test]
fn cached_subtree_boundary() {
    let key = generate(Zeroizing::new([36; 32]), 1023, 1024);
    let f = Fixture::new(&key);
    let mut trace = Trace::default();
    let [a, b] = [0, 1].map(|i| {
        trace
            .run(&mut f.reopen(), &key, i, message(i), None)
            .unwrap()
    });
    assert_eq!([leaf(&a), leaf(&b)], [1023, 1024]);
    assert_eq!(crate::bench::changed_siblings(&a, &b), 11);
}

#[test]
fn stale_backup_device_clone_missing_files_and_key_swap() {
    let key = generate(Zeroizing::new([30; 32]), 7, 9);
    let other = generate(Zeroizing::new([31; 32]), 7, 9);
    let f = Fixture::new(&key);
    let backup = f.log.with_extension("backup");
    fs::copy(&f.log, &backup).unwrap();
    let mut trace = Trace::default();
    let first = trace
        .run(&mut f.reopen(), &key, 1, message(1), None)
        .unwrap();
    let mut clone = Session::open(&f.witness, &backup, false).unwrap();
    assert_eq!(
        trace.run(&mut clone, &key, 2, message(2), None),
        Err(Untrusted)
    );
    drop(clone);
    let latest = fs::read(&f.log).unwrap();
    fs::copy(&backup, &f.log).unwrap();
    assert_eq!(
        trace.run(&mut f.reopen(), &key, 2, message(2), None),
        Err(Untrusted)
    );
    fs::write(&f.log, &latest).unwrap();
    assert_eq!(
        trace.run(&mut f.reopen(), &other, 2, message(2), None),
        Err(Untrusted)
    );
    assert_eq!(
        trace.run(&mut f.reopen(), &key, 1, message(1), None),
        Ok(first)
    );
    let mut corrupted = latest.clone();
    corrupted[55] ^= 1;
    fs::write(&f.log, corrupted).unwrap();
    assert_eq!(
        trace.run(&mut f.reopen(), &key, 1, message(1), None),
        Err(Untrusted)
    );
    fs::remove_file(&f.log).unwrap();
    assert!(matches!(
        Session::open(&f.witness, &f.log, false),
        Err(Untrusted)
    ));
    fs::write(&f.log, latest).unwrap();
    fs::remove_file(&f.witness).unwrap();
    assert!(matches!(
        Session::open(&f.witness, &f.log, false),
        Err(Untrusted)
    ));
    assert_eq!(trace.uses.len(), 1);
}

#[test]
fn authenticated_cache_end_of_tree_and_late_retry() {
    known_answer();
    let seed = || Zeroizing::new([32; 32]);
    let key = generate(seed(), u32::MAX - 1, u32::MAX);
    let mut cache = key.cache_to_bytes();
    let trusted = key.public_key().to_bytes();
    let f = Fixture::new(&key);
    drop(key);
    let key = restore(seed(), &trusted, &cache).unwrap();
    assert!(restore(Zeroizing::new([33; 32]), &trusted, &cache).is_none());
    cache[8] ^= 1;
    assert!(restore(seed(), &trusted, &cache).is_none());
    let mut trace = Trace::default();
    for i in [0, 1] {
        let sig = trace
            .run(&mut f.reopen(), &key, i, message(i), None)
            .unwrap();
        assert_eq!(leaf(&sig), u32::MAX - 1 + i as u32);
    }
    let bytes = fs::read(&f.log).unwrap();
    assert_eq!(
        trace.run(&mut f.reopen(), &key, 2, message(2), None),
        Err(Exhausted)
    );
    trace
        .run(&mut f.reopen(), &key, 0, message(0), None)
        .unwrap();
    assert_eq!(fs::read(&f.log).unwrap(), bytes);
    assert_eq!(trace.uses.len(), 2);
    assert_eq!(provision(&mut f.reopen(), &key), Err(Untrusted));
}

fn child(dir: &Path, key: &Key, slot: usize, id: u64) {
    let witness = dir.join("witness");
    let log = dir.join("log");
    // All clients first observe the parent's lock, then block on it.
    assert!(matches!(
        fs::File::open(&witness).unwrap().try_lock(),
        Err(fs::TryLockError::WouldBlock)
    ));
    println!("waiting");
    let mut store = Session::open(&witness, &log, false).unwrap();
    let mut signed = false;
    let sig = deliver(&mut store, key, id, &message(id), |event| {
        if (id == 5 && event == Signed) || (id == 6 && event == Release) {
            std::process::exit(42);
        }
        signed |= matches!(event, Signing(_));
        Ok(())
    })
    .unwrap();
    fs::write(dir.join(slot.to_string()), sig).unwrap();
    if signed {
        fs::File::create_new(dir.join(format!("used-{}", leaf(&sig)))).unwrap();
    }
}

fn race(f: &Fixture, requests: &[u64]) {
    let guard = f.reopen();
    let mut children = vec![];
    for (slot, &id) in requests.iter().enumerate() {
        let mut process = Command::new(std::env::current_exe().unwrap())
            .args([
                "--exact",
                "tests::process_races_and_process_death",
                "--nocapture",
            ])
            .env("XMSS4_TEST_DIR", f.log.parent().unwrap())
            .env("XMSS4_TEST_SLOT", slot.to_string())
            .env("XMSS4_TEST_ID", id.to_string())
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        let mut reader = BufReader::new(process.stdout.take().unwrap());
        assert!(
            reader
                .by_ref()
                .lines()
                .any(|line| line.unwrap().ends_with("waiting"))
        );
        children.push((process, reader, id));
    }
    drop(guard);
    for (mut process, _reader, id) in children {
        let code = if id >= 5 { 42 } else { 0 };
        assert_eq!(process.wait().unwrap().code(), Some(code));
    }
}

#[test]
fn process_races_and_process_death() {
    let key = generate(Zeroizing::new([34; 32]), 0, 5);
    if let Some(dir) = std::env::var_os("XMSS4_TEST_DIR") {
        let slot = std::env::var("XMSS4_TEST_SLOT").unwrap().parse().unwrap();
        let id = std::env::var("XMSS4_TEST_ID").unwrap().parse().unwrap();
        return child(Path::new(&dir), &key, slot, id);
    }
    let f = Fixture::new(&key);
    let requests = [1, 2, 1, 3];
    race(&f, &requests);
    let mut used = BTreeMap::new();
    for (slot, id) in requests.into_iter().enumerate() {
        let bytes = fs::read(f.log.with_file_name(slot.to_string())).unwrap();
        let sig = deliver(&mut f.reopen(), &key, id, &message(id), |event| {
            assert_eq!(event, Release);
            Ok(())
        })
        .unwrap();
        assert_eq!(bytes, sig);
        assert_eq!(*used.entry(leaf(&sig)).or_insert(id), id);
    }
    assert_eq!(used.keys().copied().collect::<Vec<_>>(), [0, 1, 2]);
    race(&f, &[5]);
    assert_eq!(
        deliver(&mut f.reopen(), &key, 5, &message(5), |_| panic!()),
        Err(Burned)
    );
    race(&f, &[6]);
    let saved = fs::read(&f.log).unwrap();
    let retry = deliver(&mut f.reopen(), &key, 6, &message(6), |e| {
        assert_eq!(e, Release);
        Ok(())
    })
    .unwrap();
    assert_eq!(leaf(&retry), 4);
    assert!(saved.ends_with(&retry));
}
