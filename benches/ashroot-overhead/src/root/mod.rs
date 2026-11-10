//! Sole physical authority and declarative service attachments.
#[cfg_attr(not(feature = "v2"), cdk_rsx::root(state = App, error = cdk_rsx_ashroot::Error, init = install, restore = reopen, policies = [ROOT_POLICY, memory::current::HYLIX_CONTRACT]))]
#[cfg_attr(feature = "v2", cdk_rsx::root(state = App, error = cdk_rsx_ashroot::Error, init = install, restore = reopen, policies = [ROOT_POLICY, memory::current::HYLIX_CONTRACT], previous = [memory::v1::Memory]))]
pub mod memory;
mod storage;
use crate::{
    api::{self, op},
    components, domain,
};
use cdk_rsx_ashroot::Result;
#[cfg(target_family = "wasm")]
use cdk_rsx_store::Store;
use cdk_rsx_store::{Actor, Scope};
use memory::current as Mem;
const ROOT_POLICY: [u8; 32] = [0x6d; 32];

#[cdk_rsx::service(actor = actor, error = cdk_rsx_ashroot::Error)]
pub(crate) struct App {
    actor: Actor<Mem::Memory>,
    #[service]
    domain: domain::Bench,
    #[service]
    components: components::Components,
    resources: storage::Resources,
}
impl App {
    fn bind(actor: Actor<Mem::Memory>, resources: storage::Resources) -> Result<Self> {
        // The nested Result preserves the original domain failure cause.
        let (domain, components) = actor.read(|scope, root| {
            let children = root.children(scope, &Mem::KEY)?;
            let domain = children
                .domain
                .reference(scope)?
                .ok_or(cdk_rsx_store::Error::NotInstalled)?;
            let components = children
                .components
                .reference(scope)?
                .ok_or(cdk_rsx_store::Error::NotInstalled)?;
            Ok((|| -> Result<_> {
                Ok((
                    domain::Bench::bind(scope, domain, resources.domain.clone())?,
                    components::Components::bind(scope, components, resources.components.clone())?,
                ))
            })())
        })??;
        Ok(Self::new(actor, domain, components, resources))
    }
}

