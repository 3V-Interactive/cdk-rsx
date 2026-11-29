//! Native semantic controls; all selected tables and actual source fields are checked.
use super::*;
use crate::api::{self, op};

fn request(operation: u8, table: usize, key: u64, seed: u64) -> api::Request {
    api::Request {
        operation,
        table: table as u16,
        key,
        input: api::Input { seed, score: seed * 17, parent: None },
        row_limit: 100_000,
        edge_limit: 100_000,
        ..Default::default()
    }
}
fn run(app: &App, request: api::Request) -> api::Outcome {
    app.with(|view| view.run(request)).unwrap()
}
fn row(app: &App, table: usize, key: u64) -> Option<api::Row> {
    app.read(|view| view.get(table as u16, key)).unwrap()
}
fn status(app: &App, table: usize) -> api::TableStatus {
    app.actor.read(|scope, _| Ok(dispatch::status(&app.database, scope, table as u16))).unwrap().unwrap()
}
fn snapshot(app: &App) -> Vec<api::TableStatus> {
    app.read(|view| view.inspect()).unwrap()
}

#[test]
fn every_table_has_live_primary_batch_and_index_paths() {
    let app = fresh().unwrap();
    for table in 0..config::TABLES {
        let mut batch = request(op::INSERT_MANY, table, 1, 1);
        batch.count = 100;
        assert_eq!((run(&app, batch).code, status(&app, table).rows), (0, 100));
        check_indexes(&app,table);
        let original = row(&app, table, 50).unwrap();
        assert_eq!((original.id, original.seed, original.score, original.parent), (50, 50, 66, None));
        assert_eq!(app.read(|view| view.page(table as u16, None, 100)).unwrap().len(), 100);
        assert_eq!(app.read(|view| view.page(table as u16, Some(99), 100)).unwrap().len(), 1);
        #[cfg(not(feature = "indexes0"))] {
            let entries = app.read(|view| view.score(table as u16, None, 100)).unwrap();
            assert_eq!(entries.len(), 100);
            assert_eq!((entries[0].id, entries[0].score), (100, 116));
            assert!(entries.windows(2).all(|pair| pair[0].score >= pair[1].score));
            let after = Some((entries[0].score, entries[0].id));
            assert_eq!(app.read(|view| view.score(table as u16, after, 100)).unwrap().len(), 99);
        }
        let before = status(&app, table);
        assert_eq!(run(&app, request(op::INSERT, table, 50, 2050)).code, 1);
        assert_eq!(status(&app, table), before);
        #[cfg(not(feature = "indexes0"))] {
            assert_eq!(run(&app, request(op::INSERT, table, 101, 50)).code, 4);
            assert_eq!(status(&app, table), before);
        }
        assert_eq!(run(&app, request(op::REPLACE, table, 50, 2050)).code, 0);
        let replaced = row(&app, table, 50).unwrap();
        assert_eq!((replaced.seed, replaced.score), (2050, 34850));
        assert_ne!(replaced.digest, original.digest);
        check_indexes(&app,table);
        #[cfg(not(feature = "indexes0"))] {
            let entries = app.read(|view| view.score(table as u16, None, 100)).unwrap();
            assert_eq!((entries[0].id, entries[0].score), (50, 34850));
        }
        assert_eq!(run(&app, request(op::UPSERT, table, 101, 101)).code, 0);
        assert_eq!(run(&app, request(op::UPSERT, table, 101, 20101)).code, 0);
        assert_eq!(row(&app, table, 101).unwrap().seed, 20101);
        assert_eq!(run(&app, request(op::UPDATE_PARENT, table, 101, 0)).code, 0);
        let removed = run(&app, request(op::REMOVE, table, 101, 0));
        assert_eq!((removed.code, removed.count), (0, 1));
        assert!(row(&app, table, 101).is_none());
        check_indexes(&app,table);
    }
    assert!(snapshot(&app).iter().all(|table| table.rows == 100));
    let cleared = run(&app, request(op::CLEAR_ALL, 0, 0, 0));
    assert_eq!((cleared.code, cleared.count), (0, (100 * config::TABLES) as u64));
    assert!(snapshot(&app).iter().all(|table| table.rows == 0));
    for table in 0..config::TABLES{check_indexes(&app,table);}
}

#[test]
fn batch_stops_at_exact_committed_prefix_and_respects_admission() {
    if config::TABLES == 0 { return; }
    let app = fresh().unwrap();
    assert_eq!(run(&app, request(op::INSERT, 0, 3, 500)).code, 0);
    let mut batch = request(op::INSERT_MANY, 0, 1, 1);
    batch.count = 5;
    let outcome = run(&app, batch);
    assert_eq!((outcome.code, outcome.count), (1, 2));
    assert_eq!(snapshot(&app)[0].rows, 3);
    assert!(row(&app, 0, 1).is_some());
    assert!(row(&app, 0, 2).is_some());
    assert_eq!(row(&app, 0, 3).unwrap().seed, 500);
    assert!(row(&app, 0, 4).is_none());
    let before = snapshot(&app);
    batch.key = 10;
    batch.count = config::MAX_BATCH + 1;
    assert_eq!(run(&app, batch).code, 7);
    assert_eq!(snapshot(&app), before);
    assert_eq!(run(&app, request(op::INSERT, config::TABLES, 9, 9)).code, 3);
}

