use app_scenarios_protocol::{self as domain, Decision, Inspection, Preview, ReadTables, Tables};
use ic_stable_structures::{
    BTreeMap, DefaultMemoryImpl,
    memory_manager::{MemoryId, MemoryManager, VirtualMemory},
};
use std::{cell::RefCell, convert::Infallible};
type Map = BTreeMap<u64, u64, VirtualMemory<DefaultMemoryImpl>>;
struct Market {
    accounts: RefCell<Map>,
    inventory: RefCell<Map>,
    receipts: RefCell<Map>,
}
thread_local! {
    static MEMORY:MemoryManager<DefaultMemoryImpl>=MemoryManager::init(DefaultMemoryImpl::default());
    static MARKET:Market=MEMORY.with(|m|Market {
        accounts:RefCell::new(Map::init(m.get(MemoryId::new(0)))),
        inventory:RefCell::new(Map::init(m.get(MemoryId::new(1)))),
        receipts:RefCell::new(Map::init(m.get(MemoryId::new(2)))),
    });
}
#[ic_cdk::init]
fn init() {
    MARKET.with(|_| {});
}
impl ReadTables for Market {
    type Error = Infallible;
    fn balance(&self, id: u64) -> Result<Option<u64>, Infallible> {
        Ok(self.accounts.borrow().get(&id))
    }
    fn stock(&self, id: u64) -> Result<Option<u64>, Infallible> {
        Ok(self.inventory.borrow().get(&id))
    }
    fn receipt(&self, id: u64) -> Result<Option<u64>, Infallible> {
        Ok(self.receipts.borrow().get(&id))
    }
}
impl Tables for Market {
    fn set_balance(&self, id: u64, value: u64) -> Result<(), Infallible> {
        self.accounts.borrow_mut().insert(id, value);
        Ok(())
    }
    fn set_stock(&self, id: u64, value: u64) -> Result<(), Infallible> {
        self.inventory.borrow_mut().insert(id, value);
        Ok(())
    }
    fn set_receipt(&self, id: u64, value: u64) -> Result<(), Infallible> {
        self.receipts.borrow_mut().insert(id, value);
        Ok(())
    }
}
#[ic_cdk::update]
fn benchmark_warmup() {}
#[ic_cdk::update]
fn transfer(from: u64, to: u64, amount: u64, transaction_id: u64) -> Decision {
    MARKET.with(|m| domain::transfer(m, from, to, amount, transaction_id).unwrap())
}
#[ic_cdk::update]
fn checkout(buyer: u64, skus: Vec<u64>, order_id: u64) -> Decision {
    MARKET.with(|m| domain::checkout(m, buyer, &skus, order_id).unwrap())
}
#[ic_cdk::update]
fn preview(buyer: u64, skus: Vec<u64>, order_id: u64) -> Preview {
    MARKET.with(|m| domain::preview(m, buyer, &skus, order_id).unwrap())
}
#[ic_cdk::query]
fn inspect(accounts: Vec<u64>, skus: Vec<u64>, receipts: Vec<u64>) -> Inspection {
    assert!(accounts.len() + skus.len() + receipts.len() <= 3072);
    MARKET.with(|m| Inspection {
        balances: accounts.iter().map(|k| m.balance(*k).unwrap()).collect(),
        stock: skus.iter().map(|k| m.stock(*k).unwrap()).collect(),
        receipts: receipts.iter().map(|k| m.receipt(*k).unwrap()).collect(),
        counts: [
            m.accounts.borrow().len(),
            m.inventory.borrow().len(),
            m.receipts.borrow().len(),
        ],
    })
}
#[ic_cdk::query]
fn instruction_probe() -> u64 {
    ic_cdk::api::instruction_counter()
}
#[ic_cdk::update]
fn seed_accounts(keys: Vec<u64>) {
    assert!(keys.len() <= 1024);
    MARKET.with(|m| {
        let mut map = m.accounts.borrow_mut();
        for key in keys {
            map.insert(key, domain::balance(key));
        }
    });
}
#[ic_cdk::update]
fn seed_inventory(keys: Vec<u64>) {
    assert!(keys.len() <= 1024);
    MARKET.with(|m| {
        let mut map = m.inventory.borrow_mut();
        for key in keys {
            map.insert(key, domain::stock(key));
        }
    });
}
#[ic_cdk::update]
fn seed_receipts(keys: Vec<u64>) {
    assert!(keys.len() <= 1024);
    MARKET.with(|m| {
        let mut map = m.receipts.borrow_mut();
        for key in keys {
            map.insert(key, domain::receipt(key));
        }
    });
}