impl<A: cdk_rsx_store::Access> AppView<'_, A> {
    pub fn inspect(&self) -> Result<api::Snapshot> {
        let mut snapshot = api::Snapshot {
            tables: Vec::new(),
            indexes: Vec::new(),
            truncated: false,
        };
        let mut tables = api::table_ids();
        tables.extend([240, 241, 242, 243, 244, 246]);
        if cfg!(feature = "minima") {
            tables.push(245)
        }
        tables.sort_unstable();
        let mut row_budget = 4096usize;
        let mut index_budget = 32768usize;
        for table in tables {
            let mut rows = Vec::new();
            let mut after = None;
            loop {
                if row_budget == 0 {
                    snapshot.truncated = true;
                    return Ok(snapshot);
                }
                let part = self.page(table, after, row_budget.min(256) as u16)?;
                if part.is_empty() {
                    break;
                }
                after = part.last().map(|(id, _)| *id);
                row_budget -= part.len();
                rows.extend(part);
            }
            snapshot.tables.push((table, rows));
            for index in 0..api::ordered_indexes(table) {
                let mut entries = Vec::new();
                let mut after = None;
                loop {
                    if index_budget == 0 {
                        snapshot.truncated = true;
                        return Ok(snapshot);
                    }
                    let part =
                        self.index_page(table, index, after, index_budget.min(256) as u16)?;
                    if part.is_empty() {
                        break;
                    }
                    after = part.last().cloned();
                    index_budget -= part.len();
                    entries.extend(part);
                }
                snapshot.indexes.push((table, index, entries));
            }
        }
        Ok(snapshot)
    }
    pub fn page(&self, table: u8, after: Option<u64>, limit: u16) -> Result<Vec<(u64, api::Row)>> {
        if table >= 240 {
            self.components().page(table, after, limit)
        } else {
            self.domain().page(table, after, limit)
        }
    }
    pub fn index_page(
        &self,
        table: u8,
        index: u8,
        after: Option<(api::Key, u64)>,
        limit: u16,
    ) -> Result<Vec<(api::Key, u64)>> {
        if table >= 240 {
            self.components().index_page(table, index, after, limit)
        } else {
            self.domain().index_page(table, index, after, limit)
        }
    }
}
impl AppView<'_, Scope<'_>> {
    pub fn run(&self, request: api::Request) -> Result<api::Outcome> {
        let graph = matches!(request.op, op::PLANNER | op::PLAN_ACCESSORS)
            .then(|| crate::graph_input::GraphInput::new(&request));
        let start = api::counter();
        let request = core::hint::black_box(request);
        let result = match request.op {
            op::PLANNER | op::PLAN_ACCESSORS => {
                self.domain().planner(&request, graph.as_ref().unwrap())
            }
            100..=108 => self.components().run(request),
            op::RESOURCE => {
                #[cfg(feature = "minima")]
                {
                    self.service
                        .resources
                        .reconstruct()
                        .map(|()| api::Outcome::default())
                }
                #[cfg(not(feature = "minima"))]
                {
                    Ok(api::Outcome::unsupported())
                }
            }
            op::MINIMA_ROOT => {
                #[cfg(feature = "minima")]
                {
                    let child = self
                        .service
                        .actor
                        .root()
                        .children(self.access(), &Mem::KEY)?
                        .domain
                        .reference(self.access())?
                        .ok_or(cdk_rsx_store::Error::NotInstalled)?;
                    domain::minima_root(self.access(), child)
                        .map(|root| api::Outcome::scalar(root.is_some() as u64))
                }
                #[cfg(not(feature = "minima"))]
                {
                    Ok(api::Outcome::unsupported())
                }
            }
            op::CREATE => {
                let children = self
                    .service
                    .actor
                    .root()
                    .children(self.access(), &Mem::KEY)?;
                let memory = domain::create(self.access(), &self.service.resources.domain)?;
                children.scratch.attach(self.access(), memory)?;
                let reference = children
                    .scratch
                    .reference(self.access())?
                    .ok_or(cdk_rsx_store::Error::NotInstalled)?;
                drop(domain::Bench::bind(
                    self.access(),
                    reference,
                    self.service.resources.domain.clone(),
                )?);
                drop(children.scratch.take(self.access())?);
                Ok(api::Outcome::default())
            }
            _ => self.domain().run(request),
        };
        let mut out = result.unwrap_or_else(api::Outcome::failure);
        core::hint::black_box(&out);
        out.api_instructions = api::counter().saturating_sub(start);
        Ok(out)
    }
    pub fn seed(&self, table: u8, start: u64, count: u16) -> Result<()> {
        if count > 256 {
            return Err(cdk_rsx_ashroot::Error::Limit);
        }
        if table >= 240 {
            self.components().seed(table, start, count)
        } else {
            self.domain().seed(table, start, count)
        }
    }
    pub fn prepare(&self, config: api::Config) -> Result<()> {
        self.domain().prepare(config)?;
        self.service
            .actor
            .root()
            .write(self.access(), &Mem::KEY)?
            .config = config;
        Ok(())
    }
}