#[cfg(not(feature="v2"))]
#[test]
fn relations_enforce_restrict_cascade_set_null_and_cycle_bounds() {
    if !config::RELATIONS || config::TABLES < 4 { return; }
    let app = fresh().unwrap();
    assert_eq!(run(&app, request(op::INSERT, 0, 1, 1)).code, 0);
    for table in 1..4 {
        let mut insertion = request(op::INSERT, table, 1, table as u64 + 1);
        insertion.parent_mode = 1;
        insertion.input.parent = Some(1);
        assert_eq!(run(&app, insertion).code, 0);
    }
    for table in 0..4{check_indexes(&app,table);}
    let before = snapshot(&app);
    assert_eq!(run(&app, request(op::REMOVE, 0, 1, 0)).code, 6);
    assert_eq!(snapshot(&app), before);
    let mut missing = request(op::UPDATE_PARENT, 1, 1, 0);
    missing.input.parent = Some(999);
    assert_eq!(run(&app, missing).code, 5);
    assert_eq!(snapshot(&app), before);
    missing.input.parent = Some(0);
    assert_eq!(run(&app, missing).code, 3);
    assert_eq!(snapshot(&app), before);
    assert_eq!(run(&app, request(op::REMOVE, 2, 1, 0)).code, 0);
    let mut backlink = request(op::UPDATE_PARENT, 0, 1, 0);
    backlink.input.parent = Some(1);
    assert_eq!(run(&app, backlink).code, 0);
    for table in 0..4{check_indexes(&app,table);}
    let before_delete = snapshot(&app);
    let mut bounded = request(op::REMOVE, 0, 1, 0);
    bounded.row_limit = 1;
    assert_eq!(run(&app, bounded).code, 7);
    assert_eq!(snapshot(&app), before_delete);
    bounded.row_limit = 100;
    bounded.edge_limit = 0;
    assert_eq!(run(&app, bounded).code, 7);
    assert_eq!(snapshot(&app), before_delete);
    let nullable_before = row(&app, 3, 1).unwrap();
    let removed = run(&app, request(op::REMOVE, 0, 1, 0));
    assert_eq!((removed.code, removed.count), (0, 2));
    assert!(row(&app, 0, 1).is_none());
    assert!(row(&app, 1, 1).is_none());
    assert!(row(&app, 2, 1).is_none());
    let nullable_after = row(&app, 3, 1).unwrap();
    assert_eq!(nullable_after.parent, None);
    assert_eq!((nullable_after.seed, nullable_after.score, nullable_after.country, &nullable_after.name),
        (nullable_before.seed, nullable_before.score, nullable_before.country, &nullable_before.name));
    assert_ne!(nullable_after.digest, nullable_before.digest);
    for table in 0..4{check_indexes(&app,table);}
    #[cfg(not(feature = "indexes0"))] {
        let score = app.read(|view| view.score(3, None, 100)).unwrap();
        assert_eq!(score.len(), 1);
        assert_eq!((score[0].id, score[0].score), (1, nullable_before.score));
    }
}

#[cfg(feature="v2")]
include!("../generated_source_tests.rs");

#[cfg(feature="v2")]
#[test]
fn single_upgrade_preserves_actual_fields_and_changes_relationship_policy(){
    use cdk_rsx_store::ModuleMemory;
    let(store,resources)=storage::install().unwrap();
    let source=store.install(&memory::v1::KEY,|scope|{
        let root=scope.create(&memory::v1::KEY,resources.data())?;
        let database=Database::<schema::v1::Spec>::create(scope,&resources.database).unwrap();
        root.reference().children(scope,&memory::v1::KEY)?.database.attach(scope,database)?;
        Ok(root)
    }).unwrap();
    let old=source.read(|scope,root|{
        let child=root.children(scope,&memory::v1::KEY)?.database.reference(scope)?.ok_or(cdk_rsx_store::Error::NotInstalled)?;
        Ok(Database::<schema::v1::Spec>::bind(scope,child,resources.database.clone()))
    }).unwrap().unwrap();
    let mut expected=source.with(|scope,_|Ok(populate_source(&old,scope))).unwrap().unwrap();
    drop(old);
    let actor=memory::v2::upgrade(source,&resources.database).unwrap();
    let app=App::bind(actor,resources).unwrap();
    for(index,expected)in expected.iter_mut().enumerate(){
        let table=index/100;
        if table==0{
            expected.revision=2;
            crate::rows::digest(&mut expected.digest,2u64);
        }
        assert_eq!(&row(&app,table,expected.id).unwrap(),expected,"table {table} row {}",expected.id);
    }
    assert!(snapshot(&app).iter().all(|table|table.rows==100));
    for table in 0..config::TABLES{check_indexes(&app,table);}
    if config::RELATIONS && config::TABLES>=4{
        assert_eq!(snapshot(&app)[2].rule,1);
        let removed=run(&app,request(op::REMOVE,0,1,0));
        assert_eq!((removed.code,removed.count),(0,3));
        assert!(row(&app,0,1).is_none());
        assert!(row(&app,1,1).is_none());
        assert!(row(&app,2,1).is_none());
        assert_eq!(row(&app,3,1).unwrap().parent,None);
        for table in 0..4{check_indexes(&app,table);}
    }
    assert_ne!(<memory::v1::Memory as ModuleMemory>::CONTRACT,<memory::v2::Memory as ModuleMemory>::CONTRACT);
}

