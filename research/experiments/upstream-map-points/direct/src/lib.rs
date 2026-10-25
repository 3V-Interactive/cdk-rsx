type Backing = ic_stable_structures::DefaultMemoryImpl;
fn memory() -> Backing {
    Backing::default()
}
include!("../../common/endpoints.rs");