fn fresh() -> Result<App> {
    let (store, resources) = storage::install()?;
    let actor = store.install(&Mem::KEY, |scope| {
        let root = scope.create(&Mem::KEY, resources.data())?;
        let children = root.reference().children(scope, &Mem::KEY)?;
        let domain = domain::create(scope, &resources.domain)
            .unwrap_or_else(|e| panic!("domain construction: {e:?}"));
        children.domain.attach(scope, domain)?;
        let components = components::create(scope, &resources.components)
            .unwrap_or_else(|e| panic!("component construction: {e:?}"));
        children.components.attach(scope, components)?;
        Ok(root)
    })?;
    App::bind(actor, resources)
}
fn install((): ()) -> Result<()> {
    save(fresh()?);
    Ok(())
}
fn reopen() -> Result<()> {
    #[cfg(target_family = "wasm")]
    {
        use cdk_rsx_store::ModuleMemory;
        // SAFETY: canonical startup admitted this exact complete root catalog.
        let store = unsafe { Store::reopen() }?;
        let source_version =
            if store.root_contract()? == <memory::v1::Memory as ModuleMemory>::CONTRACT {
                1
            } else {
                2
            };
        let (store, resources) = storage::reopen(store, source_version)?;
        #[cfg(feature = "v2")]
        let actor = if source_version == 1 {
            memory::v2::upgrade(store.open(&memory::v1::KEY)?, &resources.domain)?
        } else {
            store.open(&Mem::KEY)?
        };
        #[cfg(not(feature = "v2"))]
        let actor = store.open(&Mem::KEY)?;
        let app = App::bind(actor, resources)?;
        let config = app.actor.read(|s, r| Ok(r.read(s, &Mem::KEY)?.config))?;
        save(app);
        if config.fault & 2 != 0 {
            cdk_rsx::trap("intentional late upgrade rollback")
        }
        Ok(())
    }
    #[cfg(not(target_family = "wasm"))]
    Err(cdk_rsx_store::Error::NotInstalled.into())
}