fn digest_entries<K:cdk_rsx_ashroot::Key>(position:u8,mut entries:Vec<(K,u64)>)->api::IndexStatus{
    entries.sort();let mut digest=0xcbf29ce484222325;
    for(key,id)in &entries{crate::rows::digest(&mut digest,*key);api::mix(&mut digest,*id);}
    api::IndexStatus{position,entries:entries.len()as u64,digest}
}
fn name_digest<const N:usize>(rows:&[api::Row])->api::IndexStatus{
    digest_entries(1,rows.iter().map(|row|(cdk_rsx_ashroot::Text::<N>::new(&row.name).unwrap(),row.id)).collect())
}
/// Expected entries are built from owned protocol records and independently sorted.
/// They never call a projection, index prepare function or actual stored index.
fn expected_indexes(table:usize,rows:&[api::Row])->Vec<api::IndexStatus>{
    let mut out=Vec::new();
    if config::INDEXES>=4{
        out.push(digest_entries(0,rows.iter().map(|row|(cdk_rsx_ashroot::Desc(row.score),row.id)).collect()));
        out.push(match if config::REPEATED{0}else{table%6}{
            0=>name_digest::<8>(rows),1=>name_digest::<24>(rows),2=>name_digest::<32>(rows),
            3=>name_digest::<48>(rows),4=>name_digest::<64>(rows),_=>name_digest::<128>(rows),
        });
        out.push(digest_entries(2,rows.iter().map(|row|(row.country,row.id)).collect()));
        out.push(digest_entries(3,rows.iter().map(|row|((row.country,row.score),row.id)).collect()));
    }
    if config::INDEXES==8{
        out.push(digest_entries(4,rows.iter().filter(|row|row.seed%3!=0).map(|row|(row.score,row.id)).collect()));
        out.push(digest_entries(5,rows.iter().map(|row|(u128::from(row.seed)*65537,row.id)).collect()));
        out.push(digest_entries(6,rows.iter().map(|row|((row.seed%3!=0,row.country),row.id)).collect()));
        out.push(digest_entries(7,rows.iter().map(|row|(((row.country,row.score),row.seed),row.id)).collect()));
    }
    if config::target(table).is_some(){
        out.push(digest_entries(config::INDEXES as u8,rows.iter().filter_map(|row|row.parent.map(|parent|(parent,row.id))).collect()));
    }
    out
}
fn check_indexes(app:&App,table:usize){
    let rows=app.read(|view|view.page(table as u16,None,100)).unwrap();
    assert_eq!(app.read(|view|view.indexes(table as u16)).unwrap(),expected_indexes(table,&rows),"table {table}");
}

#[cfg(any(feature="api10",feature="api100"))]
#[test]
fn every_distinct_public_method_and_payload_codec_is_exercised(){
    assert_eq!((info().public_methods,info().named_dtos),(7+config::EXTRA_METHODS,8+2*config::EXTRA_METHODS));
    if config::TABLES==0{return;}
    let app=fresh().unwrap();
    for table in 0..config::TABLES{assert_eq!(run(&app,request(op::INSERT,table,1,table as u64+1)).code,0);}
    save(app);
    assert_eq!(crate::api_scale::native_cases(),usize::from(config::EXTRA_METHODS));
    __cdk_rsx_clear_app();
}

#[test]
fn public_interface_counts_separate_declared_dtos_and_published_definitions(){
    let package=concat!(env!("CARGO_PKG_NAME"),"@",env!("CARGO_PKG_VERSION"),":",env!("CARGO_MANIFEST_DIR"));
    let descriptor=cdk_rsx::interface::export_service(package).unwrap();
    let descriptor:serde_json::Value=serde_json::from_str(&descriptor).unwrap();
    let methods=descriptor["methods"].as_array().unwrap();
    assert_eq!(methods.len(),usize::from(config::PUBLIC_METHODS)+1);
    let control=methods.iter().find(|method|method["name"]=="set_dispatch_paused").unwrap();
    assert_eq!(control["mode"],"update");
    assert_eq!(info().named_dtos,config::NAMED_DTOS);
    let published_definitions=descriptor["types"].as_object().unwrap().len();
    assert!(published_definitions>0 && published_definitions<=usize::from(config::NAMED_DTOS)+1);
}
