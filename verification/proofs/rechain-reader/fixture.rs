// The runner fills each SDK marker with a contiguous selection from reader/mod.rs.
#![allow(dead_code)]
#[cfg(not(target_pointer_width = "64"))]
compile_error!("native64 proof");

// SDK:result

type Hash = [u8; 32];

struct Cursor {
    next: u64,
    initialized: bool,
    has_hash: bool,
    hash: Hash,
}

struct Redirect {
    start: u64,
    length: u64,
    depth: u8,
    principal: u8,
    method: ArchiveMethod,
}

struct ArchiveMethod;
impl ArchiveMethod {
    fn as_str(&self) -> &'static str {
        "archive"
    }
}

mod wire {
    #[derive(Default)]
    pub struct GetBlocksFn {
        pub principal: u8,
        pub method: &'static str,
    }

    impl GetBlocksFn {
        pub fn new(principal: u8, method: &'static str) -> Self {
            Self { principal, method }
        }
    }
}

#[derive(Default)]
struct Request {
    callback: wire::GetBlocksFn,
    range: Range,
    depth: u8,
    probe: bool,
}

#[derive(Default)]
struct Range {
    start: u64,
    length: u64,
}

struct Poll {
    first: u64,
    end: u64,
    routes: Calls,
}

#[derive(Default)]
struct Calls {
    items: [Request; 2],
    count: usize,
}

impl std::ops::Deref for Calls {
    type Target = [Request];

    fn deref(&self) -> &[Request] {
        &self.items[..self.count]
    }
}

impl Poll {
    // Record calls in order. With at most one saved redirect, the routes
    // exposed to the SDK's source selection are already sorted.
    fn enqueue(
        &mut self,
        callback: wire::GetBlocksFn,
        start: u64,
        length: u64,
        depth: u8,
        probe: bool,
    ) -> Result<(), ()> {
        self.routes.items[self.routes.count] =
            Request { callback, range: Range { start, length }, depth, probe };
        self.routes.count += 1;
        Ok(())
    }

    fn local(&self) -> Option<&Request> {
        self.routes.last().filter(|r| r.depth == 0)
    }
}

#[derive(Debug)]
enum StorageError {
    Corrupt(&'static str),
}

struct Limits {
    max_blocks: u32,
}

struct Reader {
    source: u8,
    limits: Limits,
}

struct View {
    owner: Reader,
}

struct Saved<'a> {
    redirects: &'a [Redirect],
}

impl View {
    fn begin(&self, original: &Cursor, saved: Saved<'_>) -> Result<Poll, StorageError> {
        let mut poll = Poll {
            // SDK:window
            routes: Calls::default(),
        };
        {
            // SDK:clip
        }
        // SDK:gap
        Ok(poll)
    }
}

mod cdk_rsx {
    pub fn trap(_: &str) -> ! {
        panic!("out-of-bounds acknowledgement")
    }
}

// Input corresponds to an already verified and decoded adjacent prefix.
// Observe the writes through the hash assignment, before redirect replacement.
fn acknowledge(
    poll: &Poll,
    actions: &[u8],
    verified: &[(u64, (), Hash)],
    on_read: impl FnOnce(&[u8], u64) -> ReadResult<u8>,
    saved: &mut Cursor,
) -> (u32, Option<u8>) {
    // SDK:acknowledgement
    // SDK:cursor
    (accepted, error)
}

fn main() {}