#[cfg(all(test, not(target_family = "wasm")))]
mod tests {
    use super::*;
    fn normalize_json(value: serde_json::Value, field: &str) -> serde_json::Value {
        use serde_json::Value;
        match value {
            Value::String(text) if field != "name" && field != "text" => text
                .parse::<u64>()
                .map_or_else(|_| Value::String(text), |n| Value::Number(n.into())),
            Value::Array(values) => Value::Array(
                values
                    .into_iter()
                    .map(|v| normalize_json(v, field))
                    .collect(),
            ),
            Value::Object(mut fields) if fields.len() == 1 && fields.contains_key("some") => {
                normalize_json(fields.remove("some").unwrap(), field)
            }
            Value::Object(fields) => Value::Object(
                fields
                    .into_iter()
                    .map(|(k, v)| {
                        let v = normalize_json(v, &k);
                        (k, v)
                    })
                    .collect(),
            ),
            other => other,
        }
    }
    #[test]
    fn native_corpus() {
        let Some(path) = std::env::var_os("ASHROOT_NATIVE_CORPUS") else {
            return;
        };
        use std::io::BufRead;
        let mut lines = std::io::BufReader::new(std::fs::File::open(path).unwrap()).lines();
        assert_eq!(
            serde_json::from_str::<serde_json::Value>(&lines.next().unwrap().unwrap()).unwrap()["format"],
            "ashroot-overhead-native-corpus-v1"
        );
        let role = if cfg!(feature = "flat") {
            "flat"
        } else if cfg!(feature = "reference") {
            "reference"
        } else {
            "ashroot"
        };
        let engine = if cfg!(feature = "hylix") {
            "hylix"
        } else if cfg!(feature = "minima") {
            "minima"
        } else {
            "nyxus"
        };
        let observe = |app: &App| serde_json::to_value(app.read(|v| v.inspect()).unwrap()).unwrap();
        let mut checked = 0;
        let mut failures = Vec::new();
        for line in lines {
            let case: serde_json::Value = serde_json::from_str(&line.unwrap()).unwrap();
            if case["engine"] != engine
                || !case["roles"].as_array().unwrap().iter().any(|r| r == role)
            {
                continue;
            }
            let case = normalize_json(case, "");
            let label = format!("{engine}/{role}/{} n={}", case["id"], case["population"]);
            let app = fresh().unwrap();
            for action in case["actions"].as_array().unwrap() {
                if action["kind"] == "seed" {
                    let start = action["start"].as_u64().unwrap();
                    let count = action["count"].as_u64().unwrap();
                    for done in (0..count).step_by(128) {
                        app.with(|v| {
                            v.seed(
                                action["table"].as_u64().unwrap() as u8,
                                start + done,
                                (count - done).min(128) as u16,
                            )
                        })
                        .unwrap();
                    }
                } else {
                    let request =
                        serde_json::from_value(action["request"].clone()).unwrap_or_else(|e| {
                            panic!("setup request {label}: {e}; {}", action["request"])
                        });
                    assert_eq!(
                        app.with(|v| v.run(request)).unwrap().code,
                        0,
                        "setup {label}"
                    );
                }
            }
            let before = observe(&app);
            if before != case["before"] {
                failures.push(serde_json::json!({"case":label,"stage":"before","actual":before,"expected":case["before"]}));
            }
            let request = serde_json::from_value(case["request"].clone())
                .unwrap_or_else(|e| panic!("request {label}: {e}; {}", case["request"]));
            let out = app.with(|v| v.run(request)).unwrap();
            let mut actual = serde_json::to_value(out).unwrap();
            actual.as_object_mut().unwrap().remove("api_instructions");
            actual.as_object_mut().unwrap().remove("frame_instructions");
            if actual != case["expected"] {
                failures.push(serde_json::json!({"case":label,"stage":"outcome","actual":actual,"expected":case["expected"]}));
            }
            let after = observe(&app);
            if after != case["after"] {
                failures.push(serde_json::json!({"case":label,"stage":"after","actual":after,"expected":case["after"]}));
            }
            checked += 1;
        }
        assert!(checked > 150, "corpus unexpectedly incomplete: {checked}");
        if !failures.is_empty() {
            if let Some(path) = std::env::var_os("ASHROOT_NATIVE_FAILURES") {
                use std::io::Write;
                let mut file = std::fs::OpenOptions::new()
                    .write(true)
                    .create_new(true)
                    .open(path)
                    .unwrap();
                writeln!(file, "{}", serde_json::to_string_pretty(&failures).unwrap()).unwrap();
            }
            panic!(
                "native corpus mismatches: {:?}",
                failures
                    .iter()
                    .map(|f| (&f["case"], &f["stage"]))
                    .collect::<Vec<_>>()
            );
        }
        println!("native corpus {engine}/{role}: {checked} cases passed");
    }
    #[test]
    fn frame_rebind_and_scratch_lifecycle_preserve_rows() {
        let app = fresh().unwrap();
        app.with(|v| v.seed(api::table::FOUR, 1, 8)).unwrap();
        let before = app.read(|v| v.page(api::table::FOUR, None, 256)).unwrap();
        let result = app
            .with(|v| {
                v.run(api::Request {
                    op: op::CREATE,
                    ..Default::default()
                })
            })
            .unwrap();
        assert_eq!(result.code, 0);
        assert_eq!(
            before,
            app.read(|v| v.page(api::table::FOUR, None, 256)).unwrap()
        );
        let snapshot = app.read(|v| v.inspect()).unwrap();
        assert!(!snapshot.truncated);
        assert!(snapshot.tables.windows(2).all(|w| w[0].0 < w[1].0));
        assert_eq!(
            snapshot
                .tables
                .iter()
                .find(|(t, _)| *t == api::table::FOUR)
                .unwrap()
                .1
                .len(),
            8
        );
        assert_eq!(
            snapshot
                .indexes
                .iter()
                .filter(|(t, _, _)| *t == api::table::FOUR)
                .map(|(_, _, entries)| entries.len())
                .sum::<usize>(),
            32
        );
    }

    #[cfg(feature = "counted")]
    #[test]
    fn structural_counters() {
        use crate::model::counts;
        let role = if cfg!(feature = "flat") {
            "flat"
        } else if cfg!(feature = "reference") {
            "reference"
        } else {
            "ashroot"
        };
        let engine = if cfg!(feature = "hylix") {
            "hylix"
        } else if cfg!(feature = "minima") {
            "minima"
        } else {
            "nyxus"
        };
        let mut traces = Vec::new();
        let request = |op, table, key| api::Request {
            op,
            table,
            key,
            row: api::Row::seeded(key),
            limit: 100,
            visits: 100,
            filter: 1,
            ..Default::default()
        };
        let mut cases = Vec::new();
        for (name, table) in [("zero", 0), ("one", 1), ("four", 2)] {
            cases.push((format!("insert-{name}"), request(op::INSERT, table, 2048)));
            cases.push((
                format!("contains-{name}"),
                request(op::DB_CONTAINS, table, 512),
            ));
            cases.push((
                format!("remove-{name}"),
                request(op::REMOVE_EFFECTS, table, 512),
            ));
        }
        cases.push(("insert-duplicate".into(), request(op::INSERT, 2, 512)));
        cases.push(("read-hit".into(), request(op::DB_WITH_ROW, 2, 512)));
        cases.push(("read-miss".into(), request(op::DB_WITH_ROW, 2, 2048)));
        cases.push(("scan-keys".into(), request(op::SCAN_KEYS, 2, 0)));
        cases.push(("rows".into(), request(op::ROWS, 2, 0)));
        cases.push((
            "index-first".into(),
            api::Request {
                index: 3,
                ..request(op::INDEX_FIRST, 2, 0)
            },
        ));
        cases.push((
            "index-scan".into(),
            api::Request {
                index: 3,
                ..request(op::INDEX_SCAN, 2, 0)
            },
        ));
        cases.push((
            "index-rows".into(),
            api::Request {
                index: 3,
                ..request(op::INDEX_ROWS, 2, 0)
            },
        ));
        cases.push(("replace-identical".into(), request(op::REPLACE, 2, 512)));
        let mut score = request(op::REPLACE, 2, 512);
        score.row.score = 2001;
        cases.push(("replace-one-index".into(), score));
        let mut all = request(op::REPLACE, 2, 512);
        all.row = api::Row::seeded(2049);
        cases.push(("replace-four-indexes".into(), all));
        cases.push(("upsert-hit".into(), request(op::UPSERT, 2, 512)));
        cases.push(("upsert-miss".into(), request(op::UPSERT, 2, 2048)));
        cases.push(("update-with".into(), request(op::UPDATE_WITH, 2, 512)));
        cases.push(("clear-all".into(), request(op::CLEAR_ALL, 2, 0)));
        cases.push((
            "primitive-primary".into(),
            request(op::PRIMITIVE_PRIMARY, 240, 2048),
        ));
        cases.push((
            "primitive-composed".into(),
            request(op::PRIMITIVE_COMPOSED, 241, 2048),
        ));
        for index in 0..4 {
            cases.push((
                format!("primitive-index-{index}"),
                api::Request {
                    index,
                    ..request(op::PRIMITIVE_INDEX, 246, 2048)
                },
            ));
        }
        for (name, request) in cases {
            let app = fresh().unwrap();
            for start in (1..=1024).step_by(256) {
                app.with(|v| v.seed(request.table, start, 256)).unwrap();
            }
            counts::reset();
            let result = app.with(|v| v.run(request)).unwrap();
            let values = counts::get();
            assert_eq!(
                result.code,
                if name == "insert-duplicate" { 1 } else { 0 },
                "{name}"
            );
            traces.push(serde_json::json!({"case":name,"role":role,"engine":engine,"population":1024,
                "code":result.code,"changed":result.changed,"visited":result.visited,"returned":result.returned,
                "counters":values}));
        }
        let report = serde_json::json!({"format":"ashroot-overhead-native-counts-v1",
            "counterNames":["idComparisons","keyDecodes","valueDecodes","valueEncodes","valueRetires","validations","projections","factories","bodyBytes","ownerRetiresNotInstrumented"],
            "observations":traces});
        if let Some(path) = std::env::var_os("ASHROOT_COUNTS_OUTPUT") {
            use std::io::Write;
            let mut output = std::fs::OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(path)
                .unwrap();
            writeln!(output, "{}", serde_json::to_string_pretty(&report).unwrap()).unwrap();
        } else {
            println!("{}", serde_json::to_string_pretty(&report).unwrap());
        }
    }
}
